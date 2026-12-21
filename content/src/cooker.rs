//! Local content-addressed artifact store. Authoring and cooking cannot change the running world.
//! Recipes and typed payloads are checked on every cook; verified hits skip writes.
use super::{
    k2::{sha256, CookPlan, Object},
    problem, Kind, Manifest, Problem, Record, FORMAT, MAX_BYTES, MAX_RECORDS,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
static TEMP: AtomicU64 = AtomicU64::new(1);
const MAGIC: &[u8] = b"AEROK2\x01\0";
const OBJ_CAP: usize = 2 * 1024 * 1024;
fn err(code: &'static str, p: &Path, d: &str) -> Problem {
    let mut e = problem(code, 0, "", "cache", d);
    e.source = Some(p.to_string_lossy().to_string());
    e
}
fn dig(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn bytes(p: &Path, cap: usize) -> Result<Vec<u8>, Problem> {
    let f = fs::File::open(p).map_err(|e| err("file-io", p, &e.to_string()))?;
    let mut b = Vec::new();
    f.take(cap as u64 + 1)
        .read_to_end(&mut b)
        .map_err(|e| err("file-io", p, &e.to_string()))?;
    if b.len() > cap {
        return Err(err("too-large", p, "artifact exceeds reader budget"));
    }
    Ok(b)
}
fn atomic(p: &Path, data: &[u8]) -> Result<(), Problem> {
    let parent = p
        .parent()
        .ok_or_else(|| err("bad-path", p, "missing parent"))?;
    let tmp = parent.join(format!(
        ".aero-part-{}-{}",
        std::process::id(),
        TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| err("file-io", &tmp, &e.to_string()))?;
    let r = (|| {
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, p)?;
        Ok::<(), std::io::Error>(())
    })();
    if let Err(e) = r {
        let _ = fs::remove_file(&tmp);
        return Err(err("file-io", p, &e.to_string()));
    }
    Ok(())
}
fn dirs(p: &Path) -> Result<(), Problem> {
    for d in [p.to_path_buf(), p.join("objects"), p.join("indexes")] {
        fs::create_dir_all(&d).map_err(|e| err("file-io", &d, &e.to_string()))?;
        if fs::symlink_metadata(&d)
            .map_err(|e| err("file-io", &d, &e.to_string()))?
            .file_type()
            .is_symlink()
        {
            return Err(err("bad-path", &d, "use owned directories, not symlinks"));
        }
    }
    Ok(())
}
fn typed(m: &Manifest, r: &Record) -> Result<Vec<u8>, Problem> {
    let mut out = Vec::new();
    out.extend_from_slice(r.kind.name().as_bytes());
    out.push(0);
    let mut nums = Vec::new();
    match r.kind {
        Kind::Prop | Kind::Collider => {
            let b = m.box_geometry(&r.id)?;
            nums.extend(b.center);
            nums.extend(b.half);
            nums.extend(b.rotation_xyzw);
        }
        Kind::Material => {
            let mat = m.surface(&r.id)?;
            nums.extend(mat.albedo_linear);
            nums.push(mat.roughness);
            out.extend(mat.albedo_srgb);
        }
        Kind::Transform => {
            nums.extend(r.vector::<3>("position")?);
            nums.extend(r.vector::<4>("rotation")?);
        }
        Kind::Effect => nums.push(r.float("density")?),
        Kind::Camera => nums.push(r.float("fov")?),
        Kind::Clip => out.extend(r.ticks("duration")?.to_le_bytes()),
        Kind::Attack => {
            for key in ["start", "end", "chain"] {
                out.extend(
                    if r.field(key)? == "none" {
                        u32::MAX
                    } else {
                        r.ticks(key)?
                    }
                    .to_le_bytes(),
                );
            }
        }
        Kind::Room => out.extend(r.field("camera")?.as_bytes()),
        Kind::Trigger => out.extend(r.field("action")?.as_bytes()),
    }
    for n in nums {
        out.extend(n.to_le_bytes());
    }
    Ok(out)
}
fn pack(o: &Object, x: &[u8]) -> Vec<u8> {
    let mut b = MAGIC.to_vec();
    b.extend((o.bytes.len() as u32).to_le_bytes());
    b.extend(&o.bytes);
    b.extend((x.len() as u32).to_le_bytes());
    b.extend_from_slice(x);
    let checksum = sha256(&b);
    b.extend(checksum.as_bytes());
    b
}
fn unpack<'a>(b: &'a [u8], key: &str) -> Option<(&'a str, &'a [u8])> {
    if !b.starts_with(MAGIC) || b.len() < 8 + 4 + 4 + 64 {
        return None;
    }
    let end = b.len() - 64;
    if sha256(&b[..end]).as_bytes() != &b[end..] {
        return None;
    }
    let n = u32::from_le_bytes(b[8..12].try_into().ok()?) as usize;
    let pos = 12usize.checked_add(n)?;
    if pos + 4 > end {
        return None;
    }
    let m = u32::from_le_bytes(b[pos..pos + 4].try_into().ok()?) as usize;
    if pos + 4 + m != end || sha256(&b[12..pos]) != key {
        return None;
    }
    let recipe = std::str::from_utf8(&b[12..pos]).ok()?;
    let mut lines = recipe.lines();
    if lines.next()? != "aero-k2-object-v1" {
        return None;
    }
    Some((lines.next()?, &b[pos + 4..end]))
}
#[derive(Debug, Default)]
pub struct CookSummary {
    pub digest: String,
    pub hits: usize,
    pub written: Vec<String>,
    pub repaired: Vec<String>,
    pub bytes_written: usize,
    pub bytes_read: usize,
}
pub fn object_path(root: &Path, digest: &str) -> Result<PathBuf, Problem> {
    if !dig(digest) {
        return Err(err("bad-digest", root, "expected lowercase SHA-256"));
    }
    Ok(root.join("objects").join(digest))
}
/// Callback receives the number of already processed records, including cache hits.
/// Cancellation never publishes an index; orphan immutable objects are harmless.
pub fn cook(
    m: &Manifest,
    root: &Path,
    mut canceled: impl FnMut(usize) -> bool,
) -> Result<CookSummary, Problem> {
    dirs(root)?;
    let p = CookPlan::from_manifest(m)?;
    let mut stats = CookSummary {
        digest: p.content_digest.clone(),
        ..Default::default()
    };
    let order = m.order()?;
    for (n, id) in order.iter().enumerate() {
        if canceled(n) {
            return Err(err("canceled", root, "no new index published"));
        }
        let o = &p.objects[id];
        let path = object_path(root, &o.digest)?;
        let payload = typed(m, m.get(id).expect("ordered ID"))?;
        if path.exists() {
            let existing = bytes(&path, OBJ_CAP);
            if let Ok(x) = existing {
                stats.bytes_read += x.len();
                if unpack(&x, &o.digest).is_some_and(|(_, cached)| cached == payload) {
                    stats.hits += 1;
                    continue;
                }
            }
            stats.repaired.push(id.clone());
        }
        let bin = pack(o, &payload);
        atomic(&path, &bin)?;
        stats.bytes_written += bin.len();
        stats.written.push(id.clone());
    }
    if canceled(order.len()) {
        return Err(err("canceled", root, "no new index published"));
    }
    let mut index = String::from("aero-k2-manifest-v1\n");
    for (id, o) in &p.objects {
        index.push_str(&format!("{id}\t{}\n", o.digest));
    }
    let loc = root.join("indexes").join(&p.content_digest);
    if !loc.exists() || bytes(&loc, MAX_BYTES).ok().as_deref() != Some(index.as_bytes()) {
        atomic(&loc, index.as_bytes())?
    }
    Ok(stats)
}
#[derive(Debug, Default, Clone)]
pub struct ReadStats {
    pub objects: usize,
    pub index_bytes: usize,
    pub object_bytes: usize,
}
pub fn load(root: &Path, digest: &str) -> Result<Manifest, Problem> {
    load_with_stats(root, digest).map(|(m, _)| m)
}
pub fn load_with_stats(root: &Path, digest: &str) -> Result<(Manifest, ReadStats), Problem> {
    if !dig(digest) {
        return Err(err("bad-digest", root, "expected lowercase SHA-256"));
    }
    let idx = root.join("indexes").join(digest);
    let b = bytes(&idx, MAX_BYTES)?;
    if sha256(&b) != digest {
        return Err(err(
            "invalid-index",
            &idx,
            "content index checksum mismatch",
        ));
    }
    let text = std::str::from_utf8(&b).map_err(|_| err("invalid-index", &idx, "not UTF-8"))?;
    let mut it = text.lines();
    if it.next() != Some("aero-k2-manifest-v1") {
        return Err(err("invalid-index", &idx, "wrong index version"));
    }
    let mut src = format!("{FORMAT}\n");
    let mut stats = ReadStats {
        index_bytes: b.len(),
        ..Default::default()
    };
    let mut cooked = BTreeMap::new();
    for line in it {
        let (id, hash) = line
            .split_once('\t')
            .ok_or_else(|| err("invalid-index", &idx, "bad record"))?;
        if cooked.len() >= MAX_RECORDS || !super::id_ok(id) {
            return Err(err("invalid-index", &idx, "invalid count or ID"));
        }
        let path = object_path(root, hash)?;
        let bin = bytes(&path, OBJ_CAP)?;
        stats.objects += 1;
        stats.object_bytes += bin.len();
        let (row, ty) = unpack(&bin, hash).ok_or_else(|| {
            err(
                "invalid-artifact",
                &path,
                "content object checksum/shape mismatch",
            )
        })?;
        if row.split('\t').next() != Some(id)
            || src.len() + row.len() + 1 > MAX_BYTES
            || cooked.insert(id.to_owned(), ty.to_vec()).is_some()
        {
            return Err(err(
                "invalid-index",
                &idx,
                "bad object identity, repeated ID or budget",
            ));
        }
        src.push_str(row);
        src.push('\n');
    }
    let m = Manifest::parse(&src)?;
    let plan = CookPlan::from_manifest(&m)?;
    if plan.content_digest != digest {
        return Err(err(
            "invalid-index",
            &idx,
            "dependency graph does not match",
        ));
    }
    for r in m.records() {
        if cooked[&r.id] != typed(&m, r)? {
            let path = object_path(root, &plan.objects[&r.id].digest)?;
            let mut p = err(
                "invalid-artifact",
                &path,
                "typed payload inconsistent with recipe; recook",
            );
            p.id.clone_from(&r.id);
            p.field = "payload".into();
            return Err(p);
        }
    }
    Ok((m, stats))
}

/// New destination only. Copy verified reachable objects and per-asset attribution, never the raw cache.
pub fn export(root: &Path, keys: &[String], dest: &Path) -> Result<(), Problem> {
    if keys.is_empty() || keys.len() > 1000 || dest.exists() {
        return Err(err(
            "bad-export",
            dest,
            "require fresh destination, 1..1000 explicit index digests",
        ));
    }
    let parent = dest.parent().unwrap_or(Path::new("."));
    let tmp = parent.join(format!(
        ".aero-export-{}-{}",
        std::process::id(),
        TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&tmp).map_err(|e| err("file-io", &tmp, &e.to_string()))?;
    let r = (|| {
        dirs(&tmp)?;
        let mut unique = std::collections::BTreeSet::new();
        let mut credits = String::from("index\tid\tlicense\tcredit\tsource_locator\n");
        for key in keys {
            if !unique.insert(key) {
                return Err(err("bad-export", dest, "duplicate index"));
            }
            let m = load(root, key)?;
            let p = CookPlan::from_manifest(&m)?;
            for o in p.objects.values() {
                let to = object_path(&tmp, &o.digest)?;
                if !to.exists() {
                    let from = object_path(root, &o.digest)?;
                    atomic(&to, &bytes(&from, OBJ_CAP)?)?;
                }
            }
            let idx = bytes(&root.join("indexes").join(key), MAX_BYTES)?;
            atomic(&tmp.join("indexes").join(key), &idx)?;
            load(&tmp, key)?;
            for r in m.records() {
                credits.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\n",
                    key, r.id, r.license, r.credit, r.source
                ));
            }
        }
        atomic(&tmp.join("CREDITS.tsv"), credits.as_bytes())?;
        atomic(&tmp.join("ENTRY"), keys[0].as_bytes())?;
        fs::rename(&tmp, dest).map_err(|e| err("file-io", dest, &e.to_string()))?;
        Ok(())
    })();
    if r.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_typed_recipe_is_not_a_usable_cache_hit() {
        let root = std::env::temp_dir().join(format!(
            "aero-k2-old-compiler-{}-{}",
            std::process::id(),
            TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        struct Cleanup(PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let m = Manifest::parse(super::super::LOBBY).unwrap();
        let first = cook(&m, &root, |_| false).unwrap();
        let p = CookPlan::from_manifest(&m).unwrap();
        let h = &p.objects["lobby.fog"].digest;
        let artifact = object_path(&root, h).unwrap();
        // Simulate a stale compiler result with unchanged canonical source, e.g. a previous
        // build compiled this density as zero. The wrapper checksum still verifies.
        let mut old = fs::read(&artifact).unwrap();
        let n = old.len() - 64;
        old[n - 4..n].copy_from_slice(&0f32.to_le_bytes());
        let prev = sha256(&old[..n]);
        old[n..].copy_from_slice(prev.as_bytes());
        fs::write(&artifact, old).unwrap();
        assert_eq!(
            load(&root, &first.digest).unwrap_err().code,
            "invalid-artifact"
        );
        let repaired = cook(&m, &root, |_| false).unwrap();
        assert_eq!(repaired.repaired, ["lobby.fog"]);
        assert_eq!(repaired.written, ["lobby.fog"]);
        assert_eq!(repaired.hits, 30);
        assert_eq!(repaired.digest, first.digest);
        assert_eq!(load(&root, &repaired.digest).unwrap().encode(), m.encode());
    }
}
