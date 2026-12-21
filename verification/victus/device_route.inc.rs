fn device_profile(p: &Path) -> R<Value> {
    use std::io::Write;
    let target = std::env::var("AERO_TARGET_GPU").unwrap_or_else(|_| "RTX 4050".into());
    let seconds = std::env::var("AERO_PROFILE_SECONDS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(610);
    if !(1..=3600).contains(&seconds) {
        return Err("invalid profile duration".into());
    }
    let software_demo = std::env::var("AERO_SOFTWARE_SANITY").ok().as_deref() == Some("1");
    let inputs = parse_adventure_input(ROUTE)?;
    let mut notes = vec![];
    for cap in [false, true] {
        let mut g = OfflineRenderer::new(1920, 1080)?;
        let low = g.driver.to_lowercase();
        if !software_demo
            && (low.contains("llvmpipe")
                || low.contains("softpipe")
                || low.contains("swiftshader")
                || !low.contains(&target.to_lowercase()))
        {
            return Err(format!(
                "target {target} not active; renderer {}, no target result recorded",
                g.driver
            ));
        }
        install_art(&mut g)?;
        let name = if cap { "readback-on" } else { "readback-off" };
        let mut w = Adventure::new();
        let mut k = 0;
        let mut n = 0;
        let file =
            fs::File::create_new(p.join(format!("{name}.csv"))).map_err(|e| e.to_string())?;
        let mut f = std::io::BufWriter::with_capacity(256 * 1024, file);
        writeln!(f,"frame,wall_seconds,route_tick,area,cold_or_transition,cpu_tick_us,scene_build_us,cpu_gl_submit_us,fence_wait_us,readback_us,pack_us,query_inclusive_present_us,entire_frame_us,gpu_sky_ns,gpu_geometry_ns,gpu_overlay_ns").map_err(|e|e.to_string())?;
        let start = std::time::Instant::now();
        let mut prev = String::new();
        let mut warm_transitions = 0;
        let mut sim_count = 0u64;
        let mut worst = (0u128, 0, 0);
        while start.elapsed().as_secs() < seconds {
            let step = std::time::Instant::now();
            let expected = (start.elapsed().as_secs_f64() * 60.).floor() as u64;
            // Deliberately do NOT discard simulation ticks on slow frame. Rehearsed route loops through all six rooms.
            while sim_count <= expected {
                if k == inputs.len() {
                    w = Adventure::new();
                    k = 0;
                }
                w.step(inputs[k])?;
                sim_count += 1;
                k += 1;
            }
            let tick_us = step.elapsed().as_micros();
            let view = w.view();
            let build = std::time::Instant::now();
            let mut v = scene(&w)?;
            v.prompt = None;
            let build_us = build.elapsed().as_micros();
            let draw = std::time::Instant::now();
            let (m, q) = g.timed_area(&v, &view.area, false, cap)?;
            let draw_us = draw.elapsed().as_micros();
            let us = step.elapsed().as_micros();
            let changed = prev != view.area;
            if changed {
                warm_transitions += 1;
                prev.clone_from(&view.area)
            };
            if us > worst.0 {
                worst = (us, n, view.tick);
            }
            let q = q
                .map(|a| format!("{},{},{}", a[0], a[1], a[2]))
                .unwrap_or_else(|| ",,".into());
            writeln!(
                f,
                "{n},{:.6},{},{},{},{tick_us},{build_us},{},{},{},{},{draw_us},{us},{q}",
                start.elapsed().as_secs_f64(),
                view.tick,
                view.area,
                if n == 0 {
                    "cold"
                } else if changed {
                    "transition"
                } else {
                    "traversal"
                },
                m.submit_micros,
                m.fence_micros,
                m.readback_micros,
                m.hud_pack_micros
            )
            .map_err(|e| e.to_string())?;
            n += 1;
        }
        f.flush().map_err(|e| e.to_string())?;
        notes.push(json!({"mode":name,"frames":n,"seconds_measured":start.elapsed().as_secs_f64(),"route_transitions":warm_transitions,"worst_frame":[worst.0 as u64,worst.1,worst.2],"renderer":g.driver}));
    }
    Ok(
        json!({"measurement":if software_demo{"software smoke; cannot score target"}else{"native offscreen world route; not desktop presentation"},"duration_requested_each":seconds,"arms":notes,"gpu_clock_scope":"OpenGL timestamp differences over sky, geometry, optional overlay; not CPU times","no_claim":"GPU budget not nominal VRAM; energy, power mode and display latency need separate evidence; UI absent equally from both arms"}),
    )
}
