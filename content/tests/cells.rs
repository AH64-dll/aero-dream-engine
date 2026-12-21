use aero_content::{
    art::original_art,
    cells::{CellCache, Unload},
};
use std::{fs, path::Path};
#[test]
fn live_ref_survives_eviction_and_reloads_new_generation() {
    let a = original_art().unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/content/src/sceneart");
    let mut c = CellCache::from_art(&path, &a, 8000).unwrap();
    let dock = c.acquire("valley.dock").unwrap();
    let dock2 = c.acquire("valley.dock").unwrap();
    assert_eq!(c.unload("valley.dock"), Unload::Deferred(2));
    assert!(c.acquire("valley.dock").is_err());
    let g = c.acquire("valley.garden").unwrap();
    assert!(dock.files["signal-lamp.glb"].starts_with(b"glTF"));
    let gen = dock.generation;
    drop(dock);
    c.collect();
    assert_eq!(c.unload("valley.dock"), Unload::Deferred(1));
    drop(dock2);
    c.collect();
    let new = c.acquire("valley.dock").unwrap();
    assert!(new.generation > gen);
    assert_eq!(c.telemetry().hits, 1);
    assert_eq!(c.telemetry().loaded, 3);
    assert_eq!(c.telemetry().evicted, 1);
    assert_eq!(c.telemetry().resident_bytes, new.bytes + g.bytes);
    assert_eq!(
        c.telemetry().storage_bytes,
        (2 * new.bytes + g.bytes) as u64
    );
}
#[test]
fn tamper_or_pressure_retains_current_live_content() {
    let a = original_art().unwrap();
    let orig = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/content/src/sceneart");
    let tmp = std::env::temp_dir().join(format!("aero-cells-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    for file in a.sources.keys() {
        fs::copy(orig.join(file), tmp.join(file)).unwrap();
    }
    let mut c = CellCache::from_art(&tmp, &a, 3200).unwrap();
    let dock = c.acquire("valley.dock").unwrap();
    assert!(c.acquire("valley.garden").unwrap_err().contains("pinned"));
    let id = dock.generation;
    fs::write(tmp.join("garden-stack.png"), b"corrupt").unwrap();
    assert!(c
        .acquire("valley.garden")
        .unwrap_err()
        .contains("hash mismatch"));
    assert_eq!(c.acquire("valley.dock").unwrap().generation, id);
    assert_eq!(c.telemetry().resident_bytes, dock.bytes);
    std::fs::remove_dir_all(tmp).unwrap();
}
