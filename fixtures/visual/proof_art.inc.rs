// Included by the held executable only. Non-comparative technical diagnostics.
fn art(p: &Path) -> R<Value> {
    let mut real = OfflineRenderer::new(960, 540)?;
    install_art(&mut real)?;
    let mut bare = OfflineRenderer::new(960, 540)?;
    let mut rows = vec![];
    for (are, name) in [
        ("dream-lab", "original-lamp"),
        ("neighborhood", "original-stack"),
    ] {
        let mut a = area(are)?;
        // Camera uses normal movement; selected pose looks at the asset and holds during its animation.
        if are == "dream-lab" {
            goto(&mut a, -1100, 0)?;
        } else {
            goto(&mut a, -1400, 0)?;
        }
        let mut masks = vec![];
        for frame in [0, 15, 30] {
            if frame > 0 {
                wait(&mut a, 15)?
            }
            let v = scene(&a)?;
            let ori = real.render_area(&v, are, false)?;
            let no = bare.render_area(&v, are, false)?;
            let mask: Vec<_> = ori
                .pixels
                .iter()
                .zip(&no.pixels)
                .map(|(a, b)| a != b)
                .collect();
            let n = mask.iter().filter(|x| **x).count();
            req(n > 10, "authored art not visible")?;
            image(p, &format!("{name}-{frame}"), &ori)?;
            masks.push(mask);
            rows.push(
                json!({"asset":name,"normal_tick":a.view().tick,"visible_differing_pixels":n}),
            );
        }
        let d = masks[0]
            .iter()
            .zip(&masks[2])
            .filter(|(x, y)| x != y)
            .count();
        req(d > 2, "asset did not move")?;
        rows.push(json!({"asset":name,"mask_silhouette_change_pixels":d}));
    }
    let mut a = Adventure::new();
    let sequence = parse_adventure_input(include_str!("../gameplay/adventure/pool-normal.csv"))?;
    let mut wav: Vec<i16> = vec![];
    let mut phases = vec![];
    let mut below = false;
    for i in sequence {
        a.step(i)?;
        let v = a.view();
        let m = sound::water_loop(v.tick, 1, v.submerged)?;
        wav.extend(&m.pcm);
        if v.submerged != below {
            below = v.submerged;
            phases.push(json!({"tick":v.tick,"under":below,"eye_mm":v.eye_y_mm,"pcm_peak":m.peak}));
        }
        if [50, 80, 105].contains(&v.tick) {
            image(p, &format!("pool-{}", v.tick), &rr(&mut real, &a)?)?;
        }
    }
    req(phases.len() == 2, "missing normal submerge/emerge")?;
    let mut m = sound::mix(0, 1, &[])?;
    m.pcm = wav;
    wr(p, "pool-original-ambience.wav", &m.wav())?;
    let mut a = Adventure::new();
    let mut chosen = vec![];
    let mut gathered = false;
    let mut swings = 0;
    let mut tuned_gather = false;
    for i in parse_adventure_input(ROUTE)? {
        if a.view().area == "dream-lab" && !tuned_gather {
            edit(&mut a, |r| r.flip_delay_ticks = 8)?;
            tuned_gather = true;
        }
        let events = a.step(i)?;
        let v = a.view();
        let sc = scene(&a)?;
        if !gathered && sc.shapes.iter().any(|s| s.id.contains("gather.")) {
            let cap = real.render_area(&sc, &v.area, false)?;
            image(p, "gather", &cap)?;
            gathered = true;
        }
        if events
            .iter()
            .any(|e| e.kind == "swing" && e.subject == "ren")
            && swings == 0
        {
            let cap = real.render_area(&sc, &v.area, false)?;
            image(p, "ren-swing", &cap)?;
            chosen.push(json!({"tick":v.tick,"stage":"swing","ren_parts":sc.shapes.iter().filter(|s|s.id.starts_with("rig.ren.")).count()}));
            swings += 1;
        }
        if swings == 1 && events.iter().any(|e| e.kind == "damage" || e.kind == "hit") {
            let cap = real.render_area(&sc, &v.area, false)?;
            image(p, "ren-contact", &cap)?;
            chosen.push(json!({"tick":v.tick,"stage":"damage","boss_hp":v.boss_hp}));
            swings += 1;
        }
    }
    req(
        gathered,
        "authored eight-tick gather did not produce a visible rig",
    )?;
    req(
        chosen.len() == 2 && chosen[0]["ren_parts"].as_u64().unwrap_or(0) >= 4,
        "incomplete ordinary swing/contact capture",
    )?;
    Ok(
        json!({"cooked_assets":rows,"water_crossings":phases,"normal_route_rig_markers":chosen,"gather_seen":gathered,"voice":"no historical voice assets; original tonal cues only","technical_provenance":"B's cooked mesh/poses/atlas bound to C renderer through shipped A adapter; mask = exact scene with and without cooked attachment, no photos or legacy assets"}),
    )
}
