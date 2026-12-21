use aero_simulation::*;
const INPUTS: &str = include_str!("../../fixtures/gameplay/mask-timing.csv");
#[test]
fn all_384_authorized_vectors() {
    let mut counts = [0, 0];
    for line in INPUTS.lines().skip(1) {
        let r: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        let mut out = [0];
        apply_batch(
            r[0],
            &[RuleInput {
                mask: r[1],
                tick: r[2],
                closing: r[3],
                hp: r[4],
                damage: r[5],
            }],
            &mut out,
        )
        .unwrap();
        let expected = match (r[0], r[1], r[2], r[5]) {
            (_, 31, 9, 1) => 29,
            (1, 31, 9, 2) => 28,
            (2, 31, 9, 2) => 27,
            _ => 30,
        };
        assert_eq!(out[0], expected, "{line}");
        counts[r[0] as usize - 1] += 1
    }
    assert_eq!(counts, [192, 192])
}
#[test]
fn malformed_batches_are_atomic() {
    let a = RuleInput {
        mask: 31,
        tick: 9,
        closing: 10,
        hp: 1,
        damage: 2,
    };
    let mut old = [99, 88];
    assert_eq!(
        apply_batch(2, &[a, RuleInput { mask: 32, ..a }], &mut old),
        Err(RuleError::Mask)
    );
    assert_eq!(old, [99, 88]);
    assert!(apply_batch(9, &[a], &mut old[..1]).is_err());
    let mut h = [20];
    apply_batch(2, &[a], &mut h).unwrap();
    assert_eq!(h, [0]);
}
fn id(swing: u64) -> HitId {
    HitId {
        actor_slot: 1,
        actor_generation: 1,
        swing,
        target_generation: 1,
    }
}
#[test]
fn historical_four_toys_no_opening_and_generation_dedup() {
    let mut g = Gate::fixture();
    assert!(g
        .tick(0, &[0, 1, 2, 4], Some((id(1), 3)), 4)
        .unwrap()
        .contains(&GateEvent::Held));
    assert_eq!((g.mask, g.hp), (23, 30));
    assert_eq!(
        g.tick(1, &[2], Some((id(2), 3)), 4).unwrap(),
        vec![GateEvent::Held]
    );
    let o = g.tick(2, &[3], Some((id(3), 3)), 4).unwrap();
    assert_eq!(
        o,
        vec![
            GateEvent::Unmade(3),
            GateEvent::Opened(6),
            GateEvent::Hit(27)
        ]
    );
    assert_eq!(
        g.tick(3, &[], Some((id(3), 3)), 1).unwrap(),
        vec![GateEvent::Duplicate]
    );
    assert_eq!(g.closes, Some(6));
    let shifted = HitId {
        actor_generation: 2,
        ..id(3)
    };
    assert!(g
        .tick(4, &[], Some((shifted, 3)), 1)
        .unwrap()
        .contains(&GateEvent::Hit(24)));
    assert!(g
        .tick(5, &[], Some((id(4), 3)), 1)
        .unwrap()
        .contains(&GateEvent::Hit(21)));
    assert_eq!(
        g.tick(6, &[], Some((id(5), 3)), 1).unwrap(),
        vec![GateEvent::Closed, GateEvent::Held]
    );
    let prior = g.clone();
    assert!(g.tick(8, &[7], None, 0).is_err());
    assert_eq!(g, prior);
}
fn input(x: i8, z: i8) -> Input {
    Input {
        side: x,
        forward: z,
        ..Input::default()
    }
}
fn at_valve() -> World {
    let mut w = World::fixture();
    for _ in 0..20 {
        w.step(input(1, 0)).unwrap();
    }
    for _ in 0..30 {
        w.step(input(0, 1)).unwrap();
    }
    w
}
#[test]
fn ordinary_wall_and_range() {
    let mut w = World::fixture();
    assert_eq!(
        w.step(Input {
            interact: true,
            ..Input::default()
        })
        .unwrap(),
        vec![Event::InteractRejected]
    );
    let mut contacts = 0;
    for _ in 0..40 {
        contacts += usize::from(w.step(input(0, 1)).unwrap().contains(&Event::Blocked))
    }
    assert_eq!(w.view().z_mm, -1000);
    assert_eq!(contacts, 30);
    let mut u = at_valve();
    let i = Input {
        interact: true,
        ..Input::default()
    };
    assert!(u.step(i).unwrap().contains(&Event::Valve));
    assert!(u.step(i).unwrap().is_empty());
}
#[test]
fn ordinary_miss_interrupt_and_once_only() {
    let i = Input {
        attack: true,
        ..Input::default()
    };
    let mut w = World::fixture();
    let mut tr = w.step(i).unwrap();
    for _ in 0..30 {
        tr.extend(w.step(Input::default()).unwrap())
    }
    assert!(tr.iter().any(|e| matches!(e, Event::Miss { .. })));
    assert_eq!(w.view().target_hp, 30);
    let mut w = at_valve();
    w.step(i).unwrap();
    assert!(w
        .step(Input {
            interrupt: true,
            ..Input::default()
        })
        .unwrap()
        .contains(&Event::Interrupted));
    for _ in 0..30 {
        w.step(Input::default()).unwrap();
    }
    assert_eq!(w.view().target_hp, 30);
    let mut tr = w.step(i).unwrap();
    for _ in 0..30 {
        tr.extend(w.step(Input::default()).unwrap())
    }
    assert_eq!(
        tr.iter().filter(|e| matches!(e, Event::Hit { .. })).count(),
        1
    );
    assert_eq!(w.view().target_hp, 29)
}
#[test]
fn attack_revision_pin_and_restart_only_new_swing() {
    let mut w = at_valve();
    let i = Input {
        attack: true,
        ..Input::default()
    };
    w.step(i).unwrap();
    let updated = AUTHORED.replace("18,5,8", "18,8,10");
    w.change_rules(1, &updated).unwrap();
    assert_eq!(w.view().pinned_revision, Some(1));
    for t in 1..=23 {
        let e = w.step(Input::default()).unwrap();
        assert_eq!(e.iter().any(|x| matches!(x, Event::Hit { .. })), t == 5)
    }
    w.step(i).unwrap();
    assert_eq!(w.view().pinned_revision, Some(2));
    for t in 1..=23 {
        let e = w.step(Input::default()).unwrap();
        assert_eq!(e.iter().any(|x| matches!(x, Event::Hit { .. })), t == 8)
    }
    let prior = w.clone();
    assert!(w.change_rules(1, &updated).is_err());
    assert!(w
        .change_rules(2, &updated.replace("18,8,10", "18,18,10"))
        .is_err());
    assert_eq!(w, prior);
}
#[test]
fn missing_collision_refusal_and_replay() {
    assert_eq!(World::new(false), Err(Error::MissingCollision));
    let seq = [
        input(1, 0),
        input(0, 1),
        Input {
            turn: 1,
            dash: true,
            ..Input::default()
        },
        Input {
            attack: true,
            ..Input::default()
        },
    ];
    let mut w = World::fixture();
    for i in seq {
        w.step(i).unwrap();
    }
    let ck = w.clone();
    for _ in 0..100 {
        let mut replay = ck.clone();
        let mut base = w.clone();
        for i in seq {
            assert_eq!(replay.step(i), base.step(i))
        }
        assert_eq!(replay, base)
    }
}
#[test]
fn full_checkpoint_mid_action_and_negative_restore() {
    let mut w = at_valve();
    w.step(Input {
        attack: true,
        ..Input::default()
    })
    .unwrap();
    w.change_rules(1, &AUTHORED.replace("18,5,8", "18,6,9"))
        .unwrap();
    let bytes = w.checkpoint();
    let mut b = World::restore(&bytes).unwrap();
    assert_eq!(bytes, b.checkpoint());
    for _ in 0..100 {
        let i = Input::default();
        assert_eq!(w.step(i), b.step(i));
        assert_eq!(w.checkpoint(), b.checkpoint())
    }
    let s = String::from_utf8(bytes.clone()).unwrap();
    for bad in [
        s.replace("\"schema\":2", "\"schema\":9"),
        s.replace("\"index\":0", "\"index\":255"),
        s.replace("\"x\":2000", "\"x\":-2147483648"),
        s.replace("ren.clip.a", "ren.clip.zz"),
        s.replace("\"next\":1", "\"next\":99999"),
    ] {
        assert_ne!(s, bad);
        assert_eq!(
            World::restore(bad.as_bytes()),
            Err(Error::InvalidCheckpoint)
        )
    }
}
#[test]
fn actual_k2_transform_controls_contact_and_rejects_unsupported_rotation() {
    use aero_content::{Manifest, LOBBY};
    let moved = Manifest::parse(&LOBBY.replace("position=2,1,-3.9", "position=3,1,-4.4")).unwrap();
    let mut w = World::from_manifest(&moved).unwrap();
    for _ in 0..20 {
        w.step(Input {
            side: 1,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..30 {
        w.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    w.step(Input {
        attack: true,
        ..Default::default()
    })
    .unwrap();
    for _ in 0..30 {
        w.step(Input::default()).unwrap();
    }
    assert_eq!(w.view().target_hp, 30);
    let shifted =
        Manifest::parse(&LOBBY.replace("position=0,1,-1.5", "position=0,1,-2.5")).unwrap();
    let mut w = World::from_manifest(&shifted).unwrap();
    for _ in 0..40 {
        w.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    assert_eq!(w.view().z_mm, -2000);
    let spun = Manifest::parse(&LOBBY.replace(
        "position=0,1,-1.5;rotation=0,0,0,1",
        "position=0,1,-1.5;rotation=0,0.70710678,0,0.70710678",
    ))
    .unwrap();
    let mut w = World::from_manifest(&spun).unwrap();
    for _ in 0..40 {
        w.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    assert_eq!(w.view().z_mm, -600);
    let pitched = Manifest::parse(&LOBBY.replace(
        "position=0,1,-1.5;rotation=0,0,0,1",
        "position=0,1,-1.5;rotation=0.70710678,0,0,0.70710678",
    ))
    .unwrap();
    assert_eq!(
        World::from_manifest(&pitched),
        Err(Error::UnsupportedLayout)
    );
}
#[test]
fn live_rules_use_real_manifest_and_are_pinned() {
    let mut w = at_valve();
    let start = Input {
        attack: true,
        ..Default::default()
    };
    w.step(start).unwrap();
    let m = aero_content::Manifest::parse(
        &aero_content::LOBBY.replace("end=8;start=5", "end=10;start=8"),
    )
    .unwrap();
    w.update_rules_from_manifest(1, &m).unwrap();
    assert_eq!(w.view().pinned_revision, Some(1));
    let mut first = 0;
    for t in 1..23 {
        if w.step(Default::default())
            .unwrap()
            .iter()
            .any(|e| matches!(e, Event::Hit { .. }))
        {
            first = t
        }
    }
    assert_eq!(first, 5);
    w.step(start).unwrap();
    let mut next = 0;
    for t in 1..23 {
        if w.step(Default::default())
            .unwrap()
            .iter()
            .any(|e| matches!(e, Event::Hit { .. }))
        {
            next = t
        }
    }
    assert_eq!(next, 8);
    let prior = w.checkpoint();
    assert_eq!(
        w.update_rules_from_manifest(1, &m),
        Err(Error::StaleRevision)
    );
    assert_eq!(w.checkpoint(), prior);
}
#[test]
fn dash_attack_connects_only_through_ordinary_motion_and_respects_cooldown_and_focus() {
    let mut d = World::fixture();
    for _ in 0..20 {
        d.step(Input {
            side: 1,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..24 {
        d.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    let idle = d.clone();
    let mut miss = idle.clone();
    let mut focus = idle;
    let mut hits = Vec::new();
    let mut dashes = Vec::new();
    for t in 0..22 {
        let inp = Input {
            attack: t == 0,
            dash: t == 5 || t == 6 || t == 21,
            ..Default::default()
        };
        let ev = d.step(inp).unwrap();
        if ev.contains(&Event::Dash) {
            dashes.push(t)
        }
        if ev.iter().any(|e| matches!(e, Event::Hit { .. })) {
            hits.push(t)
        }
        miss.step(Input {
            attack: t == 0,
            ..Default::default()
        })
        .unwrap();
        focus
            .step(Input {
                unfocused: true,
                ..inp
            })
            .unwrap();
    }
    assert_eq!(dashes, [5, 21]);
    assert_eq!(hits, [5]);
    assert_eq!(d.view().target_hp, 29);
    assert_eq!(miss.view().target_hp, 30);
    assert_eq!(focus.view().z_mm, -2400);
    assert_eq!(focus.view().target_hp, 30);
}
#[test]
fn same_room_populations_use_shared_hits_without_changing_front_player() {
    use aero_simulation::crowd::OccupiedLobby;
    let mut controls = at_valve();
    let mut a = OccupiedLobby::new(controls.clone(), 1).unwrap();
    let mut b = OccupiedLobby::new(controls.clone(), 10).unwrap();
    for t in 0..240 {
        let i = Input {
            attack: t % 40 == 0,
            ..Default::default()
        };
        let want = controls.step(i).unwrap();
        assert_eq!(a.step(i).unwrap(), want);
        assert_eq!(b.step(i).unwrap(), want);
    }
    assert_eq!(a.pair_stops(), 0);
    assert!(b.pair_stops() > 0);
    assert!(b
        .patrols()
        .iter()
        .all(|p| p.travel_mm > 0 && p.z_mm > controls.view().z_mm));
    assert_eq!(b.player.checkpoint(), controls.checkpoint());
}
