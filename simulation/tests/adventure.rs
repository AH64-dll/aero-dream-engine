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

#[test]
fn lullaby_hints_and_contacts_follow_physical_windows() {
    let inputs = parse_adventure_input(SCRIPT).unwrap();
    let at = |n| {
        let mut a = Adventure::new();
        replay_adventure(&mut a, &inputs[..n]).unwrap();
        a
    };
    let mut bell = at(563);
    let state = bell.checkpoint();
    assert_eq!(
        bell.lullaby_cue().unwrap().tune_target.as_deref(),
        Some("bell")
    );
    assert_eq!(bell.checkpoint(), state);
    let e = bell.step(inputs[563]).unwrap();
    assert!(e.iter().any(|e| e.kind == "unmade" && e.subject == "bell"));
    assert_eq!(bell.lullaby_cue().unwrap().tune_target, None);
    assert_eq!(bell.lullaby_cue().unwrap().regather_ticks, Some(300));
    assert!(!bell
        .step(inputs[564])
        .unwrap()
        .iter()
        .any(|e| e.kind == "unmade"));
    assert!(!at(596).lullaby_cue().unwrap().slam_warning);
    let warning = at(597);
    assert!(warning.lullaby_cue().unwrap().slam_warning);
    assert_eq!(
        warning.lullaby_cue(),
        Adventure::restore(&warning.checkpoint())
            .unwrap()
            .lullaby_cue()
    );
    assert!(!at(612).lullaby_cue().unwrap().slam_warning);
    let ready = at(658);
    assert!(ready.lullaby_cue().unwrap().strike_aligned);
    for (offset, expected) in [(-1, "hit"), (0, "guard"), (1, "guard")] {
        let mut a = Adventure::restore(&ready.checkpoint()).unwrap();
        let remaining = a.lullaby_cue().unwrap().open_ticks.unwrap() as i64;
        let start = remaining + offset - i64::from(a.active_rules().1.hit_begin);
        let mut results = vec![];
        for i in 1..=start + 20 {
            let e = a
                .step(AdventureInput {
                    attack: i == start,
                    ..Default::default()
                })
                .unwrap();
            results.extend(
                e.into_iter()
                    .filter(|e| matches!(e.kind.as_str(), "hit" | "guard" | "miss")),
            );
        }
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].kind, expected);
        assert_eq!(
            results[0].tick,
            (ready.tick() as i64 + remaining + offset) as u64
        );
    }
    for interrupt in [false, true] {
        let mut a = Adventure::restore(&ready.checkpoint()).unwrap();
        let mut misses = vec![];
        for n in 0..24 {
            for e in a
                .step(AdventureInput {
                    attack: n == 0,
                    turn: i8::from(n == 0),
                    interrupt: interrupt && n == 2,
                    ..Default::default()
                })
                .unwrap()
            {
                assert!(!matches!(e.kind.as_str(), "hit" | "guard"));
                if e.kind == "miss" {
                    misses.push(e.tick);
                }
            }
        }
        assert_eq!(misses, if interrupt { vec![] } else { vec![666] });
    }
}

#[test]
fn every_opening_expires_on_its_pinned_tick() {
    let mut a = Adventure::new();
    let mut seen = 0;
    for cmd in parse_adventure_input(SCRIPT).unwrap() {
        for e in a.step(cmd).unwrap() {
            if e.kind != "open" {
                continue;
            }
            seen += 1;
            let mut branch = Adventure::restore(&a.checkpoint()).unwrap();
            for left in (1..=e.value as u64).rev() {
                assert_eq!(branch.lullaby_cue().unwrap().open_ticks, Some(left));
                let expired = branch
                    .step(Default::default())
                    .unwrap()
                    .iter()
                    .any(|x| x.kind == "closed");
                assert_eq!(expired, left == 1);
            }
            assert!(!branch.view().open);
        }
    }
    assert_eq!(seen, 3);
}

#[test]
fn movement_glide_dash_corners_ceiling_water_and_stepclock_invariance() {
    // 1. Dash into room boundaries and solid colliders never escapes valid interior.
    let mut corner = Adventure::new();
    for _ in 0..80 {
        corner
            .step(AdventureInput {
                forward: 1,
                side: -1,
                dash: true,
                ..Default::default()
            })
            .unwrap();
        let v = corner.view();
        assert!((-3800..=3800).contains(&v.x_mm));
        assert!((-6000..=500).contains(&v.z_mm));
    }

    // 2. Held glide clamps downward velocity vs free fall.
    let mut fall = Adventure::new();
    let mut glide = Adventure::new();
    fall.step(AdventureInput {
        jump: true,
        ..Default::default()
    })
    .unwrap();
    glide
        .step(AdventureInput {
            jump: true,
            glide: true,
            ..Default::default()
        })
        .unwrap();
    for _ in 0..18 {
        fall.step(Default::default()).unwrap();
        glide
            .step(AdventureInput {
                glide: true,
                ..Default::default()
            })
            .unwrap();
    }
    assert!(
        glide.view().y_mm > fall.view().y_mm,
        "glide {} should descend slower than free fall {}",
        glide.view().y_mm,
        fall.view().y_mm
    );

    // 3. Swimming across Deep End pool surface produces balanced crossings and no floor clip.
    let mut swim = Adventure::new();
    let mut water_events = Vec::new();
    for _ in 0..42 {
        water_events.extend(
            swim.step(AdventureInput {
                side: 1,
                forward: 1,
                ..Default::default()
            })
            .unwrap(),
        );
    }
    assert!(swim.view().swimming);
    for _ in 0..20 {
        water_events.extend(
            swim.step(AdventureInput {
                dive: true,
                ..Default::default()
            })
            .unwrap(),
        );
    }
    assert!(swim.view().submerged);
    for _ in 0..25 {
        water_events.extend(
            swim.step(AdventureInput {
                jump: true,
                ..Default::default()
            })
            .unwrap(),
        );
    }
    assert!(!swim.view().submerged);
    for _ in 0..20 {
        water_events.extend(
            swim.step(AdventureInput {
                side: -1,
                ..Default::default()
            })
            .unwrap(),
        );
    }
    assert!(!swim.view().swimming && swim.view().y_mm >= 0);
    for kind in ["enter-water", "submerge", "surface", "leave-water"] {
        assert_eq!(
            water_events.iter().filter(|e| e.kind == kind).count(),
            1,
            "expected exactly one {kind}"
        );
    }

    // 4. Dream Lab gravity flip reaches ceiling y=3200 cleanly and returns to floor on second flip.
    let inputs = parse_adventure_input(SCRIPT).unwrap();
    let mut lab = Adventure::new();
    replay_adventure(&mut lab, &inputs[..244]).unwrap();
    assert_eq!(lab.view().area, "dream-lab");
    let mut flipped = false;
    for step_idx in 0..80 {
        let cmd = if step_idx == 0 {
            inputs[244]
        } else {
            AdventureInput::default()
        };
        let evs = lab.step(cmd).unwrap();
        if evs.iter().any(|e| e.kind == "gravity") {
            flipped = true;
        }
        if lab.view().upside_down && lab.view().y_mm == 3200 {
            break;
        }
    }
    assert!(flipped && lab.view().upside_down && lab.view().y_mm == 3200);
    let jump_events = lab
        .step(AdventureInput {
            jump: true,
            ..Default::default()
        })
        .unwrap();
    assert!(jump_events.iter().any(|e| e.kind == "jump"));
    assert!(lab.view().y_mm < 3200);

    // 5. Slow (15 fps) vs fast (144 fps) vs stall stepping yield identical world checkpoint and events.
    let reference = inputs.clone();
    let mut baseline = Adventure::new();
    let base_events = replay_adventure(&mut baseline, &reference).unwrap();
    let base_ck = baseline.checkpoint();
    for fps in [15u64, 30, 144] {
        let mut world = Adventure::new();
        let mut evs = Vec::new();
        let mut tick = 0usize;
        let mut acc_num = 0u64;
        while tick < reference.len() {
            acc_num += 60;
            let steps = (acc_num / fps) as usize;
            acc_num %= fps;
            for _ in 0..steps.min(reference.len() - tick) {
                evs.extend(world.step(reference[tick]).unwrap());
                tick += 1;
            }
        }
        assert_eq!(world.checkpoint(), base_ck, "fps {fps} diverged");
        assert_eq!(evs, base_events, "fps {fps} events diverged");
    }
}
