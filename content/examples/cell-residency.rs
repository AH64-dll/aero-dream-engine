//! Content subsystem traversal only: storage pins, not a GPU upload or a game route.
use aero_content::{
    art::original_art,
    cells::{CellCache, Unload},
};
use std::path::Path;
fn main() -> Result<(), String> {
    let source = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "fixtures/content/src/sceneart".into());
    let art = original_art()?;
    let query = |point: [f32; 3]| {
        art.valley
            .cells
            .iter()
            .filter(|c| (0..3).all(|i| (point[i] - c.center[i]).abs() <= c.half[i]))
            .max_by_key(|c| c.priority)
            .map(|c| c.id.as_str())
    };
    let dock_id = query([0., 1., 0.]).ok_or("dock absent")?;
    let garden_id = query([3., -0.65, -13.]).ok_or("pool absent")?;
    assert_eq!(query([0., 0., -8.]), Some(dock_id));
    assert_eq!(query([100., 0., 0.]), None);
    let mut c = CellCache::from_art(Path::new(&source), &art, 8000)?;
    let a = c.acquire(dock_id)?;
    let b = c.acquire(dock_id)?;
    assert_eq!(c.unload(dock_id), Unload::Deferred(2));
    assert!(c.acquire(dock_id).is_err());
    let next = c.acquire(garden_id)?;
    assert_ne!(a.generation, next.generation);
    assert_eq!(c.telemetry().resident_bytes, a.bytes + next.bytes);
    let base = a.generation;
    let src_hash = aero_content::k2::sha256(&a.files["signal-lamp.glb"]);
    drop(a);
    c.collect();
    assert_eq!(c.unload(dock_id), Unload::Deferred(1));
    drop(b);
    c.collect();
    assert_eq!(c.telemetry().resident_bytes, next.bytes);
    let new = c.acquire(dock_id)?;
    assert!(new.generation > base);
    assert_eq!(
        aero_content::k2::sha256(&new.files["signal-lamp.glb"]),
        src_hash
    );
    println!("originals only; no claim that a GPU streamed these bytes; dock={} garden={} dock_generation={} reloaded_generation={} limit=8000; {:?}",new.bytes,next.bytes,base,new.generation,c.telemetry());
    Ok(())
}
