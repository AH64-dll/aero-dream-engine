// Real seated mount vs the superseded camera at the same ordinary input state, plus cooked-material contrast.
fn seat_audit(p: &Path) -> R<Value> {
    let mut a = area("neighborhood")?;
    goto(&mut a, -2700, -4400)?;
    let mut east = clonea(&a)?;
    east.step(I {
        turn: 1,
        ..Default::default()
    })?;
    a.step(press())?;
    east.step(press())?;
    req(a.view().seated && east.view().seated, "not seated")?;
    let mut r = OfflineRenderer::new(640, 360)?;
    install_art(&mut r)?;
    let fixed = scene(&a)?;
    let mut old = fixed.clone();
    let v = a.view();
    old.camera.eye = [
        v.x_mm as f32 / 1000.,
        v.eye_y_mm as f32 / 1000.,
        v.z_mm as f32 / 1000.,
    ];
    let [x, y, z] = old.camera.eye;
    old.camera.target = [x, y - 0.07, z - 1.];
    old.tag.camera = "legacy-north-evaluator".into();
    let before = r.render_area(&old, "neighborhood", false)?;
    let mut side = old.clone();
    side.camera.target = [x + 1., y - 0.07, z];
    side.tag.camera = "legacy-east-evaluator".into();
    let sidecap = r.render_area(&side, "neighborhood", false)?;
    let cap = r.render_area(&fixed, "neighborhood", false)?;
    image(p, "seat-legacy-forward", &before)?;
    image(p, "seat-legacy-east", &sidecap)?;
    image(p, "seat-mounted-tv", &cap)?;
    let mut dom = vec![];
    for (idx, s) in old.shapes.iter().enumerate() {
        let mut cv = old.clone();
        cv.shapes.remove(idx);
        let obs = r.render_area(&cv, "neighborhood", false)?;
        let n = eqp(&before, &obs);
        if n > 100 {
            dom.push((n, s.id.to_string()))
        }
    }
    dom.sort_by(|x, y| y.0.cmp(&x.0));
    dom.truncate(4);
    let tv = |g: &mut OfflineRenderer, view: &SceneView, c: &Capture| -> R<usize> {
        let mut v = view.clone();
        v.shapes.retain(|s| !s.id.contains("television"));
        Ok(eqp(c, &g.render_area(&v, "neighborhood", false)?))
    };
    let tv0 = tv(&mut r, &old, &before)?;
    let tve = tv(&mut r, &side, &sidecap)?;
    let tv1 = tv(&mut r, &fixed, &cap)?;
    req(
        tv1 > 1200 && tv1 > tv0,
        "new actual mount cannot see enough TV pixels",
    )?;
    let mut tune = clonea(&a)?;
    edit(&mut tune, |s| s.seat_camera_lift_mm += 200)?;
    let up = scene(&tune)?;
    req(
        (up.camera.eye[1] - fixed.camera.eye[1] - 0.2).abs() < 1e-5,
        "mounted camera broke author height",
    )?;
    let cq = r.render_area(&up, "neighborhood", false)?;
    image(p, "seat-mounted-plus20cm", &cq)?;
    let glass = |g: &mut OfflineRenderer, view: &SceneView, c: &Capture| -> R<usize> {
        let mut v = view.clone();
        v.shapes.retain(|s| s.id != "finish.television.glass");
        Ok(eqp(c, &g.render_area(&v, "neighborhood", false)?))
    };
    let glass_base = glass(&mut r, &fixed, &cap)?;
    let glass_lift = glass(&mut r, &up, &cq)?;
    req(
        glass_base > 2000 && glass_lift > 2000,
        "TV cabinet visible but screen is hidden or edge-on",
    )?;
    let orig = (a.view().x_mm, a.view().z_mm, a.view().facing);
    a.step(I {
        side: 1,
        turn: 1,
        ..Default::default()
    })?;
    req(
        (a.view().x_mm, a.view().z_mm, a.view().facing) == orig,
        "seated controls mutated",
    )?;
    a.step(press())?;
    req(
        !a.view().seated && scene(&a)?.camera.eye == [x, 1.55, z],
        "stand did not restore walking camera",
    )?;
    a.step(I {
        side: 1,
        ..Default::default()
    })?;
    req(a.view().x_mm != orig.0, "cannot walk after stand")?;
    let p0 = aero_content::art::original_art()?;
    let lamp_author = p0.lamp.metallic;
    let mut act = area("dream-lab")?;
    goto(&mut act, -1100, 0)?;
    let sc = scene(&act)?;
    let real = r.render_area(&sc, "dream-lab", false)?;
    let mut wrong = OfflineRenderer::new(640, 360)?;
    let l = p0.lamp;
    let s = p0.stack;
    let poses = (0..60)
        .map(|t| l.pose_positions(t as f32 / 60.))
        .collect::<Result<Vec<_>, _>>()?;
    wrong.install_art(aero_presentation::pbr::ImportedArt {
        lamp_poses: poses,
        lamp_normals: l.normals,
        lamp_indices: l.indices,
        lamp_albedo_linear: l.albedo_linear,
        lamp_roughness: l.roughness,
        lamp_metallic: 0.72,
        width: s.width,
        height: s.height,
        layers: s.layers,
        step_m: s.step_m,
        half_m: s.half_m,
    })?;
    let px = eqp(&wrong.render_area(&sc, "dream-lab", false)?, &real);
    req(px > 0 && (lamp_author - 0.12).abs() < 0.0001, "wrong lamp")?;
    Ok(
        json!({"same_tick":v.tick,"actual_mount":fixed.camera.eye,"target":fixed.camera.target,"legacy_position":old.camera.eye,"legacy_occluders":dom,"visible_tv_pixels":{"legacy_forward":tv0,"legacy_east":tve,"actual_mounted":tv1},"actual_glass_only_pixels":[glass_base,glass_lift],"edited_eye":up.camera.eye,"stand_restored_and_move":true,"source_metallic":lamp_author,"negative_metallic":0.72,"metal_only_changed":px,"scope":"object erasure differences, positive camera/geometry evidence; no human usability signoff"}),
    )
}
