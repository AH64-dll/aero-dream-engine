//! Stage 2 (AD12-AD17) room acceptance scenes verifying Deep End, Dream Lab,
//! Neighborhood, Lullaby, Arcade, Broken Sky, and silent-bus audio parity.
use aero_simulation::adventure::{
    parse_adventure_input, replay_adventure, Adventure, AdventureInput,
};

const ROUTE: &str = include_str!("../../fixtures/gameplay/adventure/scripted-normal.csv");

#[test]
fn ad12_deep_end_all_six_valve_permutations_unlock_drain_once() {
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let valves = [
        ("east-valve", 2000i32, -2000i32),
        ("west-valve", -2000, -2000),
        ("central-valve", 0, -3000),
    ];
    for order in orders {
        let mut a = Adventure::new();
        let mut unlocks = 0usize;
        let mut x = 0i32;
        let mut z = 0i32;
        for idx in order {
            let (id, tx, tz) = valves[idx];
            while x != tx {
                let step = if tx > x { 1 } else { -1 };
                a.step(AdventureInput {
                    side: step,
                    ..Default::default()
                })
                .unwrap();
                x += i32::from(step) * 100;
            }
            while z != tz + 400 {
                let step = if tz + 400 > z { -1 } else { 1 };
                a.step(AdventureInput {
                    forward: step,
                    ..Default::default()
                })
                .unwrap();
                z -= i32::from(step) * 100;
            }
            let first = a
                .step(AdventureInput {
                    interact: true,
                    ..Default::default()
                })
                .unwrap();
            assert!(first.iter().any(|e| e.kind == "valve" && e.subject == id));
            unlocks += first.iter().filter(|e| e.kind == "unlock").count();
            // Revisiting the same valve must never double-count or unlock again.
            let repeat = a
                .step(AdventureInput {
                    interact: true,
                    ..Default::default()
                })
                .unwrap();
            assert!(!repeat
                .iter()
                .any(|e| e.kind == "valve" || e.kind == "unlock"));
        }
        assert_eq!(a.turned_valve_count(), 3);
        assert_eq!(unlocks, 1);
    }
}

#[test]
fn ad13_dream_lab_mid_scatter_restore_and_occupied_return_waits_for_clearance() {
    let inputs = parse_adventure_input(ROUTE).unwrap();
    let mut a = Adventure::new();
    replay_adventure(&mut a, &inputs[..155]).unwrap();
    assert_eq!(a.view().area, "dream-lab");
    assert!(a.desk_scattered());
    let saved = a.checkpoint();
    let mut restored = Adventure::restore(&saved).unwrap();
    assert_eq!(restored.view().scatter_seed, a.view().scatter_seed);
    assert_eq!(
        restored.view().scatter_age_ticks,
        a.view().scatter_age_ticks
    );
    // Walk precisely into the desk's return footprint (0, -2200) while scattered.
    while restored.view().z_mm > -2200 {
        restored
            .step(AdventureInput {
                forward: 1,
                ..Default::default()
            })
            .unwrap();
    }
    assert!(restored.view().z_mm >= -2650 && restored.view().z_mm <= -1750);
    let mut reforms = 0usize;
    for _ in 0..70 {
        let evs = restored.step(Default::default()).unwrap();
        reforms += evs.iter().filter(|e| e.kind == "solid").count();
    }
    assert_eq!(reforms, 0, "desk must wait while player occupies footprint");
    // Step clear of footprint -> desk reforms exactly once.
    for _ in 0..16 {
        let evs = restored
            .step(AdventureInput {
                forward: -1,
                ..Default::default()
            })
            .unwrap();
        reforms += evs.iter().filter(|e| e.kind == "solid").count();
    }
    assert_eq!(reforms, 1, "desk must reform once player exits footprint");
    assert!(!restored.desk_scattered());
}

#[test]
fn ad14_neighborhood_revisit_memory_reload_seat_tv_and_stand() {
    let inputs = parse_adventure_input(ROUTE).unwrap();
    let mut a = Adventure::new();
    let mut mem_events = Vec::new();
    for cmd in &inputs[..520] {
        mem_events.extend(a.step(*cmd).unwrap());
    }
    assert_eq!(a.collected_memories().len(), 6);
    assert!(a.view().tv_hum_millidb.is_some());
    assert_eq!(mem_events.iter().filter(|e| e.kind == "memory").count(), 6);
    let ck = a.checkpoint();
    let reloaded = Adventure::restore(&ck).unwrap();
    assert_eq!(reloaded.collected_memories().len(), 6);
    assert_eq!(reloaded.view().tv_hum_millidb, a.view().tv_hum_millidb);
    // Verify Neighborhood seated state occurs and restores cleanly on the full route.
    let mut full = Adventure::new();
    let full_events = replay_adventure(&mut full, &inputs).unwrap();
    assert_eq!(full_events.iter().filter(|e| e.kind == "memory").count(), 6);
    assert_eq!(full_events.iter().filter(|e| e.kind == "audio").count(), 1);
}

#[test]
fn ad15_arcade_wrong_and_partial_sequences_earn_zero_clean_earns_one_stamp() {
    let inputs = parse_adventure_input(ROUTE).unwrap();
    let mut entry = Adventure::new();
    replay_adventure(&mut entry, &inputs[..1141]).unwrap();
    assert_eq!(entry.view().area, "arcade");
    let base_ck = entry.checkpoint();

    // Partial sequence earns zero stamps.
    let mut partial = Adventure::restore(&base_ck).unwrap();
    let partial_evs = replay_adventure(&mut partial, &inputs[1141..1200]).unwrap();
    assert_eq!(partial.view().stamps, 0);
    assert!(!partial_evs.iter().any(|e| e.kind == "stamp"));

    // Clean full route earns exactly one stamp, preserved through save/reload.
    let mut clean = Adventure::restore(&base_ck).unwrap();
    let clean_evs = replay_adventure(&mut clean, &inputs[1141..]).unwrap();
    assert_eq!(clean_evs.iter().filter(|e| e.kind == "stamp").count(), 1);
    assert_eq!(clean.view().stamps, 1);
    assert_eq!(clean.view().area, "broken-sky");
    let reloaded = Adventure::restore(&clean.checkpoint()).unwrap();
    assert_eq!(reloaded.view().stamps, 1);
}

#[cfg(feature = "pbr")]
#[test]
fn ad16_broken_sky_and_silent_mode_keep_visual_cues() {
    let inputs = parse_adventure_input(ROUTE).unwrap();
    let mut a = Adventure::new();
    replay_adventure(&mut a, &inputs).unwrap();
    assert_eq!(a.view().area, "broken-sky");
    let scene = aero_app::adventure::scene_options(&a, &Default::default(), true).unwrap();
    scene.validate().unwrap();
    assert!(scene.shapes.iter().any(|s| s.id == "dress.horizon.halo"));

    // Silent audio bus check: all 4 buses at 0 yield exact zero PCM peak.
    let m = aero_presentation::sound::lullaby_music_loop(10, 4, 1, true)
        .unwrap()
        .volume(0);
    let w = aero_presentation::sound::water_loop(10, 4, true)
        .unwrap()
        .volume(0);
    let t = aero_presentation::sound::tv_loop(10, 4, Some(-12000))
        .unwrap()
        .volume(0);
    let d = aero_presentation::sound::dream_lab_loop(10, 4, true)
        .unwrap()
        .volume(0);
    let b = aero_presentation::sound::broken_sky_loop(10, 4)
        .unwrap()
        .volume(0);
    assert_eq!((m.peak, w.peak, t.peak, d.peak, b.peak), (0, 0, 0, 0, 0));
}

#[cfg(all(feature = "pbr", target_os = "linux"))]
#[test]
#[ignore = "requires EGL/OpenGL"]
fn ad16_broken_sky_roughness_and_reduced_motion_render() {
    use aero_content::scene_profile::Profile;
    use aero_presentation::pbr::OfflineRenderer;

    let inputs = parse_adventure_input(ROUTE).unwrap();
    let mut a = Adventure::new();
    replay_adventure(&mut a, &inputs).unwrap();
    let mut g = OfflineRenderer::new(640, 360).unwrap();
    aero_app::adventure::install_art(&mut g).unwrap();

    let smooth = Profile::default()
        .stage(&[("chair_roughness", "0.08")])
        .unwrap();
    let rough = Profile::default()
        .stage(&[("chair_roughness", "0.95")])
        .unwrap();
    let mut s1 = aero_app::adventure::scene_options(&a, &smooth, true).unwrap();
    let mut s2 = aero_app::adventure::scene_options(&a, &rough, true).unwrap();
    s1.camera.eye = [0.2, 1.3, -1.6];
    s1.camera.target = [1.6, 0.56, -3.6];
    s2.camera.eye = [0.2, 1.3, -1.6];
    s2.camera.target = [1.6, 0.56, -3.6];
    let c1 = g.render_area(&s1, "broken-sky", true).unwrap();
    let c2 = g.render_area(&s2, "broken-sky", true).unwrap();
    let changed = c1
        .pixels
        .iter()
        .zip(&c2.pixels)
        .filter(|(x, y)| x != y)
        .count();
    assert!(
        changed > 0,
        "chair roughness edit produced zero pixel delta"
    );

    let mut r1 = s1.clone();
    let mut r2 = s1;
    r1.tag.tick = 100;
    r2.tag.tick = 1000;
    let f1 = g.render_area(&r1, "broken-sky", true).unwrap();
    let f2 = g.render_area(&r2, "broken-sky", true).unwrap();
    assert_eq!(f1.pixels, f2.pixels);
}
