#[cfg(target_os = "linux")]
fn run() -> Result<(), String> {
    use aero_presentation::{pbr::OfflineRenderer, sound::*, *};
    use std::{env, fs, path::PathBuf};
    let out = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("usage: optics-probe OUTPUT-DIRECTORY [BUILD-ID]")?,
    );
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let write = |name: &str, b: &[u8]| fs::write(out.join(name), b).map_err(|e| e.to_string());
    let mut gl = OfflineRenderer::new(320, 180)?;
    let ground = Shape::cube(
        "lab.backplate",
        [0., 0., -5.],
        [8., 6., 0.12],
        [49, 132, 170],
        Material::Tile,
    );
    let front = Shape::cube(
        "lab.beacon",
        [0., 0., -3.],
        [0.85, 0.85, 0.85],
        [243, 112, 62],
        Material::Metal,
    );
    let mut tag = example_tag();
    tag.build = env::args().nth(2).unwrap_or("standalone-fixture".into());
    let mut s = SceneView {
        tag: tag.clone(),
        camera: PlayerCamera {
            eye: [0., 0., 0.],
            target: [0., 0., -1.],
            fov_deg: 58.,
            up: [0., 1., 0.],
        },
        sky: [0.07, 0.15, 0.22],
        shapes: vec![ground, front],
        prompt: None,
    };
    let begin = gl.render(&s)?;
    write("frame-000.ppm", &begin.ppm())?;
    s.shapes.reverse();
    let inverse = gl.render(&s)?;
    if begin.pixels != inverse.pixels {
        return Err("depth order changed color".into());
    }
    let good = include_str!("../../../shaders/valid-fixture.frag");
    let bad = include_str!("../../../shaders/refuse-fixture.frag");
    gl.validate_fragment(good)?;
    let log = gl
        .validate_fragment(bad)
        .expect_err("broken fragment accepted");
    write("shader-rejection.txt", log.as_bytes())?;
    let retained = gl.render(&s)?;
    if retained.pixels != begin.pixels {
        return Err("shader rejection destroyed old image".into());
    }
    s.tag.tick = 30;
    s.tag.frame += 1;
    s.shapes[0].center[0] = 1.2;
    let end = gl.render(&s)?;
    write("frame-030.ppm", &end.ppm())?;
    let changed = begin
        .pixels
        .iter()
        .zip(&end.pixels)
        .filter(|(a, b)| a != b)
        .count();
    if changed < 400 || !(begin.depth_center < end.depth_center && end.depth_center < 1.) {
        return Err(format!(
            "motion/depth failed: {changed} {:?} {:?}",
            begin.depth_center, end.depth_center
        ));
    }
    let mut future = s.tag.clone();
    future.generation += 1;
    if end.require(&future).is_ok() {
        return Err("K4 stale accepted".into());
    }
    let span = end.crop(&s.tag, 15, 15, 256, 120)?;
    let colors: std::collections::BTreeSet<_> = span.into_iter().collect();
    if colors.len() < 5 {
        return Err("no texture variation".into());
    }
    let m = mix(
        0,
        60,
        &[Cue {
            id: "lab.beacon.chime",
            tick: 18,
            timbre: Timbre::Chime,
            gain: 0.4,
            duration_ticks: 12,
        }],
    )?;
    write("cue.wav", &m.wav())?;
    let r=format!("build={}\nsource=authored optics fixture (not imported game)\nrenderer={}\nsink=offscreen-pbuffer\nsubmission=true\ncompletion=glReadPixels\nphysical_display=not_assessed\nphysical_audibility=not_assessed\ncamera=player RH Y-up -Z 58deg exposure-fixed\nsize=320x180\nsession={}\ncontent={}\nrules={}\nshader={}\ngeneration={}\nframes=1,2\nticks=0,30\nIDs=lab.backplate,lab.beacon\ndraw_order_pixel_identical=true\ncenter_depth_near={}\ncenter_depth_far={}\nchanged_pixels={}\nroi_colors={}\nstale_equal_image_rejected=true\nold_picture_retained=true\nshader_diagnostic={}\naudio=48000Hz mono PCM16 offline\ncue_origin_tick=18\ncue_sample={}\npeak={}\n",tag.build,gl.driver,tag.session,tag.content,tag.rule,tag.shader,tag.generation,begin.depth_center,end.depth_center,changed,colors.len(),log.replace('\n'," "),m.markers[0].1,m.peak);
    write("observations.txt", r.as_bytes())?;
    print!("{r}");
    Ok(())
}
fn main() {
    #[cfg(target_os = "linux")]
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("EGL Linux probe unavailable");
        std::process::exit(2)
    }
}
