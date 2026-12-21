// Standalone optional instrumented example; the shipping code does not import this driver.
use aero_app::adventure::{install_art, scene, ROUTE};
use aero_presentation::pbr::OfflineRenderer;
use aero_simulation::adventure::{parse_adventure_input, Adventure};
use serde_json::{json, Value};
use std::{fs, path::Path};
type R<T> = Result<T, String>;
include!("device_route.inc.rs");
fn main() -> R<()> {
    let s = std::env::args().nth(1).ok_or("output directory required")?;
    let p = Path::new(&s);
    let result = device_profile(p);
    let report = match &result {
        Ok(value) => json!({"binary_sha256":aero_app::binary_identity(),"observed":value}),
        Err(e) => json!({"failure":e,"binary_sha256":aero_app::binary_identity()}),
    };
    fs::write(
        p.join("DEVICE.json"),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    result.map(|_| ())
}
