//! Shared complete, no-replacement save publication for the lobby and standalone game.
use std::{
    fs,
    io::{ErrorKind, Read, Seek, Write},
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
    publish(p, b, |_, _| {})
}

fn publish(p: &Path, b: &[u8], mut stage: impl FnMut(&str, &Path)) -> Result<(), String> {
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
        .read(true)
        .open(&scratch)
        .map_err(|e| e.to_string())?;
    stage("created", &scratch);
    let published = (|| -> std::io::Result<()> {
        let (first, rest) = b.split_at(b.len() / 2);
        file.write_all(first)?;
        stage("partial", &scratch);
        file.write_all(rest)?;
        stage("written", &scratch);
        file.sync_all()?;
        stage("synced", &scratch);
        // Check the staged bytes before making a generation discoverable.
        file.rewind()?;
        let mut actual = Vec::with_capacity(b.len());
        file.take(b.len() as u64 + 1).read_to_end(&mut actual)?;
        if actual != b {
            return Err(std::io::Error::new(
                ErrorKind::InvalidData,
                "save readback mismatch",
            ));
        }
        stage("verified", &scratch);
        fs::hard_link(&scratch, p)?;
        stage("published", &scratch);
        Ok(())
    })();
    if let Err(e) = fs::remove_file(&scratch) {
        eprintln!("Temporary save cleanup failed: {e}");
    }
    published.map_err(|e| e.to_string())?;
    stage("cleaned", p);
    // The file bytes have already been synced. Not every filesystem supports
    // syncing directory metadata. Report that limit without claiming no save exists.
    if let Err(e) = fs::File::open(dir).and_then(|dir| dir.sync_all()) {
        eprintln!("Save created, but directory sync failed: {e}");
    }
    stage("complete", p);
    Ok(())
}

#[cfg(test)]
mod reliability {
    use super::*;
    use crate::slots::Slot;
    use std::process::Command;

    #[test]
    fn failed_readback_does_not_publish() {
        let dir = std::env::temp_dir().join(format!("aero-readback-{}", crate::session_identity()));
        fs::create_dir(&dir).unwrap();
        let dest = dir.join("save");
        for changed in [&b"bad!"[..], b"good+", b"go"] {
            let error = publish(&dest, b"good", |phase, path| {
                if phase == "synced" {
                    fs::write(path, changed).unwrap();
                }
            })
            .unwrap_err();
            assert!(error.contains("readback mismatch"));
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        }
        fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn interrupted_publication() {
        const NAME: &str = "persistence::reliability::interrupted_publication";
        if let Ok(phase) = std::env::var("AERO_TEST_STOP_PHASE") {
            let dir = PathBuf::from(std::env::var_os("AERO_TEST_DIRECTORY").unwrap());
            let data = fs::read(dir.join("prepared")).unwrap();
            publish(
                &dir.join("progress-00000000000000000002.json"),
                &data,
                |at, _| {
                    if phase == at {
                        std::process::exit(77);
                    }
                },
            )
            .unwrap();
            panic!("unreached stop phase");
        }
        let root =
            std::env::temp_dir().join(format!("aero-interruption-{}", crate::session_identity()));
        fs::create_dir(&root).unwrap();
        let (mut slot, mut world) = Slot::open(&root, None).unwrap();
        slot.publish(&world).unwrap();
        world.step(Default::default()).unwrap();
        slot.publish(&world).unwrap();
        let old = "progress-00000000000000000001.json";
        let new = "progress-00000000000000000002.json";
        for phase in [
            "created",
            "partial",
            "written",
            "synced",
            "verified",
            "published",
            "cleaned",
            "complete",
        ] {
            let dir = root.join(phase);
            fs::create_dir(&dir).unwrap();
            fs::copy(root.join(old), dir.join(old)).unwrap();
            fs::copy(root.join(new), dir.join("prepared")).unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", NAME])
                .env("AERO_TEST_STOP_PHASE", phase)
                .env("AERO_TEST_DIRECTORY", &dir)
                .output()
                .unwrap()
                .status;
            assert_eq!(status.code(), Some(77), "{phase}");
            let after_link = matches!(phase, "published" | "cleaned" | "complete");
            assert_eq!(
                Slot::open(&dir, None).unwrap().1.tick(),
                u64::from(after_link),
                "{phase}"
            );
            assert_eq!(Slot::open(&dir, Some(1)).unwrap().1.tick(), 0);
            assert_eq!(
                fs::read(dir.join(old)).unwrap(),
                fs::read(root.join(old)).unwrap()
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "requires a private 64 KiB tmpfs, see integration/full_disk.sh"]
    fn no_space_preserves_previous_generation() {
        let dir = PathBuf::from(std::env::var_os("AERO_EMPTY_TMPFS").unwrap());
        let (mut slot, mut world) = Slot::open(&dir, None).unwrap();
        assert_eq!(slot.publish(&world), Ok(1));
        world.step(Default::default()).unwrap();
        let filler = dir.join("filler");
        let mut f = fs::File::create_new(&filler).unwrap();
        assert_eq!(
            f.write_all(&[0; 65536]).unwrap_err().raw_os_error(),
            Some(28)
        );
        drop(f);
        assert!(slot.publish(&world).unwrap_err().contains("os error 28"));
        assert_eq!(Slot::open(&dir, None).unwrap().1.tick(), 0);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_file(filler).unwrap();
        assert_eq!(slot.publish(&world), Ok(2));
        assert_eq!(Slot::open(&dir, None).unwrap().1.tick(), 1);
    }
}
