//! Original six-room game. Interactive play and the fixed rehearsal use the same input/authority.
use crate::persistence::{preflight_output, read_capped, write_save_new};
#[cfg(feature = "desktop")]
use aero_simulation::adventure::AdventureInput;
use aero_simulation::adventure::{parse_adventure_input, Adventure};
use serde_json::json;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
pub const ROUTE: &str = include_str!("../../fixtures/gameplay/adventure/scripted-normal.csv");
fn write_new(p: &Path, b: &[u8]) -> Result<(), String> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(p)
        .map_err(|e| e.to_string())?;
    f.write_all(b).map_err(|e| e.to_string())
}
fn save(a: &Adventure) -> Vec<u8> {
    let d = a.checkpoint();
    serde_json::to_vec(&json!({"schema":1,"authority":crate::AUTHORITY,"world_sha256":aero_content::k2::sha256(&d),"world":d})).unwrap()
}
fn restore(raw: &[u8]) -> Result<Adventure, String> {
    let j: serde_json::Value = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
    if j["schema"] != 1 || j["authority"] != crate::AUTHORITY {
        return Err("incompatible adventure save".into());
    }
    let b: Vec<u8> = serde_json::from_value(j["world"].clone()).map_err(|e| e.to_string())?;
    if j["world_sha256"] != aero_content::k2::sha256(&b) {
        return Err("corrupt adventure save".into());
    }
    Adventure::restore(&b).map_err(str::to_string)
}
/// Explicit import for an original standalone schema-2 raw save, never silently used by strict restore.
/// Not a third-party Godot project or an arbitrary legacy save converter.
pub fn import_v2(args: &[String]) -> Result<(), String> {
    let [source, destination] = args else {
        return Err("usage: import-standalone-v2 OLD_RAW.json NEW_SAVE.json".into());
    };
    preflight_output(Path::new(destination))?;
    let bytes = read_capped(Path::new(source), 2_000_000)?;
    let raw = if let Ok(j) = serde_json::from_slice::<serde_json::Value>(&bytes) {
        if j["world"].is_array() && j["schema"] == 1 {
            let d: Vec<u8> =
                serde_json::from_value(j["world"].clone()).map_err(|e| e.to_string())?;
            if j["world_sha256"] != aero_content::k2::sha256(&d) {
                return Err("corrupt prior game envelope".into());
            }
            d
        } else {
            bytes
        }
    } else {
        return Err("invalid previous save".into());
    };
    let a = aero_simulation::migration::import_standalone_v2(&raw).map_err(str::to_string)?;
    write_save_new(Path::new(destination), &save(&a))?;
    println!("Imported original standalone V2 save at tick {}; original retained. This is an explicit migration, not same-build replay evidence.",a.tick());
    Ok(())
}
#[cfg(feature = "pbr")]
pub fn scene(a: &Adventure) -> Result<aero_presentation::SceneView, String> {
    scene_with(a, &Default::default())
}
#[cfg(feature = "pbr")]
pub fn scene_with(
    a: &Adventure,
    profile: &aero_content::scene_profile::Profile,
) -> Result<aero_presentation::SceneView, String> {
    scene_options(a, profile, false)
}
#[cfg(feature = "pbr")]
pub fn scene_options(
    a: &Adventure,
    profile: &aero_content::scene_profile::Profile,
    reduced_motion: bool,
) -> Result<aero_presentation::SceneView, String> {
    use aero_presentation::*;
    let s = a.view();
    let mut shapes = Vec::with_capacity(32);
    for o in a.objects().into_iter().filter(|o| o.active) {
        let mut sh = Shape::cube(
            &o.id,
            o.center.map(|n| n as f32 / 1000.),
            o.half.map(|n| n as f32 / 500.),
            o.tint_rgb,
            match o.kind.as_str() {
                "memory" | "beacon" | "tuner" => Material::Glow,
                "scenery" | "desk" => Material::Matte,
                _ => Material::Metal,
            },
        );
        if matches!(
            o.kind.as_str(),
            "toy" | "memory" | "beacon" | "valve" | "enemy"
        ) {
            sh.mesh = MeshKind::Sphere
        }
        shapes.push(sh)
    }
    let x = s.x_mm as f32 / 1000.;
    let y = s.eye_y_mm as f32 / 1000.;
    let z = s.z_mm as f32 / 1000.;
    let [dx, dz] = [[0., -1.], [1., 0.], [0., 1.], [-1., 0.]][s.facing as usize];
    let mut tag = example_tag();
    tag.build = crate::binary_identity().into();
    tag.session = crate::session_identity().into();
    static ROOMS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    static ART: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let rooms = ROOMS.get_or_init(|| {
        aero_content::k2::sha256(include_bytes!(
            "../../fixtures/gameplay/adventure/rooms.csv"
        ))
    });
    let art = ART.get_or_init(|| {
        aero_content::k2::sha256(include_bytes!(
            "../../fixtures/content/cooked/sceneart.json"
        ))
    });
    let (rev, rules) = a.active_rules();
    tag.generation = u64::from(rev);
    tag.rule = {
        type RuleCache =
            std::cell::RefCell<Option<(u32, aero_simulation::adventure::AdventureRules, String)>>;
        thread_local! {
            static RULE_HASH: RuleCache = const { std::cell::RefCell::new(None) };
        }
        RULE_HASH.with(|cell| {
            let mut slot = cell.borrow_mut();
            if let Some((cached_rev, cached_rules, cached_hash)) = slot.as_ref() {
                if *cached_rev == rev && cached_rules == rules {
                    return Ok::<String, String>(cached_hash.clone());
                }
            }
            let digest =
                aero_content::k2::sha256(&serde_json::to_vec(rules).map_err(|e| e.to_string())?);
            *slot = Some((rev, rules.clone(), digest.clone()));
            Ok(digest)
        })?
    };
    tag.shader = env!("AERO_PRESENTATION").into();
    tag.tick = s.tick;
    tag.frame = s.tick;
    let mut v = SceneView {
        tag,
        camera: PlayerCamera {
            eye: [x, y, z],
            target: [x + dx, y - 0.07, z + dz],
            fov_deg: 68.,
            up: [0., 1., 0.],
        },
        sky: [0.15, 0.31, 0.43],
        shapes,
        prompt: Some(format!("{} | {}", s.area.to_uppercase(), s.objective)),
    };
    // The toys are low. Pitch down far enough to see a target at the
    // scripted 0.8 m interaction distance without changing axis or aim tests.
    if s.area == "lullaby" {
        v.camera.target[1] = y - 0.47;
        v.tag.camera = "player-lullaby-pitch-v1".into();
    }
    if s.seated {
        // The visible seat proxy has depth. Mount just clear of its right face and look
        // toward the actual authored television. Never rewrite the saved player pose.
        let objects = a.objects();
        let chair = objects
            .iter()
            .find(|o| o.id == "reading-seat")
            .ok_or("missing seated mount")?;
        let tv = objects
            .iter()
            .find(|o| o.id == "television")
            .ok_or("missing seated focal object")?;
        v.camera.eye = [
            (chair.center[0] + chair.half[0] + 125) as f32 / 1000.,
            y,
            chair.center[2] as f32 / 1000.,
        ];
        v.camera.target = [
            tv.center[0] as f32 / 1000.,
            (tv.center[1] + 30) as f32 / 1000.,
            tv.center[2] as f32 / 1000.,
        ];
    }
    decorate_adventure(&mut v, &s.area, reduced_motion);
    if s.area == "broken-sky" {
        apply_chair_roughness(&mut v, profile.chair_roughness())?;
    }
    add_scatter_with_motion(
        &mut v,
        s.scatter_age_ticks,
        s.scatter_duration_ticks,
        s.scatter_seed,
        reduced_motion,
    );
    if let Some(prompt) = s.prompt {
        let key = if prompt == "retry" { "ENTER" } else { "F" };
        v.prompt = Some(format!(
            "{} | {} | {key}: {}",
            s.area.to_uppercase(),
            s.objective,
            prompt
        ));
    }
    if let Some(cue) = a.lullaby_cue() {
        let mut hints = Vec::new();
        if cue.slam_warning {
            if let Some(heart) = v.shapes.iter().find(|o| o.id == "lullaby-heart") {
                let [x, _, z] = heart.center;
                let mut ring = Shape::cube(
                    "slam.warning",
                    [x, 0.06, z],
                    [2.70, 2.70, 0.11],
                    [255, 136, 84],
                    Material::Glow,
                );
                ring.mesh = MeshKind::Ring;
                let c = std::f32::consts::FRAC_1_SQRT_2;
                ring.rotation = [c, 0., 0., c];
                v.shapes.push(ring);
            }
            hints.push(
                if cue.in_slam_zone {
                    "SLAM - JUMP OR STEP BACK"
                } else {
                    "SLAM - STAY CLEAR"
                }
                .to_string(),
            );
        }
        if let Some(ref id) = cue.tune_target {
            if let Some(toy) = v.shapes.iter().find(|o| o.id == *id) {
                let [x, y, z] = toy.center;
                let mut focus = Shape::cube(
                    "toy.focus",
                    [x, y + 0.41, z],
                    [0.105, 0.105, 0.075],
                    [152, 255, 229],
                    Material::Glow,
                );
                let (sn, cs) = std::f32::consts::FRAC_PI_8.sin_cos();
                focus.rotation = [0., 0., sn, cs];
                v.shapes.push(focus);
            }
        }
        if let Some(t) = cue.open_ticks {
            hints.push(format!("OPEN {}S", t.div_ceil(60)));
            hints.push(
                if s.actor != "Ren" {
                    "TAB / BACK: SWAP TO REN"
                } else if cue.strike_aligned {
                    "J / X: STRIKE"
                } else {
                    "FACE THE HEART AND MOVE CLOSER"
                }
                .into(),
            );
        } else {
            hints.push(format!(
                "VERSE {} / {} OF 5",
                s.verse,
                s.toy_mask.count_ones()
            ));
            if let Some(t) = cue.regather_ticks {
                hints.push(format!("REGROUP {}S", t.div_ceil(60)));
            }
            hints.push(if s.actor == "Ren" {
                "TAB / BACK: SWAP TO SCIENTIST".into()
            } else if let Some(target) = cue.tune_target {
                format!("R / RS: TUNE {target}")
            } else {
                "FACE A TOY AND MOVE CLOSER".into()
            });
        }
        v.prompt = Some(hints.join(" | "));
    }
    let (swing, gather, reward) = a.presentation_phase();
    let visual_state = RoomVisualState {
        valves_turned: a.turned_valve_count() as u8,
        memories_collected: a.collected_memories().len() as u8,
        toy_mask: s.toy_mask,
        arcade_progress: a.arcade_progress(),
        flip_pending: a.flip_pending(),
        desk_scattered: a.desk_scattered(),
        stamp_earned: s.stamps > 0,
        stride_phase: (s.x_mm as f32 + s.z_mm as f32) * 0.008,
        tune_age: None,
        hitstop_active: false,
        flash_intensity: 100,
    };
    decorate_room_state(&mut v, &s.area, &visual_state, reduced_motion);
    adventure_feedback_ex(
        &mut v,
        &s.area,
        s.actor == "Ren",
        (swing, gather, reward),
        reduced_motion,
        &visual_state,
    );
    for d in profile.decor(&s.area) {
        v.shapes
            .push(Shape::cube(d.id, d.center, d.size, d.srgb, Material::Matte));
    }
    let eye = v.camera.eye;
    v.shapes
        .retain(|o| profile.draws(&s.area, &o.id, o.center, eye));
    v.tag.content = {
        let profile_digest = profile.digest();
        thread_local! {
            static CONTENT_HASH: std::cell::RefCell<Option<(String, String)>> =
                const { std::cell::RefCell::new(None) };
        }
        CONTENT_HASH.with(|cell| {
            let mut slot = cell.borrow_mut();
            if let Some((cached_prof, cached_hash)) = slot.as_ref() {
                if *cached_prof == profile_digest {
                    return cached_hash.clone();
                }
            }
            let digest = aero_content::k2::sha256(
                format!("{}|{}|{}", rooms, profile_digest, art).as_bytes(),
            );
            *slot = Some((profile_digest, digest.clone()));
            digest
        })
    };
    Ok(v)
}
#[cfg(feature = "pbr")]
pub fn install_art(renderer: &mut aero_presentation::pbr::OfflineRenderer) -> Result<(), String> {
    install_measured(renderer).map(|_| ())
}
#[cfg(feature = "pbr")]
fn install_measured(
    renderer: &mut aero_presentation::pbr::OfflineRenderer,
) -> Result<serde_json::Value, String> {
    use std::time::Instant;
    let begin = Instant::now();
    let source = std::env::var_os("AERO_ART_PACK");
    let raw;
    let bytes = if let Some(path) = &source {
        raw = read_capped(Path::new(path), 2 * 1024 * 1024)?;
        &raw[..]
    } else {
        aero_content::art::bundled_art_bytes()
    };
    let read = begin.elapsed().as_nanos() as u64;
    let phase = Instant::now();
    let digest = aero_content::k2::sha256(bytes);
    if digest != aero_content::k2::sha256(aero_content::art::bundled_art_bytes()) {
        return Err("unmatched game art digest".into());
    }
    let check = phase.elapsed().as_nanos() as u64;
    let tick = Instant::now();
    let p = aero_content::art::decode_art(bytes)?;
    let decode = tick.elapsed().as_nanos() as u64;
    let tick = Instant::now();
    let l = p.lamp;
    let s = p.stack;
    let poses = (0..60)
        .map(|t| l.pose_positions(t as f32 / 60.))
        .collect::<Result<Vec<_>, _>>()?;
    let instance = tick.elapsed().as_nanos() as u64;
    let tick = Instant::now();
    renderer.install_art(aero_presentation::pbr::ImportedArt {
        lamp_poses: poses,
        lamp_normals: l.normals,
        lamp_indices: l.indices,
        lamp_albedo_linear: l.albedo_linear,
        lamp_roughness: l.roughness,
        lamp_metallic: l.metallic,
        width: s.width,
        height: s.height,
        layers: s.layers,
        step_m: s.step_m,
        half_m: s.half_m,
    })?;
    Ok(
        json!({"art_sha256":digest,"bytes":bytes.len(),"source":if source.is_some(){"external pinned cooked file"}else{"pack embedded, no file IO"},"storage_read_ns":source.as_ref().map(|_|read),"verify_ns":check,"decode_ns":decode,"pose_instance_ns":instance,"register_cpu_ns":tick.elapsed().as_nanos() as u64,"gpu_upload_only_ns":null,"note":"GPU upload occurs inside first submission; standalone GPU timer unavailable."}),
    )
}
/// Transient, player-facing combat feedback owned by presentation, never saved or fed into simulation.
#[cfg(feature = "pbr")]
#[derive(Default)]
struct ContactNotice {
    hit_at: Option<u64>,
    feedback: Option<(u64, &'static str)>,
}
#[cfg(feature = "pbr")]
impl ContactNotice {
    fn observe(
        &mut self,
        view: &aero_simulation::adventure::AdventureView,
        attack_requested: bool,
        events: &[aero_simulation::adventure::AdventureEvent],
    ) {
        if view.area != "lullaby"
            || view.hp == 0
            || attack_requested
            || events.iter().any(|e| {
                matches!(
                    e.kind.as_str(),
                    "swing" | "guard" | "swap" | "retry" | "enter"
                )
            })
        {
            self.hit_at = None;
            self.feedback = None;
        }
        if view.area == "lullaby" && view.hp > 0 {
            for ev in events {
                let msg = match ev.kind.as_str() {
                    "guard" => "BLOCKED - HEART SEALED",
                    "miss" => "MISSED - CHECK AIM AND RANGE",
                    "hurt" => "SLAM HIT",
                    "regather" => "TOYS REGROUPED",
                    "closed" => "OPENING ENDED",
                    "hit" | "open" | "unmade" => {
                        self.feedback = None;
                        continue;
                    }
                    _ => continue,
                };
                self.feedback = Some((ev.tick + 45, msg));
            }
            if let Some(hit) = events
                .iter()
                .find(|e| e.kind == "hit" && e.subject == "lullaby-heart")
            {
                self.hit_at = Some(hit.tick);
            }
        }
    }

    fn annotate(&self, view: &mut aero_presentation::SceneView) {
        if let Some((until, msg)) = self.feedback {
            if view.tag.tick < until {
                if let Some(p) = &mut view.prompt {
                    *p = format!("{msg} | {p}");
                }
            }
        }
    }
    fn display(
        &self,
        pixels: &mut aero_presentation::Capture,
        view: &aero_simulation::adventure::AdventureView,
    ) {
        if pixels.tag.tick == view.tick {
            if let Some((phase, confirmed)) = self.cue(view) {
                aero_presentation::combat_panel(pixels, phase, confirmed);
            }
        }
    }
    fn cue(
        &self,
        view: &aero_simulation::adventure::AdventureView,
    ) -> Option<(aero_presentation::HeartPhase, bool)> {
        use aero_presentation::HeartPhase;
        if view.area != "lullaby" {
            return None;
        }
        let phase = if view.boss_hp == 0 {
            HeartPhase::Quiet
        } else if view.open {
            HeartPhase::Open
        } else {
            HeartPhase::Sealed
        };
        let confirmed = view.hp > 0
            && self
                .hit_at
                .is_some_and(|t| (t..t + 120).contains(&view.tick));
        Some((phase, confirmed))
    }
}

pub fn rehearse(args: &[String]) -> Result<(), String> {
    let mut a = Adventure::new();
    let mut out = None;
    let mut script = None;
    let mut save_file = None;
    let mut count = None;
    let mut capture = false;
    #[cfg(feature = "pbr")]
    let mut reduced = false;
    let mut author_edits: std::collections::BTreeMap<
        u64,
        (u32, aero_simulation::adventure::AdventureRules),
    > = Default::default();
    let mut i = 0;
    let mut seen = std::collections::BTreeSet::new();
    while i < args.len() {
        if !seen.insert(args[i].as_str()) {
            return Err(format!("duplicate option {}", args[i]));
        }
        match args[i].as_str() {
            "--render" => capture = true,
            #[cfg(feature = "pbr")]
            "--reduced-motion" => reduced = true,
            s => {
                let p = args.get(i + 1).ok_or("missing option value")?;
                i += 1;
                match s {
                    "--out" => out = Some(PathBuf::from(p)),
                    "--edits" => {
                        if !cfg!(feature = "developer") {
                            return Err(
                                "controlled edits require separate development build".into()
                            );
                        }
                        let entries: Vec<serde_json::Value> =
                            serde_json::from_slice(&read_capped(Path::new(p), 512_000)?)
                                .map_err(|e| e.to_string())?;
                        if entries.is_empty() || entries.len() > 100 {
                            return Err("expected 1..100 author edits".into());
                        }
                        for e in entries {
                            let tick = e["before_tick"].as_u64().ok_or("missing tick")?;
                            let base = e["expected_revision"]
                                .as_u64()
                                .and_then(|r| u32::try_from(r).ok())
                                .ok_or("bad base")?;
                            let rules = serde_json::from_value(e["rules"].clone())
                                .map_err(|e| e.to_string())?;
                            if tick == 0 || author_edits.insert(tick, (base, rules)).is_some() {
                                return Err("ambiguous author edit".into());
                            }
                        }
                    }
                    "--input" => script = Some(PathBuf::from(p)),
                    "--load" => a = restore(&read_capped(Path::new(p), 2_000_000)?)?,
                    "--save" => save_file = Some(PathBuf::from(p)),
                    "--until" => count = Some(p.parse::<usize>().map_err(|e| e.to_string())?),
                    _ => return Err(format!("unknown rehearsal option {s}")),
                }
            }
        }
        i += 1
    }
    if capture && out.is_none() {
        return Err("--render requires --out new-directory".into());
    }
    #[cfg(not(feature = "pbr"))]
    if capture {
        return Err("no renderer: frame evidence unavailable".into());
    }
    let text = match script {
        Some(p) => String::from_utf8(read_capped(&p, 2_000_000)?).map_err(|e| e.to_string())?,
        None => ROUTE.to_string(),
    };
    let moves = parse_adventure_input(&text)?;
    #[cfg(feature = "pbr")]
    let mut notice = ContactNotice::default();
    let mut areas = std::collections::BTreeSet::new();
    let mut log = vec![];
    let mut cp = vec![];
    let initial = a.tick() as usize;
    let n = count.unwrap_or(moves.len());
    if n > moves.len() || n < initial {
        return Err("invalid replay range".into());
    }
    let authored = !author_edits.is_empty();
    if author_edits
        .keys()
        .any(|t| *t <= initial as u64 || *t > n as u64)
    {
        return Err("edit outside replay interval".into());
    }
    let planned_dir = out.as_deref().map(preflight_output).transpose()?;
    if let Some(save) = &save_file {
        // A save directly inside this newly-created evidence directory remains
        // supported. Reject its reserved artifacts and all other aliases up front.
        let mut nested = false;
        if let (Some(dir), Some(parent)) = (&planned_dir, save.parent()) {
            if preflight_output(parent).as_ref() == Ok(dir) {
                nested = true;
                let leaf = save
                    .file_name()
                    .and_then(|x| x.to_str())
                    .ok_or("save needs a file name")?;
                if matches!(
                    leaf,
                    "events.json" | "result.json" | "presentation-phases.json"
                ) || leaf.ends_with(".ppm")
                {
                    return Err("save path clashes with a reserved evidence artifact".into());
                }
            }
        }
        if !nested {
            let path = preflight_output(save)?;
            if planned_dir.as_ref() == Some(&path) {
                return Err("save and output directory must be distinct paths".into());
            }
        }
    }
    #[cfg(feature = "pbr")]
    let mut gfx_phases = vec![];
    #[cfg(feature = "pbr")]
    let mut gpu = if capture {
        {
            let mut g = aero_presentation::pbr::OfflineRenderer::new(640, 360)?;
            gfx_phases.push(install_measured(&mut g)?);
            Some(g)
        }
    } else {
        None
    };
    if let Some(dir) = &out {
        fs::create_dir(dir).map_err(|e| format!("new output directory: {e}"))?;
    }
    #[cfg(feature = "pbr")]
    let mut capture_one = |a: &Adventure,
                           notice: &ContactNotice,
                           area_first: bool|
     -> Result<(), String> {
        if let (Some(g), Some(dir)) = (&mut gpu, &out) {
            let v = a.view();
            let t = std::time::Instant::now();
            let mut view = scene_options(a, &Default::default(), reduced)?;
            notice.annotate(&mut view);
            let build = t.elapsed().as_nanos() as u64;
            let t = std::time::Instant::now();
            let mut cap = g.render_area(&view, &v.area, reduced)?;
            cap.require(&view.tag)?;
            notice.display(&mut cap, &v);
            let frame_us = t.elapsed().as_micros() as u64;
            let mark = g.last_timing();
            gfx_phases.push(json!({"area":v.area,"tick":v.tick,"area_first":area_first,"camera":view.tag.camera,"frame":view.tag.frame,"scene_build_ns":build,"offscreen_frame_complete_us":frame_us,"cpu_submit_us":mark.submit_micros,"readback_us":mark.readback_micros,"fence_us":mark.fence_micros,"hud_pack_us":mark.hud_pack_micros,"device_display":false}));
            let stem = format!("{:04}-{}", v.tick, v.area);
            write_new(&dir.join(format!("{stem}.ppm")), &cap.ppm())?;
        }
        Ok(())
    };
    #[cfg(feature = "pbr")]
    if capture && initial == n {
        let v = a.view();
        areas.insert(v.area.clone());
        cp.push(json!({"tick":v.tick,"area":v.area,"authority_hash":aero_content::k2::sha256(&a.checkpoint())}));
        capture_one(&a, &notice, true)?;
    }
    for m in &moves[initial..n] {
        if let Some((base, rules)) = author_edits.remove(&(a.tick() + 1)) {
            a.commit_rules(base, rules).map_err(str::to_string)?;
        }

        let events = a.step(*m).map_err(str::to_string)?;
        let v = a.view();
        #[cfg(feature = "pbr")]
        notice.observe(&v, m.attack, &events);
        let first = areas.insert(v.area.clone());
        let show = first
            || events
                .iter()
                .any(|e| matches!(e.kind.as_str(), "hit" | "win" | "reward"))
            || v.tick == n as u64;
        for e in events {
            log.push(e)
        }
        if show {
            let sha = aero_content::k2::sha256(&a.checkpoint());
            cp.push(json!({"tick":v.tick,"area":v.area,"authority_hash":sha}));
            #[cfg(feature = "pbr")]
            capture_one(&a, &notice, first)?;
        }
    }
    let result = json!({"areas":areas,"final":a.view(),"events":log.len(),"saved_states":cp,"rendered":capture,"source":if authored{"controlled author-edited replay, NOT ordinary discovery"}else{"authored ordinary input trace; not independent discovery"}});
    if let Some(dir) = out {
        #[cfg(feature = "pbr")]
        if capture {
            write_new(
                &dir.join("presentation-phases.json"),
                &serde_json::to_vec_pretty(&gfx_phases).unwrap(),
            )?;
        }
        write_new(
            &dir.join("events.json"),
            &serde_json::to_vec_pretty(&log).unwrap(),
        )?;
        write_new(
            &dir.join("result.json"),
            &serde_json::to_vec_pretty(&result).unwrap(),
        )?
    }
    if let Some(path) = save_file {
        write_save_new(&path, &save(&a))?
    }
    println!("{result}");
    Ok(())
}
#[cfg(feature = "desktop")]
pub fn play(args: &[String]) -> Result<(), String> {
    desktop_session(args, Adventure::new(), "Aero Engine")
}

/// Start from a replayed project state. No player save, replay or trace options
/// are accepted here, so a playtest cannot replace the shipping player's slot.
#[cfg(all(feature = "developer", feature = "desktop"))]
pub fn playtest(world: Adventure, revision: u64) -> Result<(), String> {
    desktop_session(
        &[],
        world,
        &format!("Aero Dream Studio | Playtest r{revision}"),
    )
}

#[cfg(feature = "desktop")]
fn desktop_session(args: &[String], mut a: Adventure, title: &str) -> Result<(), String> {
    use aero_presentation::{
        pbr::OfflineRenderer,
        sound::{LiveMix, Timbre},
        window::Playback,
        window::Window,
    };
    use std::time::{Duration, Instant};
    let mut destination = None;
    use crate::settings::menu::{self, Menu, Outcome};
    let mut options: Option<Menu> = None;
    let mut preferences = None;
    let mut settings = crate::settings::Settings::default();
    let mut slot_path = None;
    let mut recover = None;
    let mut recorded = None;
    let mut prescribed = None;
    let mut limit = None;
    let mut reduced = false;
    let mut i = 0usize;
    let (mut width, mut height) = (800, 450);
    let mut present = "auto";
    let mut vsync = false;
    let mut uncapped = false;
    let mut trace_path = None;
    let mut seen = std::collections::BTreeSet::new();
    while i < args.len() {
        let key = args[i].as_str();
        i += 1;
        if !seen.insert(key) {
            return Err(format!("duplicate option {key}"));
        }
        if key == "--reduced-motion" {
            reduced = true;
            continue;
        }
        if key == "--vsync" {
            vsync = true;
            continue;
        }
        if key == "--uncapped" {
            uncapped = true;
            continue;
        }
        let val = args.get(i).ok_or("missing option value")?;
        i += 1;
        match key {
            "--size" => {
                let (w, h) = val.split_once('x').ok_or("expected WIDTHxHEIGHT")?;
                width = w.parse().map_err(|_| "invalid width")?;
                height = h.parse().map_err(|_| "invalid height")?;
                if !(320..=4096).contains(&width) || !(180..=2160).contains(&height) {
                    return Err("unsupported dimensions".into());
                }
            }
            "--present" if matches!(val.as_str(), "auto" | "direct" | "copy") => {
                present = val.as_str()
            }
            "--trace" => trace_path = Some(PathBuf::from(val)),
            "--settings" | "--preferences" => {
                if seen.contains("--settings") && seen.contains("--preferences") {
                    return Err("choose --settings or --preferences".into());
                }
                settings = crate::settings::Settings::load(Path::new(val))?;
                if key == "--preferences" {
                    preferences = Some(PathBuf::from(val));
                }
            }
            "--slot" => slot_path = Some(PathBuf::from(val)),
            "--recover" => recover = Some(val.parse::<u64>().map_err(|_| "invalid generation")?),
            "--save" => destination = Some(PathBuf::from(val)),
            "--load" => a = restore(&read_capped(Path::new(val), 2_000_000)?)?,
            "--record" => recorded = Some(PathBuf::from(val)),
            "--replay" => {
                prescribed = Some(parse_adventure_input(
                    &String::from_utf8(read_capped(Path::new(val), 2_000_000)?)
                        .map_err(|e| e.to_string())?,
                )?)
            }
            "--stop" => limit = Some(val.parse::<u64>().map_err(|e| e.to_string())?),
            _ => return Err(format!("unknown option {key}")),
        }
    }
    if slot_path.is_some()
        && (seen.contains("--load")
            || destination.is_some()
            || prescribed.is_some()
            || recorded.is_some()
            || trace_path.is_some())
    {
        return Err(
            "slots require a separate live session without replay, trace, record, save or load"
                .into(),
        );
    }
    if recover.is_some() && slot_path.is_none() {
        return Err("--recover requires --slot".into());
    }
    let mut slot = if let Some(dir) = slot_path {
        let (slot, world) = crate::slots::Slot::open(&dir, recover)?;
        a = world;
        Some(slot)
    } else {
        None
    };
    let initial = a.tick();
    if recorded.is_some() && initial != 0 {
        return Err("record from a fresh spawn (restored prefixes are not known)".into());
    }
    if limit.is_none() {
        limit = prescribed.as_ref().map(|v| v.len() as u64);
    }
    if limit.is_some_and(|l| {
        l <= initial || l > 100000 || prescribed.as_ref().is_some_and(|v| l > v.len() as u64)
    }) {
        return Err("invalid stop tick".into());
    }
    crate::persistence::preflight_distinct(
        [
            destination.as_deref(),
            recorded.as_deref(),
            trace_path.as_deref(),
        ]
        .into_iter()
        .flatten(),
    )?;
    let force_reduced = reduced;
    reduced |= settings.reduced_motion;
    let direct = if present == "copy" {
        None
    } else {
        match OfflineRenderer::desktop(width, height, vsync) {
            Ok(g) => Some(g),
            Err(e) if present == "auto" && !vsync => {
                eprintln!("Direct presentation unavailable ({e}), using copy");
                None
            }
            Err(e) => return Err(e),
        }
    };
    let (mut g, mut copy) = if let Some(g) = direct {
        (g, None)
    } else {
        if vsync {
            return Err("vsync requires direct presentation".into());
        }
        let window = Window::new(width, height)?;
        (OfflineRenderer::new(width, height)?, Some(window))
    };
    let w = match copy.as_mut() {
        Some(w) => w,
        None => g.window()?,
    };
    w.configure_controls(
        &settings.bindings,
        settings.dead_zone,
        &settings.controller_bindings,
        settings.stick_sensitivity,
    )?;
    w.set_title(title)?;
    let driver = w.driver.clone();
    let mode = if copy.is_some() { "copy" } else { "direct" };
    eprintln!(
        "presentation={mode} {width}x{height} {driver} renderer={}",
        g.driver
    );
    g.hud_style = aero_presentation::HudStyle {
        scale: settings.text_scale,
        contrast: settings.high_contrast,
    };
    install_art(&mut g)?;
    g.warm_up()?;
    let mut log = if let Some(p) = recorded {
        let mut f = std::io::BufWriter::new(
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(p)
                .map_err(|e| e.to_string())?,
        );
        writeln!(f, "tick,side,forward,turn,action").map_err(|e| e.to_string())?;
        Some(f)
    } else {
        None
    };
    let mut mix = LiveMix::new();
    let mut dialogue_mix = LiveMix::new();
    let mut crossfader = aero_presentation::sound::AmbienceCrossfader::default();
    let mut last_hitstop_tick: Option<u64> = None;
    let mut sink = match Playback::new() {
        Ok(device) => Some(device),
        Err(e) => {
            eprintln!("Audio output unavailable; playing without sound: {e}");
            None
        }
    };
    let mut trace=trace_path.map(|p| -> Result<_,String>{
        let file=fs::OpenOptions::new().write(true).create_new(true).open(p).map_err(|e|e.to_string())?;
        let mut f=std::io::BufWriter::new(file);
        writeln!(f,"elapsed_us,tick,area,steps,poll_us,simulation_audio_us,scene_us,submit_us,readback_us,hud_us,present_path_us,work_us,swap_return_interval_us,discarded_ns").map_err(|e|e.to_string())?;
        Ok(f)
    }).transpose()?;
    let profile = Default::default();
    let mut clock = aero_kernel::clock::StepClock::default();
    let mut caption = None;
    let mut paused = false;
    let mut saved_tick = None;
    let mut exit_failed = false;
    let mut pause_message = String::new();
    let t0 = Instant::now();
    let mut last = t0;
    let mut previous = None;

    let mut notice = ContactNotice::default();
    let mut pending = PendingInput::default();
    let mut camera_rig = crate::camera::CameraRig::default();
    loop {
        let frame = Instant::now();
        let dt = frame.duration_since(last);
        last = frame;
        let k = match copy.as_mut() {
            Some(w) => w,
            None => g.window()?,
        }
        .poll();
        let polled = Instant::now();
        let closing = k.close_requested || (k.quit && options.is_none());
        if closing {
            // A second OS close notification must never silently discard progress.
            if exit_failed && k.quit && k.slide && !k.unfocused && !k.close_requested {
                return Err("player chose to exit with unsaved changes".into());
            }
            if let Some(active) = slot.as_mut().filter(|_| saved_tick != Some(a.tick())) {
                match active.publish(&a) {
                    Ok(id) => {
                        saved_tick = Some(a.tick());
                        println!("Saved progress generation {id}");
                        break;
                    }
                    Err(error) => {
                        eprintln!("Exit postponed, save failed: {error}");
                        exit_failed = true;
                        paused = true;
                        options = None;
                        reduced = force_reduced || settings.reduced_motion;
                        g.hud_style = aero_presentation::HudStyle {
                            scale: settings.text_scale,
                            contrast: settings.high_contrast,
                        };
                        let reason = if error.contains("stale slot writer") {
                            "NEWER SAVE EXISTS"
                        } else if error.contains("os error 28") {
                            "DISK FULL"
                        } else {
                            "CHECK SAVE FOLDER"
                        };
                        pause_message=format!("SAVE FAILED: {reason}\n{} / Y    RETRY SAVE\nHOLD {} AND PRESS {} TO DISCARD",
                            menu::key(&settings,"interact"),menu::key(&settings,"slide"),menu::key(&settings,"quit"));
                        let host = match copy.as_mut() {
                            Some(w) => w,
                            None => g.window()?,
                        };
                        host.set_title("Aero Engine | SAVE FAILED")?;
                    }
                }
            } else {
                break;
            }
        }
        let was_editing = options.is_some();
        let toggled = !closing && k.pause && !was_editing && prescribed.is_none() && !k.unfocused;

        if toggled {
            paused = !paused;
            exit_failed = false;
            pending = PendingInput::default();
            let save_key = menu::key(&settings, "interact");
            pause_message = if saved_tick == Some(a.tick()) {
                "SAVED".into()
            } else if slot.is_some() {
                format!("{save_key} / Y SAVE")
            } else {
                "NO PROGRESS SLOT".into()
            };
            let host = match copy.as_mut() {
                Some(w) => w,
                None => g.window()?,
            };
            host.set_title(if paused {
                "Aero Engine | PAUSED"
            } else {
                title
            })?;
        }
        if paused || (k.unfocused && prescribed.is_none()) {
            pending = PendingInput::default();
            if paused && !k.unfocused {
                if let Some(editor) = options.as_mut() {
                    match editor.input(k) {
                        Outcome::Editing => (),
                        Outcome::Cancel => {
                            options = None;
                        }
                        Outcome::Apply => {
                            let next = &editor.draft;
                            let result = if let Some(path) = &preferences {
                                menu::persist(path, &settings, next)
                            } else {
                                Ok(())
                            };
                            match result {
                                Ok(()) => {
                                    let host = match copy.as_mut() {
                                        Some(w) => w,
                                        None => g.window()?,
                                    };
                                    host.configure_controls(
                                        &next.bindings,
                                        next.dead_zone,
                                        &next.controller_bindings,
                                        next.stick_sensitivity,
                                    )?;
                                    settings = next.clone();
                                    if !settings.captions {
                                        caption = None;
                                    }
                                    options = None;
                                    let status = if preferences.is_some() {
                                        "OPTIONS SAVED"
                                    } else {
                                        "SESSION OPTIONS"
                                    };
                                    pause_message =
                                        if slot.is_some() && saved_tick != Some(a.tick()) {
                                            format!(
                                                "{status}\n{} / Y    SAVE",
                                                menu::key(&settings, "interact")
                                            )
                                        } else {
                                            status.into()
                                        };
                                }
                                Err(error) => {
                                    eprintln!("Preferences not saved: {error}");
                                    editor.warning = Some("SAVE FAILED - CANCEL OR RETRY".into());
                                }
                            }
                        }
                    }
                } else if k.swap && !toggled && !closing && !exit_failed {
                    options = Some(Menu::new(&settings));
                }
                let preview = options.as_ref().map_or(&settings, |m| &m.draft);
                reduced = force_reduced || preview.reduced_motion;
                g.hud_style = aero_presentation::HudStyle {
                    scale: preview.text_scale,
                    contrast: preview.high_contrast,
                };
                if k.interact && !closing && !toggled && !was_editing && options.is_none() {
                    if let Some(slot) = &mut slot {
                        if saved_tick != Some(a.tick()) {
                            pause_message = match slot.publish(&a) {
                                Ok(id) => {
                                    saved_tick = Some(a.tick());
                                    if exit_failed {
                                        exit_failed = false;
                                        let host = match copy.as_mut() {
                                            Some(w) => w,
                                            None => g.window()?,
                                        };
                                        host.set_title("Aero Engine | PAUSED")?;
                                    }
                                    format!("SAVED GENERATION {id}")
                                }
                                Err(e) => {
                                    eprintln!("Save failed: {e}");
                                    if exit_failed {
                                        continue;
                                    }
                                    format!(
                                        "SAVE FAILED\n{} / Y    RETRY",
                                        menu::key(&settings, "interact")
                                    )
                                }
                            };
                        }
                    }
                }
                let state = a.view();
                let mut view = scene_options(&a, &profile, reduced)?;
                let active_objects = a.objects();
                view.camera = camera_rig.update(
                    &view.camera,
                    &state.area,
                    state.upside_down,
                    &active_objects,
                    0.0,
                    reduced,
                );
                view.prompt = Some(if let Some(editor) = &options {
                    editor.prompt(&settings)
                } else if exit_failed {
                    format!(
                        "PAUSED\n{pause_message}\n{} / START    RESUME",
                        menu::key(&settings, "pause")
                    )
                } else {
                    format!(
                        "PAUSED\n{pause_message}\n{} / BACK    OPTIONS\n{} / START    RESUME",
                        menu::key(&settings, "swap"),
                        menu::key(&settings, "pause")
                    )
                });
                if let Some(w) = copy.as_mut() {
                    let cap = g.render_area(&view, &state.area, reduced)?;
                    cap.require(&view.tag)?;
                    w.show(&cap)?;
                } else {
                    g.present_area(&view, &state.area, reduced, None)?;
                }
            }
            std::thread::sleep(Duration::from_millis(if paused { 50 } else { 8 }));
            last = Instant::now();
            continue;
        }
        if toggled {
            last = Instant::now();
            continue;
        }
        pending.poll(k);
        // Do not charge shader compilation or the first swap to gameplay.
        // Present the initial state before starting the simulation clock.
        let steps = if previous.is_none() {
            0
        } else {
            clock.advance(dt)
        };
        if steps == 0 && !uncapped && previous.is_some() {
            std::thread::sleep(clock.remaining().min(Duration::from_millis(2)));
            continue;
        }
        let start_tick = a.tick();
        let stop = start_tick
            .saturating_add(steps)
            .min(limit.unwrap_or(u64::MAX));
        while a.tick() < stop {
            let cmd = prescribed
                .as_ref()
                .map_or_else(|| pending.take(), |v| v[a.tick() as usize]);
            let e = a.step(cmd).map_err(str::to_string)?;
            if let Some(f) = &mut log {
                let flags = [
                    ("interact", cmd.interact),
                    ("attack", cmd.attack),
                    ("jump", cmd.jump),
                    ("dash", cmd.dash),
                    ("dive", cmd.dive),
                    ("glide", cmd.glide),
                    ("slide", cmd.slide),
                    ("tune", cmd.tune),
                    ("swap", cmd.swap),
                    ("retry", cmd.retry),
                    ("interrupt", cmd.interrupt),
                    ("unfocused", cmd.unfocused),
                ];
                let joined = flags
                    .iter()
                    .filter_map(|(k, v)| v.then_some(*k))
                    .collect::<Vec<_>>()
                    .join("+");
                writeln!(
                    f,
                    "{},{},{},{},{}",
                    a.tick(),
                    cmd.side,
                    cmd.forward,
                    cmd.turn,
                    if joined.is_empty() { "-" } else { &joined }
                )
                .map_err(|e| e.to_string())?;
            }
            let v = a.view();
            notice.observe(&v, cmd.attack, &e);
            camera_rig.tick_shake();
            camera_rig.observe_events(&e, reduced, settings.flash_intensity);
            for ev in &e {
                if matches!(ev.kind.as_str(), "retry" | "enter") {
                    mix.clear();
                    dialogue_mix.clear();
                    if ev.kind == "retry" {
                        crossfader.reset();
                    }
                }
                if ev.kind == "hit" {
                    last_hitstop_tick = Some(ev.tick);
                }
                let (timbre, gain, ticks) = match ev.kind.as_str() {
                    "warn" => (Timbre::Warning, 0.17, ev.value.clamp(1, 20) as u32),
                    "hit" | "hurt" => (Timbre::Impact, 0.18, 9),
                    "guard" => (Timbre::Deflect, 0.13, 10),
                    "miss" => (Timbre::Miss, 0.10, 8),
                    "unmade" | "open" | "memory" | "stamp" => (Timbre::Chime, 0.12, 10),
                    _ => (Timbre::Hum, 0.10, 6),
                };
                if settings.captions
                    && !matches!(
                        ev.kind.as_str(),
                        "guard" | "hurt" | "warn" | "closed" | "regather" | "hit" | "miss"
                    )
                {
                    let label = if ev.kind == "memory" {
                        format!(
                            "MEMORY: {}",
                            ev.subject
                                .strip_suffix("-memory")
                                .unwrap_or(&ev.subject)
                                .to_uppercase()
                        )
                    } else {
                        format!("{} {}", ev.kind, ev.subject)
                    };
                    caption = Some((ev.tick + 90, label));
                }
                let target_mix = if ev.kind == "memory" {
                    &mut dialogue_mix
                } else {
                    &mut mix
                };
                target_mix.emit(
                    &format!("{}-{}", ev.tick, ev.ordinal),
                    ev.tick,
                    timbre,
                    gain,
                    ticks,
                )?;
            }
            let mut block = mix.block(v.tick, 1)?.volume(settings.effects);
            block.add(&dialogue_mix.block(v.tick, 1)?.volume(settings.dialogue))?;
            let room_amb = match v.area.as_str() {
                "deep-end" => aero_presentation::sound::water_loop(v.tick, 1, v.submerged)?,
                "dream-lab" => {
                    aero_presentation::sound::dream_lab_loop(v.tick, 1, a.desk_scattered())?
                }
                "broken-sky" => aero_presentation::sound::broken_sky_loop(v.tick, 1)?,
                _ => aero_presentation::sound::mix(v.tick, 1, &[])?,
            }
            .volume(settings.ambience);
            block.add(&crossfader.apply(&v.area, room_amb))?;
            let room_music = match v.area.as_str() {
                "lullaby" => {
                    aero_presentation::sound::lullaby_music_loop(v.tick, 1, v.verse, v.open)?
                }
                "arcade" => aero_presentation::sound::arcade_loop(v.tick, 1, a.arcade_progress())?,
                _ => aero_presentation::sound::mix(v.tick, 1, &[])?,
            }
            .volume(settings.music);
            block.add(&room_music)?;
            if v.tv_hum_millidb.is_some() {
                let hum = aero_presentation::sound::tv_loop(v.tick, 1, v.tv_hum_millidb)?;
                block.add(&hum.volume(settings.dialogue))?;
            }
            if let Some(dev) = &sink {
                if let Err(e) = dev.queue(&block) {
                    eprintln!("Sound disabled: {e}");
                    sink = None
                }
            }
        }
        let simulated = Instant::now();
        let s = a.view();
        let mut view = scene_options(&a, &profile, reduced)?;
        let hitstop_active =
            !reduced && last_hitstop_tick.is_some_and(|t| s.tick >= t && s.tick < t + 3);
        if hitstop_active {
            // Brief presentation-only sword freeze on landed hit without changing simulation.
            view.shapes.retain(|sh| !sh.id.starts_with("rig.ren."));
            let (swing, gather, reward) = a.presentation_phase();
            let hs = aero_presentation::RoomVisualState {
                hitstop_active: true,
                flash_intensity: settings.flash_intensity,
                ..Default::default()
            };
            aero_presentation::adventure_feedback_ex(
                &mut view,
                &s.area,
                s.actor == "Ren",
                (swing, gather, reward),
                reduced,
                &hs,
            );
        }
        if a.flip_pending() {
            if let Some(p) = view.prompt.as_mut() {
                *p = format!("GRAVITY SHIFT | {p}");
            }
        }
        let active_objects = a.objects();
        view.camera = camera_rig.update(
            &view.camera,
            &s.area,
            s.upside_down,
            &active_objects,
            dt.as_secs_f32(),
            reduced,
        );
        notice.annotate(&mut view);
        if let Some(prompt) = view.prompt.as_mut() {
            if !settings.bindings.is_empty() {
                *prompt = prompt
                    .split(" | ")
                    .map(|part| {
                        for (name, original, suffix) in [
                            ("retry", "ENTER", ":"),
                            ("interact", "F", ":"),
                            ("swap", "TAB", " /"),
                            ("tune", "R", " /"),
                            ("attack", "J", " /"),
                        ] {
                            if let Some(code) = settings.bindings.get(name) {
                                if part
                                    .strip_prefix(original)
                                    .is_some_and(|rest| rest.starts_with(suffix))
                                {
                                    return format!(
                                        "{}{}",
                                        Window::key_name(*code),
                                        &part[original.len()..]
                                    );
                                }
                            }
                        }
                        part.to_owned()
                    })
                    .collect::<Vec<_>>()
                    .join(" | ");
            }
            if let Some((_, text)) = caption.as_ref().filter(|(until, _)| *until > s.tick) {
                *prompt = format!("{text} | {prompt}");
            }
        }
        let built = Instant::now();
        if let Some(w) = copy.as_mut() {
            let mut cap = g.render_area(&view, &s.area, reduced)?;
            cap.require(&view.tag)?;
            notice.display(&mut cap, &s);
            w.show(&cap)?;
        } else {
            g.present_area(&view, &s.area, reduced, notice.cue(&s))?;
        }
        let now = Instant::now();
        if let Some(f) = &mut trace {
            let m = g.last_timing();
            writeln!(
                f,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                (now - t0).as_micros(),
                s.tick,
                s.area,
                s.tick - start_tick,
                (polled - frame).as_micros(),
                (simulated - polled).as_micros(),
                (built - simulated).as_micros(),
                m.submit_micros,
                m.readback_micros,
                m.hud_pack_micros,
                (now - built).as_micros(),
                (now - frame).as_micros(),
                previous.map_or(0, |prev: Instant| (now - prev).as_micros()),
                clock.discarded_ns
            )
            .map_err(|e| e.to_string())?;
        }
        if previous.is_none() {
            last = now;
        }
        previous = Some(now);
        if limit == Some(s.tick) {
            break;
        }
        if uncapped && copy.is_some() {
            std::thread::yield_now();
        }
    }
    if let Some(f) = &mut trace {
        f.flush().map_err(|e| e.to_string())?;
    }
    if let Some(slot) = slot.as_mut().filter(|_| saved_tick != Some(a.tick())) {
        let generation = slot.publish(&a)?;
        println!("Saved progress generation {generation}");
    }
    if let Some(file) = destination {
        write_save_new(&file, &save(&a))?;
    }
    if let Some(mut f) = log {
        f.flush().map_err(|e| e.to_string())?;
    }
    println!(
        "Exited at tick {} · area {} · stamps {}",
        a.tick(),
        a.view().area,
        a.view().stamps
    );
    Ok(())
}

/// Held inputs span catch-up steps. Presses survive zero-step frames exactly once.
#[cfg(feature = "desktop")]
#[derive(Default)]
struct PendingInput {
    held: AdventureInput,
    edges: AdventureInput,
}
#[cfg(feature = "desktop")]
impl PendingInput {
    fn poll(&mut self, k: aero_presentation::window::WindowInput) {
        if k.focus_reset || k.unfocused {
            *self = Self::default();
        }
        if k.unfocused {
            self.held.unfocused = true;
            return;
        }
        self.held = AdventureInput {
            side: k.side,
            forward: k.forward,
            dive: k.dive,
            slide: k.slide,
            glide: k.held_jump,
            jump: k.held_jump,
            ..Default::default()
        };
        let e = &mut self.edges;
        if k.tap_side != 0 {
            e.side = k.tap_side.clamp(-1, 1);
        }
        if k.tap_forward != 0 {
            e.forward = k.tap_forward.clamp(-1, 1);
        }
        if k.turn != 0 {
            e.turn = k.turn;
        }
        e.dive |= k.tap_dive;
        e.slide |= k.tap_slide;
        e.jump |= k.jump;
        e.attack |= k.attack;
        e.interact |= k.interact;
        e.interrupt |= k.interrupt;
        e.dash |= k.dash;
        e.tune |= k.tune;
        e.swap |= k.swap;
        e.retry |= k.retry;
    }
    fn take(&mut self) -> AdventureInput {
        let mut cmd = std::mem::take(&mut self.edges);
        if self.held.side != 0 {
            cmd.side = self.held.side;
        }
        if self.held.forward != 0 {
            cmd.forward = self.held.forward;
        }
        cmd.slide |= self.held.slide;
        cmd.dive |= self.held.dive;
        cmd.glide = self.held.glide;
        cmd.jump |= self.held.jump;
        cmd.unfocused = self.held.unfocused;
        cmd
    }
}
#[cfg(feature = "desktop")]
#[test]
fn buffered_taps_holds_and_focus_across_stalls() {
    use aero_presentation::window::WindowInput;
    let mut p = PendingInput::default();
    for polls in [0, 1, 2, 4, 8, 16] {
        p.poll(WindowInput {
            tap_forward: 1,
            tap_dive: true,
            attack: true,
            ..Default::default()
        });
        for _ in 0..polls {
            p.poll(WindowInput::default());
        }
        assert_eq!(
            p.take(),
            AdventureInput {
                forward: 1,
                dive: true,
                attack: true,
                ..Default::default()
            }
        );
        assert_eq!(p.take(), AdventureInput::default());
    }
    p.poll(WindowInput {
        jump: true,
        held_jump: true,
        side: -1,
        turn: 1,
        ..Default::default()
    });
    for n in 0..8 {
        let cmd = p.take();
        assert!(cmd.glide && cmd.jump && cmd.side == -1);
        assert_eq!(cmd.turn, if n == 0 { 1 } else { 0 });
    }
    p.poll(WindowInput {
        attack: true,
        ..Default::default()
    });
    p.poll(WindowInput {
        focus_reset: true,
        ..Default::default()
    });
    assert_eq!(p.take(), AdventureInput::default());
}

#[cfg(all(test, feature = "pbr"))]
#[test]
fn lullaby_feedback_is_derived_and_survives_restore() {
    use aero_presentation::MeshKind;
    let mut a = Adventure::new();
    let inputs = parse_adventure_input(ROUTE).unwrap();
    for cmd in &inputs[..563] {
        a.step(*cmd).unwrap();
    }
    let scene = scene_options(&a, &Default::default(), true).unwrap();
    scene.validate().unwrap();
    assert!(scene.prompt.unwrap().contains("TUNE bell"));
    assert!(scene.shapes.iter().any(|o| o.id == "toy.focus"));
    for (name, mesh) in [
        ("bell", MeshKind::Bell),
        ("moon", MeshKind::Crescent),
        ("top", MeshKind::Spindle),
        ("kite", MeshKind::Bevel),
        ("doll", MeshKind::Sphere),
    ] {
        assert!(scene.shapes.iter().any(|o| o.id == name && o.mesh == mesh));
    }
    for cmd in &inputs[563..597] {
        a.step(*cmd).unwrap();
    }
    let before = a.checkpoint();
    let restored = Adventure::restore(&before).unwrap();
    for reduced in [false, true] {
        let view = scene_options(&restored, &Default::default(), reduced).unwrap();
        view.validate().unwrap();
        assert!(view.prompt.unwrap().contains("SLAM"));
        assert!(view.shapes.iter().any(|o| o.id == "slam.warning"));
    }
    assert_eq!(restored.checkpoint(), before);
}
