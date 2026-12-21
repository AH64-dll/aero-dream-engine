//! Standalone, evaluator-only fixed cameras; never a discovery or game-play receipt.
#[cfg(target_os = "linux")]
fn run() -> Result<(), String> {
    use aero_presentation::{pbr::*, *};
    use std::{collections::BTreeSet, fs, path::PathBuf};
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: chapter-probe DIR [BUILD]")?
        .into();
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let room = include_str!("../../../fixtures/gameplay/adventure/rooms.csv");
    let mut gl = OfflineRenderer::new(640, 360)?;
    let mut records = String::new();
    for area in [
        "deep-end",
        "dream-lab",
        "neighborhood",
        "lullaby",
        "arcade",
        "broken-sky",
    ] {
        let mut things = Vec::new();
        for line in room.lines().skip(1) {
            let a: Vec<_> = line.split(',').collect();
            if a[0] != area {
                continue;
            }
            let fl = |i: usize| {
                a[i].parse::<f32>()
                    .map(|x| x / 1000.)
                    .map_err(|e| e.to_string())
            };
            let (c, m) = match a[2] {
                "valve" => ([238, 124, 80], Material::Metal),
                "portal" => ([82, 191, 185], Material::Glow),
                "enemy" => ([238, 130, 155], Material::Metal),
                "toy" => ([216, 184, 106], Material::Metal),
                "memory" => ([247, 197, 123], Material::Glow),
                "beacon" => ([108, 211, 163], Material::Glow),
                _ => ([158, 172, 170], Material::Matte),
            };
            things.push(Shape::cube(
                a[1],
                [fl(3)?, fl(4)?, fl(5)?],
                [fl(6)? * 2., fl(7)? * 2., fl(8)? * 2.],
                c,
                m,
            ));
        }
        let mut tag = example_tag();
        tag.build = std::env::args()
            .nth(2)
            .unwrap_or_else(|| "working-preview".into());
        tag.tick = 30;
        tag.camera = "art-calibration".into();
        tag.content = format!("original-rooms/{area}");
        let scene = SceneView {
            tag,
            camera: PlayerCamera {
                eye: [0., 1.55, 0.45],
                target: [0., 1.03, -3.1],
                fov_deg: 70.,
                up: [0., 1., 0.],
            },
            sky: [0.1, 0.2, 0.3],
            shapes: things,
            prompt: None,
        };
        let mut a = scene.clone();
        decorate_adventure(&mut a, area, false);
        let cap = gl.render_area(&a, area, false)?;
        let colors: BTreeSet<_> = cap.pixels.iter().map(|p| p[..3].to_vec()).collect();
        if colors.len() < 130 {
            return Err(format!("{area} no visual variation"));
        }
        let mut late = scene.clone();
        late.tag.tick = 210;
        late.tag.frame += 1;
        decorate_adventure(&mut late, area, false);
        let b = gl.render_area(&late, area, false)?;
        let delta = cap
            .pixels
            .iter()
            .zip(&b.pixels)
            .filter(|(x, y)| x != y)
            .count();
        let mut hold = scene.clone();
        decorate_adventure(&mut hold, area, true);
        let h1 = gl.render_area(&hold, area, true)?;
        hold.tag.tick = 210;
        hold.tag.frame += 1;
        let h2 = gl.render_area(&hold, area, true)?;
        if h1.pixels != h2.pixels {
            return Err(format!("{area} reduced motion was not steady"));
        }
        fs::write(out.join(format!("{area}.ppm")), cap.ppm()).map_err(|e| e.to_string())?;
        records.push_str(&format!(
            "{area},objects={},colors={},moving_pixels={},steady_mode_unchanged=true\n",
            a.shapes.len(),
            colors.len(),
            delta
        ));
        if area == "deep-end" {
            let mut below = hold;
            below.camera.eye[1] = -0.6;
            below.camera.target[1] = -0.35;
            let c = gl.render_area(&below, area, true)?;
            let diff = c
                .pixels
                .iter()
                .zip(&h2.pixels)
                .filter(|(x, y)| x != y)
                .count();
            if diff < 50000 {
                return Err("underwater optical branch missing".into());
            }
            fs::write(out.join("deep-end-under.ppm"), c.ppm()).map_err(|e| e.to_string())?;
            records.push_str(&format!("underwater_diagnostic_changed={diff}\n"));
        }
    }
    let report=format!("origin=evaluator-art-calibration, not ordinary play\nbackend={}\nresolution=640x360\nreflection=procedural environment, not full scene reflection\nwater_optics=analytical, nonvolumetric\nhuman_mood=not_assessed\n{}",gl.driver,records);
    fs::write(out.join("chapter-art.txt"), &report).map_err(|e| e.to_string())?;
    print!("{report}");
    Ok(())
}
fn main() {
    #[cfg(target_os = "linux")]
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
    #[cfg(not(target_os = "linux"))]
    std::process::exit(2)
}
