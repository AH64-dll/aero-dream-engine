use aero_content::{
    cooker::{cook, load, object_path},
    k2::CookPlan,
    overlay::{Edit, Workspace},
    Manifest, LOBBY,
};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NONCE: AtomicU64 = AtomicU64::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "aero-k2-cache-{}-{}",
            std::process::id(),
            NONCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn canceled_bad_and_repaired_cache_leave_good_digest_usable() {
    let tmp = Temp::new();
    let m = Manifest::parse(LOBBY).unwrap();
    let before = cook(&m, &tmp.0, |_| false).unwrap();
    let prefix = before.digest.clone();
    assert_eq!(load(&tmp.0, &prefix).unwrap().encode(), m.encode());
    let w = Workspace::new(m.clone()).unwrap();
    let edit = w
        .stage(1, w.digest(), &[Edit::fog_milli(75), Edit::start_ticks(4)])
        .unwrap();
    let candidate_hash = edit.digest();
    let canceled = cook(edit.manifest(), &tmp.0, |n| n >= 5).unwrap_err();
    assert_eq!(canceled.code, "canceled");
    assert!(!tmp.0.join("indexes").join(candidate_hash).exists());
    assert_eq!(
        load(&tmp.0, &prefix)
            .unwrap()
            .get("lobby.fog")
            .unwrap()
            .float("density")
            .unwrap(),
        0.04
    );
    let new = cook(edit.manifest(), &tmp.0, |_| false).unwrap();
    assert_eq!(new.digest, candidate_hash);
    let plan = CookPlan::from_manifest(edit.manifest()).unwrap();
    let o = &plan.objects["lobby.fog"];
    let path = object_path(&tmp.0, &o.digest).unwrap();
    let good = fs::read(&path).unwrap();
    let mut torn = good.clone();
    torn[14] ^= 8;
    fs::write(&path, torn).unwrap();
    assert_eq!(
        load(&tmp.0, candidate_hash).unwrap_err().code,
        "invalid-artifact"
    );
    assert!(load(&tmp.0, &prefix).is_ok());
    let repair = cook(edit.manifest(), &tmp.0, |_| false).unwrap();
    assert_eq!(repair.repaired, ["lobby.fog"]);
    assert_eq!(repair.written, ["lobby.fog"]);
    assert_eq!(repair.hits, 30);
    assert_eq!(fs::read(path).unwrap(), good);
    assert_eq!(
        load(&tmp.0, candidate_hash).unwrap().encode(),
        edit.manifest().encode()
    );
    let ip = tmp.0.join("indexes").join(candidate_hash);
    fs::write(&ip, b"damaged").unwrap();
    assert_eq!(
        load(&tmp.0, candidate_hash).unwrap_err().code,
        "invalid-index"
    );
    assert!(load(&tmp.0, &prefix).is_ok());
    let fixed = cook(edit.manifest(), &tmp.0, |_| false).unwrap();
    assert_eq!(fixed.hits, 31);
    assert!(load(&tmp.0, candidate_hash).is_ok());
    assert!(load(&tmp.0, "../indexes/").is_err());
}
#[test]
fn concurrent_identical_builds_publish_only_complete_artifacts() {
    let tmp = Temp::new();
    let m = Manifest::parse(LOBBY).unwrap();
    let guards = std::sync::Barrier::new(4);
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    guards.wait();
                    cook(&m, &tmp.0, |_| false).unwrap().digest
                })
            })
            .collect();
        let results = handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>();
        assert!(results.iter().all(|h| h == &results[0]));
        assert_eq!(load(&tmp.0, &results[0]).unwrap().encode(), m.encode());
    });
    assert_eq!(fs::read_dir(tmp.0.join("objects")).unwrap().count(), 31);
    assert_eq!(fs::read_dir(tmp.0.join("indexes")).unwrap().count(), 1);
}

#[test]
fn export_ignores_unrelated_files_and_can_boot_without_any_source() {
    let tmp = Temp::new();
    let root = tmp.0.join("cache");
    let orphan = tmp.0.join("unused-data");
    fs::write(&orphan, b"not a game dependency").unwrap();
    let m = Manifest::parse(LOBBY).unwrap();
    let current = cook(&m, &root, |_| false).unwrap();
    fs::write(root.join("download.tmp"), b"unrelated").unwrap();
    let w = Workspace::new(m.clone()).unwrap();
    let edit = w.stage(1, w.digest(), &[Edit::fog_milli(270)]).unwrap();
    let old = cook(edit.manifest(), &root, |_| false).unwrap();
    let dest = tmp.0.join("export");
    aero_content::cooker::export(&root, std::slice::from_ref(&current.digest), &dest).unwrap();
    assert_eq!(fs::read_dir(dest.join("indexes")).unwrap().count(), 1);
    assert!(!dest.join("indexes").join(old.digest).exists());
    assert!(!dest.join("download.tmp").exists());
    assert_eq!(load(&dest, &current.digest).unwrap().encode(), m.encode());
    assert_eq!(
        fs::read_to_string(dest.join("CREDITS.tsv"))
            .unwrap()
            .lines()
            .count(),
        32
    );
    assert!(aero_content::cooker::export(&root, &[current.digest], &dest).is_err());
    assert_eq!(fs::read(orphan).unwrap(), b"not a game dependency");
}
