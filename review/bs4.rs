//! Independent Seat-E owned negative using the actual game's Broken Sky room.
use aero_app::adventure::{scene, ROUTE};
use aero_content::k2::sha256;
use aero_presentation::pbr::OfflineRenderer;
use aero_simulation::adventure::{parse_adventure_input, Adventure};
use serde_json::json;
use std::{fs, path::PathBuf};
fn run() -> Result<(), String> {
    let dest = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("supply report directory")?,
    );
    fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    let mut game = Adventure::new();
    let mut hit = false;
    for i in parse_adventure_input(ROUTE)? {
        game.step(i).map_err(str::to_string)?;
        if game.view().area == "broken-sky" {
            hit = true;
            break;
        }
    }
    if !hit {
        return Err("ordinary recorded inputs did not reach Broken Sky".into());
    }
    let world_before = sha256(&game.checkpoint());
    let mut v = scene(&game)?;
    let mut gl = OfflineRenderer::new(320, 180)?;
    let current = gl.prepare_overlay(v.tag.generation, 0.04, None)?;
    gl.commit_overlay().ok_or("missing good program")?;
    v.tag.shader = current.shader_sha256.clone();
    let before = gl.render_area(&v, "broken-sky", false)?;
    before.require(&v.tag)?;
    let bad = include_str!("../shaders/refuse-fixture.frag");
    let generation = v.tag.generation + 1;
    let diagnostic = match gl.prepare_overlay(generation, 0.08, Some(bad)) {
        Ok(_) => return Err("invalid fragment prepared".into()),
        Err(e) => e,
    };
    if gl.commit_overlay().is_some() || gl.active_overlay() != Some(&current) {
        return Err("rejected program replaced current".into());
    }
    let after = gl.render_area(&v, "broken-sky", false)?;
    after.require(&v.tag)?;
    let mut rejected = v.tag.clone();
    rejected.generation = generation;
    rejected.shader = sha256(bad.as_bytes());
    if after.require(&rejected).is_ok()
        || world_before != sha256(&game.checkpoint())
        || before.pixels != after.pixels
    {
        return Err("invalid candidate claimed evidence or changed live output".into());
    }
    let colors = after
        .pixels
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    if colors < 8 || diagnostic.trim().is_empty() {
        return Err("blank retained scene or missing diagnosis".into());
    }
    for (name, cap) in [("before.ppm", &before), ("retained.ppm", &after)] {
        fs::write(dest.join(name), cap.ppm()).map_err(|e| e.to_string())?;
    }
    let obj = json!({"status":"pass","case":"BS4","area":game.view().area,"scope":"actual standalone game Broken Sky room via normal recorded inputs; offscreen forward rendering, not fresh autonomous discovery or display proof","tick":v.tag.tick,"build":v.tag.build,"session":v.tag.session,"content":v.tag.content,"rule":v.tag.rule,"shader":v.tag.shader,"camera":v.tag.camera,"generation_retained":v.tag.generation,"generation_rejected":generation,"world_sha256":world_before,"candidate_fragment_sha256":sha256(bad.as_bytes()),"candidate_source":"shaders/refuse-fixture.frag","diagnostic":format!("shaders/refuse-fixture.frag: candidate fragment rejected; {diagnostic}"),"raw_driver_diagnostic":diagnostic,"next_action":"Correct the undefined fragment variable in shaders/refuse-fixture.frag, stage on the current base, and rerun; no source or world changes applied.","renderer":before.renderer,"origin":"offscreen","capture_bytes":after.ppm().len(),"before_sha256":sha256(&before.ppm()),"after_sha256":sha256(&after.ppm()),"unique_rgba":colors,"candidate_capture_refused":true});
    fs::write(
        dest.join("receipt.json"),
        serde_json::to_vec_pretty(&obj).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    println!(
        "BS4 PASS: actual room tick {}, old image retained, invalid frame refused",
        v.tag.tick
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
