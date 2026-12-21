//! Isolated, quality-matched visible-prop experiment; installed assets and simulation deliberately constant.
use aero_presentation::{
    example_tag, pbr::OfflineRenderer, Material, MeshKind, PlayerCamera, SceneView, Shape,
};
use std::{fs, io::Write, path::Path, time::Instant};
fn rss() -> String {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .map(|l| l.split_whitespace().nth(1).unwrap_or("?").into())
        })
        .unwrap_or_else(|| "unknown".into())
}
fn scene(count: usize) -> SceneView {
    let mut shapes = vec![];
    for j in 0..count / 10 {
        for i in 0..10 {
            let s = 0.105;
            let mut p = Shape::cube(
                &format!("scale.{j}.{i}"),
                [
                    (i as f32 - 4.5) * 0.42,
                    (if j % 2 == 0 {
                        -(j as f32 / 2.)
                    } else {
                        j.div_ceil(2) as f32
                    }) * 0.27,
                    -3.6,
                ],
                [s * 1.7, s * 1.7, s * 1.7],
                [178, 208, 163],
                Material::Metal,
            );
            p.mesh = MeshKind::Bevel;
            shapes.push(p)
        }
    }
    SceneView {
        tag: example_tag(),
        camera: PlayerCamera {
            eye: [0., 0., 0.],
            target: [0., 0., -1.],
            fov_deg: 65.,
            up: [0., 1., 0.],
        },
        sky: [0.09, 0.16, 0.22],
        shapes,
        prompt: None,
    }
}
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let dir = Path::new(args.first().ok_or("output dir")?);
    let trials: usize = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(50);
    if !(1..=100_000).contains(&trials) {
        return Err("out of range".into());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut csv = fs::File::create(dir.join("frame-timings.csv")).map_err(|e| e.to_string())?;
    writeln!(csv,"count,capture,kind,trial,draw_submit_us,fence_wait_us,readback_us,pack_us,total_us,rss_kib").unwrap();
    let big = scene(100);
    let small = scene(10);
    for (a, b) in small.shapes.iter().zip(&big.shapes) {
        if a.id != b.id
            || a.center != b.center
            || a.size != b.size
            || a.rotation != b.rotation
            || a.mesh != b.mesh
            || a.material != b.material
            || a.color != b.color
            || a.roughness != b.roughness
        {
            return Err("shared-ten changed".into());
        }
    }
    let mut driver = String::new();
    for (count, cap) in [(10, false), (100, true), (100, false), (10, true)] {
        let mut g = OfflineRenderer::new(1920, 1080)?;
        driver.clone_from(&g.driver);
        let mut v = scene(count);
        let mut first = vec![];
        for trial in 0..=trials {
            v.tag.frame = trial as u64;
            let t = Instant::now();
            let c = if cap {
                Some(g.render(&v)?)
            } else {
                g.benchmark_draw(&v)?;
                None
            };
            let dt = t.elapsed().as_micros();
            let a = g.last_timing();
            writeln!(
                csv,
                "{count},{cap},{},{trial},{},{},{},{},{dt},{}",
                if trial == 0 { "cold" } else { "warm" },
                a.submit_micros,
                a.fence_micros,
                a.readback_micros,
                a.hud_pack_micros,
                rss()
            )
            .unwrap();
            if let Some(c) = c {
                if trial == 0 {
                    first = c.pixels.clone();
                    fs::write(dir.join(format!("visible-{count}.ppm")), c.ppm())
                        .map_err(|e| e.to_string())?;
                } else if c.pixels != first {
                    return Err("unstable fixed workload".into());
                }
            }
        }
        // Visibility independently tested by erasing one item for each isolated projected region.
        if cap {
            for id in 0..count {
                let mut off = v.clone();
                off.shapes.remove(id);
                let c = g.render(&off)?;
                if !first.iter().zip(c.pixels.iter()).any(|(x, y)| x != y) {
                    return Err(format!("object {id} not visible"));
                }
            }
        }
    }
    fs::write(dir.join("scope.txt"),format!("driver={driver}\n1920x1080, 65deg, fixed lighting, 1 material, identical draw/capture scene; 10 or 100 individually visible bevel meshes, one geometry/material resource; zero simulation and disk change; 30+ unchanged controls; draw includes CPU+driver submission, fence waits are CPU wall, NOT independent GPU timestamps. No desktop swap or HUD in this experiment. No physical Victus, GPU VRAM or power measurement.\n")).map_err(|e|e.to_string())?;
    Ok(())
}
