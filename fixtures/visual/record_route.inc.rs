// Rendered ordinary control route recorded at 15 fps from the 60 Hz game; never a discovery verdict.
fn video(p: &Path) -> R<Value> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut w = Adventure::new();
    let mut g = OfflineRenderer::new(960, 540)?;
    install_art(&mut g)?;
    let mut live = sound::LiveMix::new();
    let mut samples = Vec::new();
    let mut frames = 0;
    let mut log = String::from("frame,tick,area,x_mm,z_mm,eye_mm,actor,objective\n");
    let tmp = p.join("route-picture.mp4");
    let mut encoder = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "image2pipe",
            "-vcodec",
            "ppm",
            "-framerate",
            "15",
            "-i",
            "pipe:0",
            "-an",
            "-vcodec",
            "libx264",
            "-threads",
            "2",
            "-preset",
            "fast",
            "-crf",
            "18",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(&tmp)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut pipe = encoder.stdin.take().ok_or("ffmpeg pipe unavailable")?;
    let route = parse_adventure_input(ROUTE)?;
    for input in route {
        let e = w.step(input)?;
        let v = w.view();
        for ev in e
            .iter()
            .filter(|ev| !matches!(ev.kind.as_str(), "blocked" | "miss"))
        {
            let tm = if ev.kind.contains("hit") {
                sound::Timbre::Impact
            } else if ev.kind.contains("open") || ev.kind.contains("memory") {
                sound::Timbre::Chime
            } else {
                sound::Timbre::Hum
            };
            live.emit(&format!("{}-{}", ev.tick, ev.ordinal), ev.tick, tm, 0.12, 6)?;
        }
        let mut block = live.block(v.tick, 1)?;
        if v.area == "deep-end" {
            block.add(&sound::water_loop(v.tick, 1, v.submerged)?)?;
        }
        if v.tv_hum_millidb.is_some() {
            block.add(&sound::tv_loop(v.tick, 1, v.tv_hum_millidb)?)?;
        }
        samples.extend(block.pcm);
        if (v.tick - 1).is_multiple_of(4) {
            let c = rr(&mut g, &w)?;
            pipe.write_all(&c.ppm()).map_err(|e| e.to_string())?;
            log += &format!(
                "{frames},{},{},{},{},{},{},{}\n",
                v.tick,
                v.area,
                v.x_mm,
                v.z_mm,
                v.eye_y_mm,
                v.actor,
                v.objective.replace(',', ";")
            );
            frames += 1;
        }
    }
    drop(pipe);
    if !encoder.wait().map_err(|e| e.to_string())?.success() {
        return Err("video encoder failed".into());
    };
    let mut mix = sound::mix(0, 1, &[])?;
    mix.pcm = samples;
    let wav = p.join("route-mix.wav");
    wr(p, "route-mix.wav", &mix.wav())?;
    let dest = p.join("Aero-Dream-normal-route.mp4");
    let done = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(&tmp)
        .arg("-i")
        .arg(&wav)
        .args([
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-c:v",
            "copy",
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-movflags",
            "+faststart",
        ])
        .arg(&dest)
        .status()
        .map_err(|e| e.to_string())?;
    req(done.success(), "video mux failed")?;
    fs::remove_file(tmp).map_err(|e| e.to_string())?;
    wr(p, "capture-ticks.csv", log.as_bytes())?;
    Ok(
        json!({"video":dest.file_name().unwrap().to_string_lossy(),"sampled_frames":frames,"tick_hz":60,"picture_hz":15,"duration_game_seconds":w.view().tick as f64/60.,"audio_samples":mix.pcm.len(),"route":"published scripted normal controls","stamp":w.view().stamps,"boss_hp":w.view().boss_hp,"backend":g.driver,"not_evidence_of":"unassisted discovery; physical playback; GPU speed","audio":"mono software mix from same game events, not microphone capture"}),
    )
}
