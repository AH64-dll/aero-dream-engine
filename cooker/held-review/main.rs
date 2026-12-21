use aero_app::adventure::{scene_with, ROUTE};
use aero_content::{k2::sha256, scene_profile::Profile};
use aero_presentation::{pbr::OfflineRenderer, Capture, SceneView};
use aero_simulation::adventure::{parse_adventure_input, Adventure, AdventureInput};
use std::{collections::BTreeSet, fs, path::Path};
const W: u32 = 1920;
const H: u32 = 1080;
fn ids(v: &SceneView) -> BTreeSet<String> {
    v.shapes.iter().map(|s| s.id.clone()).collect()
}
fn projected(v: &SceneView, p: [f32; 3]) -> (usize, usize) {
    let a = v.camera.eye;
    let d = [
        v.camera.target[0] - a[0],
        v.camera.target[1] - a[1],
        v.camera.target[2] - a[2],
    ];
    let norm = |u: [f32; 3]| {
        let n = u.iter().map(|v| v * v).sum::<f32>().sqrt();
        u.map(|x| x / n)
    };
    let dot = |a: [f32; 3], b: [f32; 3]| a.into_iter().zip(b).map(|(i, j)| i * j).sum::<f32>();
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let f = norm(d);
    let side = norm(cross(f, [0., 1., 0.]));
    let up = cross(side, f);
    let r = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let scale = H as f32 / (2. * (v.camera.fov_deg.to_radians() / 2.).tan());
    let z = dot(r, f);
    assert!(z > 0.);
    (
        ((W as f32 * 0.5 + scale * dot(r, side) / z) as usize).clamp(16, W as usize - 17),
        ((H as f32 * 0.5 - scale * dot(r, up) / z) as usize).clamp(16, H as usize - 17),
    )
}
fn lin(c: u8) -> f64 {
    let x = c as f64 / 255.;
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}
fn crop_err(a: &Capture, b: &Capture, rect: (usize, usize, usize, usize)) -> f64 {
    let (x, y, w, h) = rect;
    let mut val = 0.;
    for j in y..y + h {
        for i in x..x + w {
            let k = j * W as usize + i;
            for c in 0..3 {
                val += (lin(a.pixels[k][c]) - lin(b.pixels[k][c])).abs();
            }
        }
    }
    val / (3 * w * h) as f64
}
fn compare(
    tag: &str,
    g: &mut OfflineRenderer,
    state: &Adventure,
    base: &Profile,
    mod_: &Profile,
    point: [f32; 3],
    out: &Path,
    changed_expected: bool,
) -> Result<(), String> {
    let checkpoint = state.checkpoint();
    let a = scene_with(state, base)?;
    let b = scene_with(state, mod_)?;
    assert_eq!(a.camera.eye, b.camera.eye);
    assert_eq!(a.camera.target, b.camera.target);
    assert_eq!(a.camera.fov_deg, b.camera.fov_deg);
    assert_eq!(a.tag.tick, b.tag.tick);
    assert_eq!(a.tag.shader, b.tag.shader);
    assert_ne!(a.tag.content, b.tag.content);
    let (ox, oy) = projected(&a, point);
    let roi = (ox - 12, oy - 8, 24, 16);
    let guard = (40, 40, 48, 48);
    let area = state.view().area;
    println!(
        "FIXED {tag}: camera={:?}->{:?} fov={} tick={} roi={roi:?} guard={guard:?}",
        a.camera.eye, a.camera.target, a.camera.fov_deg, a.tag.tick
    );
    let basecap = g.render_area(&a, &area, false)?;
    let mut max_null: f64 = 0.;
    for _ in 0..30 {
        let z = g.render_area(&a, &area, false)?;
        max_null = max_null
            .max(crop_err(&basecap, &z, roi))
            .max(crop_err(&basecap, &z, guard));
    }
    let dc = g.render_area(&b, &area, false)?;
    let changed = basecap
        .pixels
        .iter()
        .zip(&dc.pixels)
        .filter(|(a, b)| a != b)
        .count();
    let main = crop_err(&basecap, &dc, roi);
    let protected = crop_err(&basecap, &dc, guard);
    let threshold = (3. / 255.0f64).max(max_null + 1. / 255.);
    let ia = ids(&a);
    let ib = ids(&b);
    let added = ib.difference(&ia).cloned().collect::<Vec<_>>();
    let removed = ia.difference(&ib).cloned().collect::<Vec<_>>();
    let mut wrong = b.tag.clone();
    wrong.camera = "author".into();
    assert!(dc.require(&wrong).is_err());
    assert_eq!(checkpoint, state.checkpoint());
    fs::write(out.join(format!("{tag}-base.ppm")), basecap.ppm()).map_err(|e| e.to_string())?;
    fs::write(out.join(format!("{tag}-edit.ppm")), dc.ppm()).map_err(|e| e.to_string())?;
    println!("MEASURE {tag} raw_submitted_shapes={}=>{} added={added:?} removed={removed:?} px_delta={changed} roi_linear_MAE={main:.6} protected={protected:.6} max_30_null={max_null:.6} threshold={threshold:.6} state={} driver={}",ia.len(),ib.len(),sha256(&checkpoint),dc.renderer);
    if tag == "NB4" {
        assert_eq!(removed, ["street-hours"]);
        assert!(added.is_empty())
    } else {
        assert_eq!(added.len(), 6);
        assert!(added.iter().all(|i| i.starts_with("bs-chair-")));
        assert!(removed.is_empty())
    }
    if (!changed_expected && changed != 0)
        || (changed_expected && (changed == 0 || main <= threshold || protected > threshold))
    {
        return Err(format!("held image test failed: {tag}"));
    }
    Ok(())
}
fn run() -> Result<(), String> {
    let outarg = std::env::args().nth(1).ok_or("output folder missing")?;
    let out = Path::new(&outarg);
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let mut g = OfflineRenderer::new(W, H)?;
    let p = Profile::default();
    let nb = p
        .stage(&[("street_cutoff_m", "2")])
        .map_err(|e| e.to_string())?;
    let bs = p
        .stage(&[("broken_chair", "true")])
        .map_err(|e| e.to_string())?;
    let mut game = Adventure::new();
    game.apply_scene_profile(&p)?;
    let actions = parse_adventure_input(ROUTE)?;
    let mut prev = game.view().area;
    let mut pre_drain = false;
    let mut nb_done = false;
    let mut bs_done = false;
    let mut results = vec![];
    for input in actions {
        let events = game.step(input)?;
        let view = game.view();
        if !pre_drain
            && events
                .iter()
                .any(|e| e.kind == "unlock" && e.subject == "drain")
        {
            let old = game.checkpoint();
            let invalid = p
                .stage(&[
                    ("use_radius_mm", "850"),
                    ("drain_target", "aero:missing:drain"),
                ])
                .unwrap_err();
            assert_eq!(invalid.code, "missing-reference");
            assert_eq!(invalid.field, "drain_target");
            assert_eq!(p.use_radius_mm(), 700);
            assert_eq!(old, game.checkpoint());
            pre_drain = true;
            println!("DE3 rejection={invalid} atomic retained_before_exit_hash={} accepted_radius={} original_drain={}",sha256(&old),p.use_radius_mm(),p.drain_target());
        }
        if prev != view.area {
            if prev == "deep-end" {
                assert!(pre_drain);
                assert_eq!(view.area, "dream-lab");
                println!(
                    "PASS DE3 original route crossed to {} via ordinary controls at tick {}",
                    view.area, view.tick
                );
            }
            if view.area == "neighborhood" {
                let r = compare("NB4", &mut g, &game, &p, &nb, [0.3, 1.45, -3.6], out, true);
                println!("NB4 {r:?}");
                results.push(r);
                nb_done = true;
            }
            if view.area == "broken-sky" {
                let mut side = Adventure::restore(&game.checkpoint())?;
                let a = compare(
                    "BS3-hidden",
                    &mut g,
                    &side,
                    &p,
                    &bs,
                    [0., 0.81, -3.88],
                    out,
                    false,
                );
                for _ in 0..24 {
                    side.step(AdventureInput {
                        side: 1,
                        ..Default::default()
                    })?;
                }
                let b = compare(
                    "BS3-reveal",
                    &mut g,
                    &side,
                    &p,
                    &bs,
                    [0., 0.81, -3.88],
                    out,
                    true,
                );
                println!("BS3 hidden={a:?} reveal={b:?}");
                results.push(a);
                results.push(b);
                bs_done = true;
            }
            prev = view.area;
        }
    }
    if !pre_drain || !nb_done || !bs_done || results.iter().any(Result::is_err) {
        Err("one or more held cases did not pass all observations".into())
    } else {
        Ok(())
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
