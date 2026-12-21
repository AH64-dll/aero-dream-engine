//! Real Rust-arm technical evidence, NOT independent repair-agent/time trials or a human review.
//! Usage: EGL_PLATFORM=surfaceless ... cargo run -p aero-app --features pbr --example held-visual -- DIRECTORY
use aero_app::adventure::{install_art, scene, scene_with, ROUTE};
use aero_content::scene_profile::Profile;
use aero_presentation::{pbr::OfflineRenderer, sound, Capture, SceneView};
use aero_simulation::adventure::{
    parse_adventure_input, Adventure, AdventureInput as I, AdventureRules,
};
use serde_json::{json, Value};
use std::{fs, path::Path};
type R<T> = Result<T, String>;
fn wr(p: &Path, n: &str, b: &[u8]) -> R<()> {
    fs::write(p.join(n), b).map_err(|e| e.to_string())
}
fn image(p: &Path, n: &str, c: &Capture) -> R<()> {
    wr(p, &format!("{n}.ppm"), &c.ppm())
}
fn eqp(a: &Capture, b: &Capture) -> usize {
    a.pixels
        .iter()
        .zip(&b.pixels)
        .filter(|(x, y)| x != y)
        .count()
}
fn req(cond: bool, msg: &str) -> R<()> {
    if cond {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn clonea(a: &Adventure) -> R<Adventure> {
    Adventure::restore(&a.checkpoint()).map_err(str::to_string)
}
fn edit(a: &mut Adventure, f: impl FnOnce(&mut AdventureRules)) -> R<()> {
    let (rev, r) = a.active_rules();
    let mut n = r.clone();
    f(&mut n);
    a.commit_rules(rev, n)?;
    Ok(())
}
fn press() -> I {
    I {
        interact: true,
        ..Default::default()
    }
}
fn wait(a: &mut Adventure, n: usize) -> R<()> {
    for _ in 0..n {
        a.step(Default::default())?;
    }
    Ok(())
}
fn goto(a: &mut Adventure, x: i32, z: i32) -> R<()> {
    for _ in 0..195 {
        let v = a.view();
        let (dx, dz) = if (x - v.x_mm).abs() >= 100 {
            ((x - v.x_mm).signum(), 0)
        } else if (z - v.z_mm).abs() >= 100 {
            (0, (z - v.z_mm).signum())
        } else {
            return Ok(());
        };
        let (fx, fz) = [(0, -1), (1, 0), (0, 1), (-1, 0)][v.facing as usize];
        a.step(I {
            side: (-fz * dx + fx * dz) as i8,
            forward: (fx * dx + fz * dz) as i8,
            ..Default::default()
        })?;
    }
    Err(format!("ordinary walk stuck {:?} -> {x} {z}", a.view()))
}
fn area(n: &str) -> R<Adventure> {
    let mut a = Adventure::new();
    for i in parse_adventure_input(ROUTE)? {
        a.step(i)?;
        if a.view().area == n {
            return Ok(a);
        }
    }
    Err(n.into())
}
fn rr(g: &mut OfflineRenderer, a: &Adventure) -> R<Capture> {
    let sc = scene(a)?;
    g.render_area(&sc, &a.view().area, false)
}
fn capture_vis() -> R<OfflineRenderer> {
    let mut g = OfflineRenderer::new(1920, 1080)?;
    install_art(&mut g)?;
    Ok(g)
}
fn dl(p: &Path) -> R<Value> {
    let mut a = Adventure::new();
    for i in parse_adventure_input(ROUTE)? {
        if a.step(i)?.iter().any(|e| e.kind == "scatter") {
            break;
        }
    }
    req(
        a.view().scatter_age_ticks == Some(0),
        "first scatter missing",
    )?;
    wait(&mut a, 5)?;
    let mut b = clonea(&a)?;
    let old = a.view().scatter_duration_ticks;
    edit(&mut b, |r| r.scatter_ticks += 12)?;
    let oldseed = a.view().scatter_seed;
    let mut g = capture_vis()?;
    let ca = rr(&mut g, &a)?;
    let cb = rr(&mut g, &b)?;
    req(eqp(&ca, &cb) == 0, "revision reset burst image")?;
    image(p, "dl1-pinned", &ca)?;
    while a.view().scatter_age_ticks.is_some() {
        req(
            (a.view().scatter_age_ticks, a.view().scatter_seed)
                == (b.view().scatter_age_ticks, b.view().scatter_seed),
            "old effect changed",
        )?;
        wait(&mut a, 1)?;
        wait(&mut b, 1)?
    }
    req(
        b.view().scatter_age_ticks.is_none(),
        "old burst lasted longer",
    )?;
    let first_ended = a.view().tick;
    // Wait just outside desk's solid footprint. Re-trigger by ordinary interaction, not an authority setter.
    wait(&mut a, 80)?;
    wait(&mut b, 80)?;
    for q in [&mut a, &mut b] {
        let ev = q.step(press())?;
        req(
            ev.iter().any(|e| e.kind == "scatter"),
            &format!("second desk use not accepted: {:?} {:?}", q.view(), ev),
        )?;
    }
    let next_seed = a.view().scatter_seed;
    req(
        next_seed != oldseed && b.view().scatter_seed == next_seed,
        "new seeds wrong",
    )?;
    let birth = a.view().tick;
    wait(&mut a, usize::from(old))?;
    wait(&mut b, usize::from(old))?;
    req(
        a.view().scatter_age_ticks.is_none() && b.view().scatter_age_ticks == Some(old),
        "new burst expiry not shifted",
    )?;
    let ca = rr(&mut g, &a)?;
    let cb = rr(&mut g, &b)?;
    image(p, "dl1-original-expired", &ca)?;
    image(p, "dl1-extended", &cb)?;
    let changed = eqp(&ca, &cb);
    req(
        changed > 0,
        "extended effect not visible from player camera",
    )?;
    wait(&mut b, 12)?;
    req(
        b.view().scatter_age_ticks.is_none(),
        "new burst did not expire",
    )?;
    Ok(
        json!({"first_expired":first_ended,"next_born":birth,"old_ticks":old,"new_ticks":old+12,"new_expired":b.view().tick,"seed_before":oldseed,"seed_next":next_seed,"old_in_flight_frame_changed_pixels":0,"new_effect_changed_pixels":changed,"backend":g.driver}),
    )
}
fn nb2(p: &Path) -> R<Value> {
    let mut a = area("neighborhood")?;
    goto(&mut a, -2700, -4400)?;
    let mut b = clonea(&a)?;
    edit(&mut b, |r| r.seat_camera_lift_mm += 200)?;
    let stand = a.view();
    for q in [&mut a, &mut b] {
        q.step(press())?;
        req(q.view().seated, &format!("could not seat {:?}", q.view()))?;
    }
    let av = a.view();
    let bv = b.view();
    req(bv.eye_y_mm - av.eye_y_mm == 200, "not a .20m lift")?;
    let mut g = capture_vis()?;
    let ca = rr(&mut g, &a)?;
    let cb = rr(&mut g, &b)?;
    let ch = eqp(&ca, &cb);
    req(ch > 0, "wrong visual camera")?;
    image(p, "nb2-seated-base", &ca)?;
    image(p, "nb2-seated-lift", &cb)?;
    let mut wrong = ca.tag.clone();
    wrong.camera = "secondary non-player".into();
    req(ca.require(&wrong).is_err(), "wrong-camera ticket passed")?;
    for q in [&mut a, &mut b] {
        q.step(I {
            side: 1,
            forward: 1,
            turn: 1,
            ..Default::default()
        })?;
        let v = q.view();
        req(
            (v.x_mm, v.z_mm, v.facing) == (stand.x_mm, stand.z_mm, stand.facing) && v.seated,
            "seat let player move",
        )?;
        q.step(press())?;
        req(
            !q.view().seated && q.view().eye_y_mm == stand.eye_y_mm,
            "stand did not restore camera",
        )?;
        q.step(I {
            side: 1,
            ..Default::default()
        })?;
        req(
            q.view().x_mm != stand.x_mm || q.view().z_mm != stand.z_mm,
            "stand controls not restored",
        )?;
    }
    let ca = rr(&mut g, &a)?;
    let cb = rr(&mut g, &b)?;
    req(eqp(&ca, &cb) == 0, "stand did not restore rendered camera")?;
    Ok(
        json!({"tick":av.tick,"baseline_eye_mm":av.eye_y_mm,"edited_eye_mm":bv.eye_y_mm,"stood_eye_mm":a.view().eye_y_mm,"seated_changed_pixels":ch,"stood_changed_pixels":0,"wrong_camera":"rejected","blocked_and_restored_input":true}),
    )
}
fn nb3(p: &Path) -> R<Value> {
    let r = parse_adventure_input(ROUTE)?;
    let mut a = Adventure::new();
    let mut t = None;
    for (k, i) in r.iter().enumerate() {
        if a.step(*i)?
            .iter()
            .any(|e| e.kind == "audio" && e.subject == "tv-hum")
        {
            t = Some(k + 1);
            break;
        }
    }
    let t = t.ok_or("normal sixth memory did not start TV")?;
    let mut b = clonea(&a)?;
    edit(&mut b, |r| r.tv_hum_millidb -= 6000)?;
    let mut m0 = sound::mix(a.view().tick, 24, &[])?;
    let mut m1 = sound::mix(a.view().tick, 24, &[])?;
    m0.add(&sound::tv_loop(a.view().tick, 24, a.view().tv_hum_millidb)?)?;
    m1.add(&sound::tv_loop(b.view().tick, 24, b.view().tv_hum_millidb)?)?;
    wr(p, "nb3-orig.wav", &m0.wav())?;
    wr(p, "nb3-edit.wav", &m1.wav())?;
    let rms =
        |x: &[i16]| (x.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / x.len() as f64).sqrt();
    let db = 20. * (rms(&m1.pcm) / rms(&m0.pcm)).log10();
    req((db + 6.).abs() <= 1., "wrong change in PCM")?;
    let null = sound::tv_loop(a.view().tick, 24, None)?;
    req(null.peak == 0, "null control not silent")?;
    let obj = a.view().objective;
    let mut equip = 0;
    let mut sofa = 0;
    for &i in &r[t..] {
        let ea = a.step(i)?;
        let eb = b.step(i)?;
        req(ea == eb, "gain changed authoritative event")?;
        if ea.iter().any(|e| e.kind == "equip" && e.subject == "tuner") {
            equip = a.view().tick
        };
        if a.view().area == "lullaby" {
            sofa = a.view().tick;
            break;
        }
    }
    req(equip > 0 && sofa > equip, "missing TV/sofa progression")?;
    Ok(
        json!({"sixth_memory_tick":t,"window_samples":m0.pcm.len(),"mono_pcm_rms_db_change":db,"objective_after_six":obj,"equip_tick":equip,"sofa_to_lullaby_tick":sofa,"null_or_physical_sink":"unassessed (no physical speaker); null PCM zero, not credited","baseline_rms":rms(&m0.pcm),"edited_rms":rms(&m1.pcm)}),
    )
}
fn depthmask(v: &[f32], w: usize, h: usize) -> Vec<u8> {
    v.iter()
        .enumerate()
        .map(|(i, d)| {
            let (x, y) = (i % w, i / w);
            // Frozen from geometry, NOT a threshold on candidate image: exclude screen edges/HUD.
            if x < w / 12 || x >= w - w / 12 || y < h / 8 || y >= h * 4 / 5 {
                0
            } else if (0.04..2.45).contains(d) {
                1
            } else if *d > 7.5 {
                2
            } else {
                0
            }
        })
        .collect()
}
fn diff(a: &Capture, b: &Capture, mask: &[u8], kind: u8) -> (usize, f64) {
    let lut: [f64; 256] = std::array::from_fn(|i| {
        let v = i as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let mut sum = 0.;
    let mut n = 0;
    for ((x, y), &m) in a.pixels.iter().zip(&b.pixels).zip(mask) {
        if m == kind {
            for c in 0..3 {
                sum += (lut[x[c] as usize] - lut[y[c] as usize]).abs();
            }
            n += 1;
        }
    }
    (n, if n > 0 { sum / (3 * n) as f64 } else { 0. })
}
fn cal(
    g: &mut OfflineRenderer,
    sc: &SceneView,
    are: &str,
    base: &Capture,
    p: &Path,
    id: &str,
) -> R<usize> {
    let mut max = 0;
    let mut rows = String::from("repeat,different_pixels\n");
    for n in 0..30 {
        let c = g.render_area(sc, are, false)?;
        let d = eqp(base, &c);
        max = max.max(d);
        rows += &format!("{n},{d}\n");
        if d > 0 {
            image(p, &format!("{id}-control-{n}"), &c)?;
        }
    }
    wr(p, &format!("{id}-cal.csv"), rows.as_bytes())?;
    req(
        max == 0,
        "nonzero calibration: compute calibrated p99 before scoring",
    )?;
    Ok(max)
}
fn bs1(p: &Path) -> R<Value> {
    let mut a = area("broken-sky")?;
    goto(&mut a, 900, -900)?;
    let mut v = scene(&a)?;
    let mut g = capture_vis()?;
    let init = g.prepare_overlay(2, 0., None)?;
    g.commit_overlay().ok_or("commit rejected")?;
    v.tag.generation = init.generation;
    v.tag.shader = init.shader_sha256;
    let raw = g.render_area(&v, "broken-sky", false)?;
    let depth = g.depth_metres(&raw.tag)?;
    let m = depthmask(&depth, 1920, 1080);
    let mut pgm = b"P5\n1920 1080\n255\n".to_vec();
    pgm.extend(m.iter().map(|i| i * 100));
    wr(p, "bs1-mask-before.pgm", &pgm)?;
    image(p, "bs1-original", &raw)?;
    cal(&mut g, &v, "broken-sky", &raw, p, "bs1")?;
    let s = g.prepare_overlay(3, 0.015, None)?;
    g.commit_overlay().ok_or("fog commit")?;
    req(
        g.depth_metres(&raw.tag).is_err() && g.render_area(&v, "broken-sky", false).is_err(),
        "stale overlay passed",
    )?;
    v.tag.generation = s.generation;
    v.tag.shader = s.shader_sha256;
    let f = g.render_area(&v, "broken-sky", false)?;
    let (n, near) = diff(&raw, &f, &m, 1);
    let (d, far) = diff(&raw, &f, &m, 2);
    image(p, "bs1-fog", &f)?;
    let bad = g.prepare_overlay(4, 0.015, Some("invalid shader code"));
    req(bad.is_err(), "broken stage accepted")?;
    let back = g.render_area(&v, "broken-sky", false)?;
    req(
        eqp(&f, &back) == 0,
        "broken shader replaced previous picture",
    )?;
    let restore = g.prepare_overlay(4, 0., None)?;
    g.commit_overlay().ok_or("rollback")?;
    v.tag.generation = restore.generation;
    v.tag.shader = restore.shader_sha256;
    let back = g.render_area(&v, "broken-sky", false)?;
    req(eqp(&raw, &back) == 0, "fog rollback not identical")?;
    let threshold = 3. / 255.;
    Ok(
        json!({"passes_numeric":n>100&&d>100&&near<=threshold&&far>threshold,"near_pixels":n,"near_mean_abs_linear":near,"far_pixels":d,"far_mean_abs_linear":far,"threshold_linear":threshold,"cal_30_unchanged":true,"wrong_generation_and_bad_shader":"rejected","rollback_unequal":0,"fog_before":0.0,"fog_after":0.015,"camera_eye":v.camera.eye,"tick":v.tag.tick,"depth_source":"matched GPU buffer","driver":g.driver}),
    )
}
fn bs2(p: &Path) -> R<Value> {
    let mut a = area("broken-sky")?;
    goto(&mut a, 1300, -1600)?;
    let base = Profile::default();
    let tuned = base
        .stage(&[("chair_roughness", "0.65")])
        .map_err(|e| format!("{e:?}"))?;
    let mut g = capture_vis()?;
    let mut rows = vec![];
    // Frozen ROI from PRECHANGE material object ID: render an ID control by removing only authored
    // chair pieces. Excludes unchanged background. Mask derives from baseline and its
    // occlusion-tested off-render, never from candidate. Retain region and paired frames.
    for k in 0..5 {
        let v = scene_with(&a, &base)?;
        let mut no = v.clone();
        no.shapes.retain(|s| {
            s.id != "reflecting-chair" && !s.id.starts_with("finish.reflecting-chair.")
        });
        let absent = g.render_area(&no, "broken-sky", false)?;
        let c = g.render_area(&v, "broken-sky", false)?;
        let mask = c
            .pixels
            .iter()
            .zip(&absent.pixels)
            .map(|(x, y)| u8::from(x != y))
            .collect::<Vec<_>>();
        let mut pgm = b"P5\n1920 1080\n255\n".to_vec();
        pgm.extend(mask.iter().map(|x| 255 * x));
        wr(p, &format!("bs2-mask-{k}.pgm"), &pgm)?;
        if k == 0 {
            cal(&mut g, &v, "broken-sky", &c, p, "bs2")?;
        }
        let vv = scene_with(&a, &tuned)?;
        req(
            v.camera.eye == vv.camera.eye
                && v.tag.content != vv.tag.content
                && v.tag.tick == vv.tag.tick,
            "invalid matched profile/camera",
        )?;
        let t = g.render_area(&vv, "broken-sky", false)?;
        let (n, delta) = diff(&c, &t, &mask, 1);
        let (_, outside) = diff(&c, &t, &mask, 0);
        image(p, &format!("bs2-{k}-025"), &c)?;
        image(p, &format!("bs2-{k}-065"), &t)?;
        rows.push(json!({"tick":v.tag.tick,"eye":v.camera.eye,"mask_pixels":n,"changed":eqp(&c,&t),"linear_delta":delta,"outside":outside,"over_threshold":delta>3./255.}));
        a.step(I {
            side: 1,
            ..Default::default()
        })?;
    }
    Ok(
        json!({"paired":rows,"threshold":3./255.,"calibration":"30 unchanged renders at first anchor, see CSV; fixed state in each pair","roughness":[0.25,0.65],"human_ghosting_and_pop":"unassessed: blind observer not available","unmeasured":"cross-engine speed/token advantage"}),
    )
}
include!("proof_art.inc.rs");
include!("record_route.inc.rs");
include!("seat_audit.inc.rs");
include!("sensory.inc.rs");
fn main() -> R<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let p = Path::new(args.first().ok_or("output directory required")?);
    fs::create_dir_all(p).map_err(|e| e.to_string())?;
    let subset = args.get(1).map(String::as_str).unwrap_or("all");
    let mut failed = 0;
    type Probe = fn(&Path) -> R<Value>;
    let jobs: [(&str, Probe); 9] = [
        ("DL1", dl),
        ("NB2", nb2),
        ("NB3", nb3),
        ("BS1", bs1),
        ("BS2", bs2),
        ("ART", art),
        ("MOVIE", video),
        ("SEAT", seat_audit),
        ("SENSORY", sensory),
    ];
    for (id, fun) in jobs {
        if (matches!(id, "MOVIE" | "SENSORY") && subset != id)
            || (subset != "all" && !subset.split(',').any(|x| x == id))
        {
            continue;
        }
        let now = std::time::Instant::now();
        let r = fun(p);
        let doc = match r {
            Ok(v) => {
                json!({"id":id,"observed":v,"binary_sha256":aero_app::binary_identity(),"wall_ms":now.elapsed().as_millis(),"kind":"Rust technical controls, not comparative agent trial"})
            }
            Err(e) => {
                failed += 1;
                json!({"id":id,"failure":e,"binary_sha256":aero_app::binary_identity()})
            }
        };
        wr(
            p,
            &format!("{id}.json"),
            serde_json::to_string_pretty(&doc).unwrap().as_bytes(),
        )?;
        println!("{doc}");
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(format!("{failed} failed controls"))
    }
}
