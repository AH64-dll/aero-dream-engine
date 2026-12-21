//! AD21 visible-prop and visual-particle density sweeps at 1920x1080 offscreen (readback=off).
//! Reports setup ms, warm p50/p95/p99/max frame ms, active GL renderer, and VmRSS KiB.
use aero_presentation::{
    example_tag, pbr::OfflineRenderer, Material, MeshKind, PlayerCamera, SceneView, Shape,
};
use std::time::Instant;

fn rss_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse().ok())
        })
        .unwrap_or(0)
}

fn build_scene(props: usize, particles: usize) -> SceneView {
    let mut shapes = Vec::with_capacity(props + particles);
    for i in 0..props {
        let col = (i % 12) as f32;
        let row = (i / 12) as f32;
        let mut s = Shape::cube(
            &format!("prop.{i}"),
            [
                -5.5 + col * 1.0,
                0.35 + (i % 4) as f32 * 0.25,
                -2.5 - row * 0.9,
            ],
            [0.42, 0.42, 0.42],
            [
                80 + ((i * 37) % 160) as u8,
                90 + ((i * 53) % 150) as u8,
                110 + ((i * 71) % 130) as u8,
            ],
            match (i % 5, i % 4) {
                (0, 1) => Material::Tile,
                (_, 2) => Material::Metal,
                (_, 3) => Material::Glow,
                _ => Material::Matte,
            },
        );
        s.mesh = match i % 5 {
            0 => MeshKind::Box,
            1 => MeshKind::Bevel,
            2 => MeshKind::Sphere,
            3 => MeshKind::Ring,
            _ => MeshKind::Bell,
        };
        shapes.push(s);
    }
    for i in 0..particles {
        let angle = (i as f32) * 0.618_034 * std::f32::consts::TAU;
        let radius = 0.3 + ((i % 20) as f32) * 0.14;
        let mut s = Shape::cube(
            &format!("mote.{i}"),
            [
                angle.cos() * radius,
                0.7 + ((i % 10) as f32) * 0.16,
                -2.6 + angle.sin() * radius * 0.8,
            ],
            [0.05, 0.04, 0.05],
            if i % 2 == 0 {
                [140, 235, 217]
            } else {
                [243, 160, 187]
            },
            Material::Glow,
        );
        s.mesh = MeshKind::Sphere;
        shapes.push(s);
    }
    SceneView {
        tag: example_tag(),
        camera: PlayerCamera::new([0., 1.8, 1.2], [0., 0.8, -3.5], 68.),
        sky: [0.12, 0.24, 0.38],
        shapes,
        prompt: None,
    }
}

fn measure(
    renderer: &mut OfflineRenderer,
    axis: &str,
    label: &str,
    props: usize,
    particles: usize,
) -> String {
    let t0 = Instant::now();
    let mut view = build_scene(props, particles);
    view.validate().unwrap();
    let setup_ms = t0.elapsed().as_secs_f64() * 1000.0;
    for i in 0..20u64 {
        view.tag.frame = i + 1;
        renderer.benchmark_draw(&view).unwrap();
    }
    let mut samples = Vec::with_capacity(120);
    for i in 0..120u64 {
        view.tag.frame = 100 + i;
        let s = Instant::now();
        renderer.benchmark_draw(&view).unwrap();
        samples.push(s.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(f64::total_cmp);
    let p50 = samples[59];
    let p95 = samples[114];
    let p99 = samples[118];
    let max = samples[119];
    let pass = p95 <= 16.7 && p99 <= 25.0;
    format!(
        "{{\"axis\":\"{axis}\",\"label\":\"{label}\",\"props\":{props},\"particles\":{particles},\"total_shapes\":{},\"setup_ms\":{setup_ms:.3},\"p50_ms\":{p50:.3},\"p95_ms\":{p95:.3},\"p99_ms\":{p99:.3},\"max_ms\":{max:.3},\"vm_rss_kib\":{},\"pass\":{pass}}}",
        props + particles,
        rss_kib()
    )
}

fn main() {
    let mut renderer = OfflineRenderer::new(1920, 1080).expect("1080p offscreen renderer");
    let warmup = build_scene(16, 16);
    renderer.benchmark_draw(&warmup).unwrap();
    let mut rows = Vec::new();
    for (label, count) in [
        ("1x", 50usize),
        ("2x", 100),
        ("4x", 200),
        ("8x", 400),
        ("16x", 800),
        ("24x", 1200),
    ] {
        rows.push(measure(&mut renderer, "visible_props", label, count, 0));
    }
    for (label, count) in [
        ("1x", 25usize),
        ("4x", 100),
        ("16x", 400),
        ("32x", 800),
        ("64x", 1600),
    ] {
        rows.push(measure(&mut renderer, "visual_particles", label, 50, count));
    }
    let driver = renderer.driver.replace('"', "'");
    println!(
        "{{\"width\":1920,\"height\":1080,\"readback\":false,\"driver\":\"{driver}\",\"results\":[{}]}}",
        rows.join(",")
    );
}
