#[cfg(target_os = "linux")]
fn run() -> Result<(), String> {
    use aero_presentation::{pbr::*, *};
    let scene = || SceneView {
        tag: example_tag(),
        camera: PlayerCamera {
            eye: [0., 0., 0.],
            target: [0., 0., -1.],
            fov_deg: 60.,
            up: [0., 1., 0.],
        },
        sky: [0.11, 0.19, 0.27],
        shapes: vec![Shape::cube(
            "lab.test",
            [0., 0., -5.],
            [3., 3., 0.55],
            [65, 149, 166],
            Material::Tile,
        )],
        prompt: None,
    };
    let mut a = OfflineRenderer::new(128, 72)?;
    let sa = scene();
    let original = a.render(&sa)?;
    let mut b = OfflineRenderer::new(128, 72)?;
    let mut sb = scene();
    b.prepare_overlay(2, 0.3, None)?;
    let t = b.commit_overlay().ok_or("no stage")?;
    sb.tag.shader = t.shader_sha256;
    sb.tag.generation = 2;
    let altered = b.render(&sb)?;
    if altered.pixels == original.pixels {
        return Err("fault fixture no effect".into());
    }
    drop(a);
    if b.render(&sb)?.pixels != altered.pixels {
        return Err("dropping prior owner destroyed new resource".into());
    }
    let mut c = OfflineRenderer::new(128, 72)?;
    let trial = c.render(&sa)?;
    if trial.pixels != original.pixels {
        return Err("rollback candidate differs".into());
    }
    let _ = b.render(&sb)?;
    drop(c);
    if b.render(&sb)?.pixels != altered.pixels {
        return Err("aborting staged device destroyed committed device".into());
    }
    let mut d = OfflineRenderer::new(128, 72)?;
    let final_old = d.render(&sa)?;
    drop(b);
    if d.render(&sa)?.pixels != final_old.pixels {
        return Err("post-rollback old resource was lost".into());
    }
    println!("two-live-renderers=true drop-previous=true abort-staged=true drop-committed-after-rollback=true all-post-drop-reads-byte-identical=true driver={}",d.driver);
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
