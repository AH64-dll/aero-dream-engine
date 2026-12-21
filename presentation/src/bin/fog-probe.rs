//! Regression experiment, not a substitute for matched G/G+/R visual acceptance.
//! Near control x=150..170,y=80..100. Far test x=8..80,y=24..128. Locked before rendering.
#[cfg(target_os = "linux")]
fn run() -> Result<(), String> {
    use aero_presentation::{pbr::*, *};
    use std::{fs, path::PathBuf};
    let path: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: fog-probe DIR")?
        .into();
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let mut gl = OfflineRenderer::new(320, 180)?;
    let mut s = SceneView {
        tag: example_tag(),
        camera: PlayerCamera {
            eye: [0., 0., 0.],
            target: [0., 0., -1.],
            fov_deg: 60.,
            up: [0., 1., 0.],
        },
        sky: [0.05, 0.14, 0.2],
        shapes: vec![
            Shape::cube(
                "bench.far",
                [0., 0., -8.],
                [18., 12., 0.2],
                [37, 105, 141],
                Material::Tile,
            ),
            Shape::cube(
                "bench.near",
                [0., 0., -1.55],
                [0.55, 0.55, 0.25],
                [248, 144, 55],
                Material::Matte,
            ),
        ],
        prompt: None,
    };
    let original = gl.render(&s)?;
    let remember = |s: &mut SceneView, t: OverlayStamp| {
        s.tag.generation = t.generation;
        s.tag.shader = t.shader_sha256;
        s.tag.frame += 1;
    };
    gl.prepare_overlay(1, 0., None)?;
    remember(
        &mut s,
        gl.commit_overlay().ok_or("missing prepared original")?,
    );
    let before = gl.render(&s)?;
    if before.pixels != original.pixels {
        return Err("identity pass modifies pixels".into());
    }
    let bad = gl
        .prepare_overlay(
            2,
            0.2,
            Some(include_str!("../../../shaders/refuse-fixture.frag")),
        )
        .expect_err("broken shader accepted");
    if gl.commit_overlay().is_some() || gl.render(&s)?.pixels != before.pixels {
        return Err("failed stage changes active frame or commit slot".into());
    }
    let interface = gl
        .prepare_overlay(
            2,
            0.2,
            Some(include_str!("../../../shaders/valid-fixture.frag")),
        )
        .expect_err("wrong uniform interface accepted");
    let stage = gl.prepare_overlay(2, 0.22, None)?;
    let mut early = s.clone();
    remember(&mut early, stage.clone());
    if gl.render(&early).is_ok() || gl.render(&s)?.pixels != before.pixels {
        return Err("uncommitted frame credited".into());
    }
    let staged = gl.preview_overlay(&early)?;
    staged.require(&early.tag)?;
    if staged.pixels == before.pixels
        || gl.active_overlay().is_none_or(|x| x.generation != 1)
        || gl.depth_metres(&early.tag).is_ok()
        || gl.depth_metres(&s.tag).is_ok()
        || gl.preview_overlay(&s).is_ok()
        || gl.render(&s)?.pixels != before.pixels
    {
        return Err("pending proof exposed active authority or stale depth".into());
    }
    let mut wrong = early.clone();
    wrong.tag.shader = "wrong-shader".to_owned();
    if gl.preview_overlay(&wrong).is_ok() {
        return Err("wrong shader accepted".into());
    }
    let mut no_camera = early.clone();
    no_camera.camera.eye[0] = f32::NAN;
    if gl.preview_overlay(&no_camera).is_ok() {
        return Err("invalid camera accepted".into());
    }
    gl.abort_overlay();
    if gl.commit_overlay().is_some()
        || gl.preview_overlay(&early).is_ok()
        || gl.render(&s)?.pixels != before.pixels
    {
        return Err("abort published or degraded active frame".into());
    }
    gl.prepare_overlay(2, 0.22, None)?;
    if gl.preview_overlay(&early)?.pixels != staged.pixels {
        return Err("a repeated stage changed verified image".into());
    }
    remember(&mut s, gl.commit_overlay().ok_or("missing staged fog")?);
    let after = gl.render(&s)?;
    let mut reference = OfflineRenderer::new(320, 180)?;
    reference.prepare_overlay(2, 0.22, None)?;
    reference
        .commit_overlay()
        .ok_or("missing independent fog commit")?;
    let cold = reference.render(&s)?;
    drop(reference);
    if after.pixels != staged.pixels
        || after.pixels != cold.pixels
        || after.depth_center != cold.depth_center
    {
        return Err("reused-program output differs from preview/new-context output".into());
    }
    if before.require(&s.tag).is_ok() {
        return Err("stale generation credited".into());
    }
    let a = before.crop(&before.tag, 150, 80, 20, 20)?;
    let b = after.crop(&after.tag, 150, 80, 20, 20)?;
    if a != b {
        return Err("near control changed".into());
    }
    let a = before.crop(&before.tag, 8, 24, 72, 104)?;
    let b = after.crop(&after.tag, 8, 24, 72, 104)?;
    let changed = a.iter().zip(&b).filter(|(p, q)| p != q).count();
    if changed < 7000 {
        return Err(format!("fog far ROI only {changed}"));
    }
    let custom = DEFAULT_FOG_FRAGMENT.replace("0.50,0.73,0.74", "0.85,0.30,0.20");
    let other = gl.prepare_overlay(3, 0.22, Some(&custom))?;
    let mut variant = s.clone();
    remember(&mut variant, other.clone());
    if other.shader_sha256 == stage.shader_sha256
        || gl.preview_overlay(&variant)?.pixels == after.pixels
    {
        return Err("changed shader bytes incorrectly took density-only reuse path".into());
    }
    gl.abort_overlay();
    if gl.render(&s)?.pixels != after.pixels {
        return Err("custom shader preview degraded active output after abort".into());
    }
    let old = gl
        .prepare_overlay(2, 0., None)
        .expect_err("stale generation accepted");
    gl.prepare_overlay(3, 0.0, None)?;
    remember(&mut s, gl.commit_overlay().ok_or("missing rollback")?);
    let reset = gl.render(&s)?;
    if reset.pixels != before.pixels {
        return Err("rollback failed".into());
    }
    for (name, cap) in [("baseline", &before), ("fog", &after), ("rollback", &reset)] {
        fs::write(path.join(format!("{name}.ppm")), cap.ppm()).map_err(|e| e.to_string())?;
    }
    let report=format!("renderer={}\nsynthetic_test=controlled_320x180\nphysical_display=not_assessed\nnear_control_changed=0/400\nfar_roi_changed={changed}/7488\nshader_sha256={}\nbad_compile={}\nbad_interface={interface}\nstale={old}\nrender_fail_early_generation=true\nactive_old_during_delay=true\nprivate_preview_equals_new_context=true\npreview_uses_distinct_shader_when_requested=true\nwrong_tag_and_invalid_camera_refused=true\npreview_depth_unpublished=true\nabort_retains_active_bytes=true\nrollback_pixel_identical=true\nretirement=after_synchronous_readback\n",gl.driver,stage.shader_sha256,bad.replace('\n'," "));
    fs::write(path.join("report.txt"), &report).map_err(|e| e.to_string())?;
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
