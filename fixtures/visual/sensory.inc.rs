// Exact paired ordinary-input recordings for an independent sensory review. No verdicts simulated.
fn sensory(p: &Path) -> R<Value> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut g = OfflineRenderer::new(960, 540)?;
    install_art(&mut g)?;
    let encoder = |name: &str| {
        Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-nostdin",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgb24",
                "-video_size",
                "960x540",
                "-framerate",
                "30",
                "-i",
                "pipe:0",
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "fast",
                "-threads",
                "2",
                "-crf",
                "15",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(p.join(name))
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())
    };
    let mut enc0 = encoder("visual-baseline.mp4")?;
    let mut enc1 = encoder("visual-edited.mp4")?;
    let mut input0 = enc0.stdin.take().ok_or("encoder input unavailable")?;
    let mut input1 = enc1.stdin.take().ok_or("encoder input unavailable")?;
    let rgb = |c: &Capture| {
        c.pixels
            .iter()
            .flat_map(|v| v[..3].iter().copied())
            .collect::<Vec<_>>()
    };
    let orig = Profile::default();
    let tune = orig
        .stage(&[("chair_roughness", "0.65")])
        .map_err(|e| format!("{e:?}"))?;
    let mut a = area("broken-sky")?;
    goto(&mut a, 1300, -1600)?;
    let mut sequence = vec![];
    for i in 0..96 {
        let side = match i {
            15..=20 | 70..=75 => 1,
            40..=51 => -1,
            _ => 0,
        };
        a.step(I {
            side,
            ..Default::default()
        })?;
        if i % 2 == 0 {
            let ca = scene_with(&a, &orig)?;
            let cb = scene_with(&a, &tune)?;
            req(
                ca.tag.tick == cb.tag.tick
                    && ca.camera.eye == cb.camera.eye
                    && ca.camera.target == cb.camera.target
                    && ca.tag.content != cb.tag.content,
                "unmatched perceptual camera",
            )?;
            let x = g.render_area(&ca, "broken-sky", false)?;
            let y = g.render_area(&cb, "broken-sky", false)?;
            x.require(&ca.tag)?;
            y.require(&cb.tag)?;
            input0.write_all(&rgb(&x)).map_err(|e| e.to_string())?;
            input1.write_all(&rgb(&y)).map_err(|e| e.to_string())?;
            sequence.push((a.view().tick, a.view().x_mm, eqp(&x, &y)));
        }
    }
    drop(input0);
    drop(input1);
    req(
        enc0.wait().map_err(|e| e.to_string())?.success()
            && enc1.wait().map_err(|e| e.to_string())?.success(),
        "video encoder failed",
    )?;
    let min_x = sequence.iter().map(|v| v.1).min().unwrap_or_default();
    let max_x = sequence.iter().map(|v| v.1).max().unwrap_or_default();
    req(
        max_x - min_x > 400 && sequence.iter().filter(|v| v.2 > 100).count() >= 16,
        "visible chair comparison insufficient during matched camera move",
    )?;

    let mut orig_game = Adventure::new();
    let mut tune_game = Adventure::new();
    edit(&mut tune_game, |r| r.tv_hum_millidb -= 6000)?;
    let mut live = sound::LiveMix::new();
    let mut main_pcm = vec![];
    let mut edited_pcm = vec![];
    let mut onset = None;
    let mut null_control = 0;
    let mut hum_a = Vec::new();
    let mut hum_b = Vec::new();
    for input in parse_adventure_input(ROUTE)? {
        let events = orig_game.step(input)?;
        let check = tune_game.step(input)?;
        req(events == check, "gain affected authoritative events")?;
        let v = orig_game.view();
        let t = tune_game.view();
        req(
            (v.area.as_str(), v.x_mm, v.z_mm, v.facing)
                == (t.area.as_str(), t.x_mm, t.z_mm, t.facing),
            "gain affected ordinary inputs",
        )?;
        for ev in events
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
            if ev.kind == "audio" && ev.subject == "tv-hum" {
                onset = Some(ev.tick);
            }
        }
        let mut block = live.block(v.tick, 1)?;
        if v.tick < 430 {
            continue;
        }
        let mut b = sound::Mix {
            pcm: block.pcm.clone(),
            markers: vec![],
            peak: block.peak,
        };
        let h0 = sound::tv_loop(v.tick, 1, v.tv_hum_millidb)?;
        let h1 = sound::tv_loop(t.tick, 1, t.tv_hum_millidb)?;
        if v.tv_hum_millidb.is_some() {
            hum_a.extend(&h0.pcm);
            hum_b.extend(&h1.pcm);
        } else {
            req(
                h0.pcm == h1.pcm && h0.peak == 0,
                "unexpected change outside TV active interval",
            )?;
            null_control += 1;
        }
        block.add(&h0)?;
        b.add(&h1)?;
        main_pcm.extend(block.pcm);
        edited_pcm.extend(b.pcm);
        if v.tick == 549 {
            break;
        }
    }
    let rms =
        |x: &[i16]| (x.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    let delta = 20. * (rms(&hum_b) / rms(&hum_a)).log10();
    req(
        onset == Some(468)
            && null_control > 0
            && main_pcm.len() == 96000
            && (delta + 6.).abs() <= 0.1
            && main_pcm != edited_pcm,
        "not the matched 2s gain pair",
    )?;
    for (name, pcm) in [
        ("audio-baseline.wav", main_pcm),
        ("audio-edited.wav", edited_pcm),
    ] {
        let m = sound::Mix {
            pcm,
            markers: vec![],
            peak: 0,
        };
        wr(p, name, &m.wav())?;
    }
    Ok(
        json!({"visual":{"size":[960,540],"fps":30,"frames":sequence.len(),
        "tick_x_mm_changed_pixels":sequence,"camera_delta_mm":max_x-min_x,"intervention":"roughness only 0.25→0.65"},
        "audio":{"source_tick":[430,549],"onset":onset,"samples":96000,"rate":48000,
        "chans":1,"null_ticks":null_control,"component_delta_dB":delta,"same_events_and_player":true},
        "driver":g.driver,"human_result":null,"physical_playback":"unassessed"}),
    )
}
