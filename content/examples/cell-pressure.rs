//! Sustained local disk-backed K2 lease pressure; payload telemetry, never GPU budget.
use aero_content::{
    art::original_art,
    cells::{CellCache, Unload},
    k2::sha256,
};
use std::{fs, path::Path, time::Instant};

fn main() -> Result<(), String> {
    let arg = std::env::args()
        .nth(1)
        .ok_or("isolated input directory required")?;
    let root = Path::new(&arg);
    let art = original_art()?;
    let budget = 3_500usize;
    let mut cells = CellCache::from_art(root, &art, budget)?;
    let dock_id = "valley.dock";
    let garden_id = "valley.garden";
    assert_eq!(
        sha256(&fs::read(root.join("garden-stack.png")).map_err(|e| e.to_string())?),
        art.sources["garden-stack.png"]
    );
    println!("round,elapsed_ns,loaded,hits,evicted,resident_bytes,resident_peak_bytes,staging_overlap_peak_bytes,storage_bytes,hash_check_ns,read_ns");
    for i in 1..=100 {
        let start = Instant::now();
        let low = cells.acquire(garden_id)?;
        let old = low.generation;
        assert!(cells.acquire(dock_id).unwrap_err().contains("pinned"));
        let low2 = cells.acquire(garden_id)?;
        assert_eq!(low2.generation, old);
        assert_eq!(cells.unload(garden_id), Unload::Deferred(2));
        drop(low);
        cells.collect();
        assert_eq!(cells.unload(garden_id), Unload::Deferred(1));
        drop(low2);
        cells.collect();
        assert_eq!(cells.telemetry().resident_bytes, 0);
        let anchor = cells.acquire(dock_id)?;
        assert!(cells.acquire(garden_id).is_err()); // High-priority entry stays, even post-lease.
        assert_eq!(cells.acquire(dock_id)?.generation, anchor.generation);
        assert!(anchor.generation > old && cells.telemetry().resident_bytes == anchor.bytes);
        assert_eq!(
            sha256(&anchor.files["signal-lamp.glb"]),
            art.sources["signal-lamp.glb"]
        );
        drop(anchor);
        assert_eq!(cells.unload(dock_id), Unload::Removed);
        let s = cells.telemetry();
        assert!(s.max_resident_bytes <= budget);
        assert!(
            s.max_old_plus_staged_bytes > budget && s.max_old_plus_staged_bytes <= 2 * budget + 1
        );
        assert_eq!(s.evicted, 2 * i);
        println!(
            "{},{},{},{},{},{},{},{},{},{},{}",
            i,
            start.elapsed().as_nanos(),
            s.loaded,
            s.hits,
            s.evicted,
            s.resident_bytes,
            s.max_resident_bytes,
            s.max_old_plus_staged_bytes,
            s.storage_bytes,
            s.hash_check_ns,
            s.storage_read_ns
        );
    }
    Ok(())
}
