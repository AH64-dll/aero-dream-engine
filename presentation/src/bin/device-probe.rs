#[cfg(target_os = "linux")]
fn run() -> Result<(), String> {
    use aero_presentation::{
        pbr::OfflineRenderer,
        sound::*,
        window::{Playback, Window},
        *,
    };
    let mut w = Window::new(320, 180)?;
    let mut r = OfflineRenderer::new(320, 180)?;
    let s = SceneView {
        tag: example_tag(),
        camera: PlayerCamera {
            eye: [0., 0., 0.],
            target: [0., 0., -1.],
            fov_deg: 60.,
            up: [0., 1., 0.],
        },
        sky: [0.19, 0.36, 0.55],
        shapes: vec![Shape::cube(
            "test.icon",
            [0., 0., -2.],
            [1.; 3],
            [102, 205, 190],
            Material::Metal,
        )],
        prompt: None,
    };
    let capture = r.render(&s)?;
    w.show(&capture)?;
    let mut mixer = LiveMix::new();
    mixer.emit("t0.chime", 0, Timbre::Chime, 0.2, 20)?;
    let m = mixer.block(0, 20)?;
    let out = Playback::new()?;
    out.queue(&m)?;
    let start = out.queued_bytes();
    std::thread::sleep(std::time::Duration::from_millis(80));
    let end = out.queued_bytes();
    if start <= end {
        return Err(format!("audio queue not drained: {start} -> {end}"));
    };
    println!("window_submit=true video_driver={} rendered_by={} audio_driver={} queued_then_drained={start}->{end}; physical_monitor_and_audibility=not_assessed",w.driver,r.driver,out.driver);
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
