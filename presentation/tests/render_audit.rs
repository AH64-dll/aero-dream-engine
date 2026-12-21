#![cfg(all(feature = "pbr", target_os = "linux"))]
use aero_presentation::{pbr::*, *};
fn view() -> SceneView {
    SceneView {
        tag: example_tag(),
        camera: PlayerCamera {
            eye: [0., 1.5, 0.35],
            target: [0., 0.5, -2.4],
            fov_deg: 68.,
            up: [0., 1., 0.],
        },
        sky: [0.10, 0.20, 0.30],
        shapes: vec![],
        prompt: None,
    }
}
fn save(name: &str, c: &Capture) {
    if let Some(dir) = std::env::var_os("AERO_C_FRAME_RECEIPTS") {
        let path = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join(format!("{name}.ppm")), c.ppm()).unwrap();
    }
}
fn changed(a: &Capture, b: &Capture) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(x, y)| x != y)
        .count()
}
#[test]
#[ignore = "requires EGL/OpenGL, e.g. surfaceless llvmpipe"]
fn reduced_motion_scatter_stays_visible_steadily_then_expires_and_long_prompt_wraps() {
    let mut g = OfflineRenderer::new(640, 360).unwrap();
    let s = view();
    let ordinary = |g: &mut OfflineRenderer, age, reduced, id| {
        let mut x = s.clone();
        x.tag.frame = id;
        add_scatter_with_motion(&mut x, Some(age), 50, 952_147, reduced);
        let cap = g.render_area(&x, "dream-lab", reduced).unwrap();
        cap.require(&x.tag).unwrap();
        cap
    };
    let a = ordinary(&mut g, 4, false, 1);
    let b = ordinary(&mut g, 35, false, 2);
    let r1 = ordinary(&mut g, 4, true, 3);
    let r2 = ordinary(&mut g, 35, true, 4);
    let end = ordinary(&mut g, 50, true, 5);
    let empty = g.render_area(&s, "dream-lab", true).unwrap();
    assert!(changed(&a, &b) > 100);
    assert!(changed(&r1, &empty) > 100);
    assert_eq!(r1.pixels, r2.pixels);
    assert_eq!(end.pixels, empty.pixels);
    for (n, c) in [
        ("scatter-normal-first", a),
        ("scatter-normal-later", b),
        ("scatter-steady-first", r1),
        ("scatter-steady-later", r2),
        ("scatter-expired", end),
    ] {
        save(n, &c);
    }
    let mut p = s.clone();
    p.prompt=Some("DREAM-LAB | Use the desk to scatter it; leave the footprint and solve the console | F: retry".into());
    let cap = g.render_area(&p, "dream-lab", true).unwrap();
    for (top, bottom) in [(322, 335), (340, 353)] {
        let rows = cap.crop(&p.tag, 0, top, 640, bottom - top).unwrap();
        assert!(rows.contains(&[213, 247, 241, 255]));
    }
    assert!(
        cap.crop(&p.tag, 0, 0, 640, 314).unwrap() == empty.crop(&s.tag, 0, 0, 640, 314).unwrap()
    );
    save("hud-long-prompt", &cap);
    println!(
        "{}; genuine normal/reduced/expired pixels and 2-line HUD checked",
        g.driver
    );
}
fn art(pixel: [u8; 4]) -> ImportedArt {
    ImportedArt {
        lamp_poses: vec![vec![[0., 0., 0.], [0., 1., 0.], [1., 0., 0.]]],
        lamp_normals: vec![[0., 0., 1.]; 3],
        lamp_indices: vec![0, 1, 2],
        lamp_albedo_linear: [0.1, 0.3, 0.8, 1.],
        lamp_roughness: 0.4,
        lamp_metallic: 0.1,
        width: 1,
        height: 1,
        layers: vec![vec![pixel]],
        step_m: 0.05,
        half_m: [0.17, 0.15, 0.22],
    }
}
#[test]
#[ignore = "requires EGL/OpenGL, e.g. surfaceless llvmpipe"]
fn transparent_layer_is_noop_but_opaque_drawing_and_invalid_alpha_refusal_are_real() {
    let mut g = OfflineRenderer::new(640, 360).unwrap();
    let s = view();
    let empty = g.render_area(&s, "neighborhood", true).unwrap();
    g.install_art(art([66, 99, 139, 0])).unwrap();
    let clear = g.render_area(&s, "neighborhood", true).unwrap();
    assert_eq!(empty.pixels, clear.pixels);
    g.install_art(art([221, 139, 60, 255])).unwrap();
    let opaque = g.render_area(&s, "neighborhood", true).unwrap();
    assert!(changed(&empty, &opaque) > 100);
    assert!(g.install_art(art([221, 139, 60, 125])).is_err());
    let after = g.render_area(&s, "neighborhood", true).unwrap();
    assert_eq!(after.pixels, opaque.pixels);
    save("atlas-empty", &empty);
    save("atlas-opaque", &opaque);
    println!("{}; atlas opaque pixels {}, zero for valid transparent; invalid partial alpha preserved art",g.driver,changed(&opaque,&empty));
}
