use aero_simulation::adventure::*;
const SCRIPT: &str = include_str!("../../fixtures/gameplay/adventure/scripted-normal.csv");
#[test]
fn public_route_crosses_three_verses_and_preserves_reward() {
    let inputs = parse_adventure_input(SCRIPT).unwrap();
    assert_eq!(inputs.len(), 1331);
    let mut a = Adventure::new();
    let first = replay_adventure(&mut a, &inputs).unwrap();
    assert_eq!(a.view().area, "broken-sky");
    assert_eq!(a.view().stamps, 1);
    assert_eq!(first.iter().filter(|e| e.kind == "stamp").count(), 1);
    assert_eq!(first.iter().filter(|e| e.kind == "valve").count(), 3);
    assert_eq!(first.iter().filter(|e| e.kind == "memory").count(), 6);
    assert_eq!(first.iter().filter(|e| e.kind == "open").count(), 3);
    assert_eq!(first.iter().filter(|e| e.kind == "hit").count(), 8);
    let before = first.iter().position(|e| e.kind == "open").unwrap();
    assert_eq!(
        first[..before]
            .iter()
            .filter(|e| e.kind == "unmade")
            .count(),
        5
    );
    let mut b = Adventure::new();
    let mut second = Vec::new();
    for chunk in inputs.chunks(121) {
        second.extend(replay_adventure(&mut b, chunk).unwrap());
        b = Adventure::restore(&b.checkpoint()).unwrap()
    }
    assert_eq!(first, second);
    assert_eq!(a.checkpoint(), b.checkpoint());
}
#[test]
fn input_and_save_negative_no_injected_state() {
    for s in [
        "1,0,0,0,warp",
        "1,0,0,0,force-victory",
        "1,0,0,0,attack+attack",
        "2,0,0,0,interact",
        "1,0,2,0,interact",
    ] {
        assert!(parse_adventure_input(&format!("tick,side,forward,turn,action\n{s}\n")).is_err());
    }
    let a = Adventure::new();
    let s = String::from_utf8(a.checkpoint()).unwrap();
    for bad in [
        s.replace("\"hp\":3", "\"hp\":0"),
        s.replace("\"area\":0", "\"area\":5"),
        s.replace("\"schema\":3", "\"schema\":9"),
    ] {
        assert!(Adventure::restore(bad.as_bytes()).is_err())
    }
}
#[test]
fn reachable_water_goes_under_and_returns_above_visible_waterplane_and_restores() {
    let s = include_str!("../../fixtures/gameplay/adventure/pool-normal.csv");
    let frames = parse_adventure_input(s).unwrap();
    let mut a = Adventure::new();
    let mut tr = Vec::new();
    let mut submerged = false;
    for (i, k) in frames.iter().enumerate() {
        tr.extend(a.step(*k).unwrap());
        let v = a.view();
        if v.submerged {
            assert!(v.eye_y_mm < -220 && v.swimming);
            submerged = true
        }
        if i == 84 {
            let b = Adventure::restore(&a.checkpoint()).unwrap();
            assert_eq!(b.view(), v)
        }
    }
    assert!(submerged);
    assert!(!a.view().submerged);
    assert_eq!(tr.iter().filter(|e| e.kind == "submerge").count(), 1);
    assert_eq!(tr.iter().filter(|e| e.kind == "surface").count(), 1);
}
#[test]
fn airborne_glide_and_ground_slide_change_real_displacement_not_input_only() {
    let mut a = Adventure::new();
    let mut b = Adventure::new();
    for t in 0..17 {
        let normal = AdventureInput {
            jump: t == 0,
            ..Default::default()
        };
        a.step(normal).unwrap();
        b.step(AdventureInput {
            glide: true,
            ..normal
        })
        .unwrap();
    }
    assert!(b.view().y_mm > a.view().y_mm);
    let mut c = Adventure::new();
    let tr = c
        .step(AdventureInput {
            slide: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(c.view().z_mm, -200);
    assert!(tr.iter().any(|e| e.kind == "slide"));
}
#[test]
fn blinded_input_with_author_change_visible_on_next_window_only() {
    let frames = parse_adventure_input(SCRIPT).unwrap();
    let mut a = Adventure::new();
    let mut saw_close = false;
    let mut expires = None;
    let mut new_window = false;
    for input in frames {
        let events = a.step(input).unwrap();
        for e in events {
            if e.kind == "open" && expires.is_none() {
                let (rev, r) = a.active_rules();
                let mut changed = r.clone();
                changed.open_ticks = [25; 3];
                a.commit_rules(rev, changed).unwrap();
                expires = Some(e.tick + e.value as u64);
                // Keep the already-open first interval alive without attacking; test [open,close).
                for t in (e.tick + 1)..=expires.unwrap() {
                    let v = a.step(AdventureInput::default()).unwrap();
                    if t == expires.unwrap() {
                        assert!(v.iter().any(|e| e.kind == "closed"));
                        saw_close = true
                    } else {
                        assert!(a.view().open)
                    }
                }
                // Original action sequence is now shifted; rebuild another five-toy opening from normal input.
                let mut cmd = |n: usize, x: i8, z: i8, tune: bool| {
                    for _ in 0..n {
                        a.step(AdventureInput {
                            side: x,
                            forward: z,
                            tune,
                            ..Default::default()
                        })
                        .unwrap();
                    }
                };
                cmd(40, -1, 0, false);
                for i in 0..5 {
                    cmd(1, 0, 0, true);
                    if i < 4 {
                        cmd(10, 1, 0, false)
                    }
                }
                assert!(a.view().open);
                for _ in 0..24 {
                    a.step(Default::default()).unwrap();
                    assert!(a.view().open)
                }
                let close = a.step(Default::default()).unwrap();
                assert!(close.iter().any(|e| e.kind == "closed"));
                new_window = true;
                break;
            }
        }
        if new_window {
            break;
        }
    }
    assert!(saw_close && new_window);
}
#[test]
fn author_radius_and_failed_update_are_atomic() {
    let mut a = Adventure::new();
    for _ in 0..20 {
        a.step(AdventureInput {
            side: 1,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..12 {
        a.step(AdventureInput {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    let k = AdventureInput {
        interact: true,
        ..Default::default()
    };
    assert!(a.step(k).unwrap().iter().any(|e| e.kind == "out-of-range"));
    let (rev, r) = a.active_rules();
    let mut update = r.clone();
    update.use_radius_mm = 850;
    let mut invalid = update.clone();
    invalid.slam_warn_tick = invalid.slam_impact_tick;
    let ck = a.checkpoint();
    assert!(a.commit_rules(rev, invalid).is_err());
    assert_eq!(a.checkpoint(), ck);
    assert_eq!(a.commit_rules(rev, update.clone()), Ok(2));
    assert!(a.step(k).unwrap().iter().any(|e| e.kind == "valve"));
    let ck = a.checkpoint();
    assert_eq!(a.commit_rules(rev, update), Err("stale-rules"));
    assert_eq!(a.checkpoint(), ck)
}
#[test]
fn placed_trigger_agrees_with_scene_and_round_trip() {
    let mut world = Adventure::new();
    let (rev, rules) = world.active_rules();
    let mut r = rules.clone();
    r.placements.insert("desk".into(), [0, 0]);
    assert!(world.commit_rules(rev, r.clone()).is_err());
    r.placements.clear();
    r.placements.insert("east-valve".into(), [0, -200]);
    world.commit_rules(rev, r).unwrap();
    let mut w = Adventure::restore(&world.checkpoint()).unwrap();
    assert_eq!(
        w.objects()
            .into_iter()
            .find(|o| o.id == "east-valve")
            .unwrap()
            .center,
        [0, 750, -200]
    );
    let result = w
        .step(AdventureInput {
            interact: true,
            ..Default::default()
        })
        .unwrap();
    assert!(result
        .iter()
        .any(|e| e.kind == "valve" && e.subject == "east-valve"));
}
