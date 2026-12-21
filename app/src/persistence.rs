//! Shared complete, no-replacement save publication for the lobby and standalone game.
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

fn parent(p: &Path) -> &Path {
    p.parent()
        .filter(|x| !x.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// Validate the destination without reserving it. Final creation remains atomic
/// and no-replace even if another writer appears after this preflight.
pub fn preflight_output(p: &Path) -> Result<PathBuf, String> {
    let name = p.file_name().ok_or("output needs a file name")?;
    let dir = parent(p)
        .canonicalize()
        .map_err(|e| format!("output directory {}: {e}", parent(p).display()))?;
    if !dir.is_dir() {
        return Err(format!(
            "output parent {} is not a directory",
            dir.display()
        ));
    }
    let path = dir.join(name);
    match fs::symlink_metadata(&path) {
        Ok(_) => Err(format!(
            "output {} already exists; choose a fresh path",
            p.display()
        )),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(path),
        Err(e) => Err(format!("output {}: {e}", p.display())),
    }
}

pub fn preflight_distinct<'a>(paths: impl IntoIterator<Item = &'a Path>) -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    for p in paths {
        if !seen.insert(preflight_output(p)?) {
            return Err(
                "output paths must be distinct; choose a separate file for each result".into(),
            );
        }
    }
    Ok(())
}

/// Read only a bounded regular file, including when it grows after metadata
/// admission. Do not interpret a pipe, directory or device as a saved input.
pub fn read_capped(p: &Path, max: u64) -> Result<Vec<u8>, String> {
    let admitted = |m: fs::Metadata| {
        if !m.is_file() {
            Err("input must be a regular file".to_string())
        } else if m.len() > max {
            Err("input too large".to_string())
        } else {
            Ok(())
        }
    };
    admitted(fs::metadata(p).map_err(|e| e.to_string())?)?;
    let f = fs::File::open(p).map_err(|e| e.to_string())?;
    admitted(f.metadata().map_err(|e| e.to_string())?)?;
    let mut bytes = Vec::new();
    f.take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > max {
        return Err("input too large".into());
    }
    Ok(bytes)
}

/// Publish a finished save without replacing an existing path. The scratch file and
/// final path must be in the same directory; dropping the scratch cannot remove a
/// completed hard link. A write error never creates an apparent save at the target.
pub fn write_save_new(p: &Path, b: &[u8]) -> Result<(), String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NONCE: AtomicU64 = AtomicU64::new(0);
    let name = p.file_name().ok_or("save needs a file name")?;
    if name.is_empty() {
        return Err("save needs a file name".into());
    }
    let dir = p
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let scratch = dir.join(format!(
        ".aero-save-{}-{}",
        crate::session_identity(),
        NONCE.fetch_add(1, Ordering::Relaxed)
    ));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&scratch)
        .map_err(|e| e.to_string())?;
    let staged = file.write_all(b).and_then(|()| file.sync_all());
    drop(file);
    let published = staged.and_then(|()| fs::hard_link(&scratch, p));
    if let Err(e) = fs::remove_file(&scratch) {
        eprintln!("Temporary save cleanup failed: {e}");
    }
    published.map_err(|e| e.to_string())?;
    // The file bytes have already been synced. Not every filesystem supports
    // syncing directory metadata. Report that limit without claiming no save exists.
    if let Err(e) = fs::File::open(dir).and_then(|dir| dir.sync_all()) {
        eprintln!("Save created, but directory sync failed: {e}");
    }
    Ok(())
}
