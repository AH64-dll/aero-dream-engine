//! Combat-feedback regression controls. No HP, pose, inventory or stage setters.
use aero_simulation::adventure::{
    parse_adventure_input, Adventure, AdventureEvent, AdventureInput as I,
};
const ROUTE: &str = include_str!("../../fixtures/gameplay/adventure/scripted-normal.csv");
fn run(a: &mut Adventure, i: I, n: usize) -> Vec<AdventureEvent> {
    (0..n).flat_map(|_| a.step(i).unwrap()).collect()
}
fn to_tick(tick: usize) -> Adventure {
    let mut a = Adventure::new();
    for i in parse_adventure_input(ROUTE).unwrap().into_iter().take(tick) {
        a.step(i).unwrap();
    }
    a
}
#[test]
fn down_cancels_transient_actions_and_allows_late_save_with_pinned_retry() {
    let mut a = to_tick(527);
    let mut rules = a.active_rules().1.clone();
    rules.retry_delay_ticks = 60;
    a.commit_rules(1, rules).unwrap();
    let w = I {
        forward: 1,
        ..I::default()
    };
    // Tune only one toy. Travel to take deliberate in-range slam contacts.
    run(&mut a, w, 16);
    assert_eq!(
        run(
            &mut a,
            I {
                tune: true,
                ..I::default()
            },
            1
        )[0]
        .kind,
        "unmade"
    );
    run(&mut a, w, 25);
    assert_eq!(a.view().z_mm, -4100);
    run(
        &mut a,
        I {
            swap: true,
            ..I::default()
        },
        1,
    );
    run(&mut a, I::default(), 222);
    assert_eq!(a.view().tick, 792);
    assert_eq!(a.view().hp, 1);
    assert!(run(
        &mut a,
        I {
            attack: true,
            ..I::default()
        },
        1
    )
    .iter()
    .any(|e| e.kind == "swing"));
    let downs = run(&mut a, I::default(), 4);
    assert_eq!(a.view().tick, 797);
    assert_eq!(a.view().hp, 0);
    assert_eq!(downs.iter().filter(|e| e.kind == "down").count(), 1);
    run(&mut a, I::default(), 55);
    // Both the authored swing recovery and the partial toy expiry have elapsed.
    let frozen = a.checkpoint();
    let mut b = Adventure::restore(&frozen).expect("ordinary down-wait save must restore");
    assert_eq!(b.checkpoint(), frozen);
    assert_eq!(b.presentation_phase().0, None);
    assert_eq!(b.view().toy_mask, 0);
    let entry = b.view();
    let retry = I {
        retry: true,
        ..I::default()
    };
    assert!(b.step(retry).unwrap().is_empty());
    let mut newer = b.active_rules().1.clone();
    newer.retry_delay_ticks = 0;
    b.commit_rules(2, newer).unwrap();
    // Retry and movement before the pinned deadline neither move nor re-arm the timer.
    assert!(b
        .step(I {
            retry: true,
            forward: 1,
            attack: true,
            ..I::default()
        })
        .unwrap()
        .is_empty());
    assert_eq!(
        (b.view().x_mm, b.view().z_mm, b.view().facing),
        (entry.x_mm, entry.z_mm, entry.facing)
    );
    let pending = b.checkpoint();
    let mut restored = Adventure::restore(&pending).expect("pending retry remains valid");
    let br = run(&mut b, I::default(), 60);
    let rr = run(&mut restored, I::default(), 60);
    assert_eq!(br, rr);
    assert_eq!(
        br.iter()
            .filter(|e| e.kind == "retry")
            .map(|e| e.tick)
            .collect::<Vec<_>>(),
        vec![entry.tick + 61]
    );
    assert_eq!(b.view().hp, 3);
    assert_eq!(b.view().boss_hp, 30);
    assert!(b.view().drain_completed);
    assert_eq!(b.checkpoint(), restored.checkpoint());
}
#[test]
fn a_dead_heart_cannot_block_a_followup_strike() {
    let mut a = to_tick(1093);
    assert_eq!(a.view().boss_hp, 0);
    let start = a.view();
    run(&mut a, I::default(), 21);
    let mut e = run(
        &mut a,
        I {
            attack: true,
            ..I::default()
        },
        1,
    );
    e.extend(run(&mut a, I::default(), 19));
    assert!(
        e.iter()
            .all(|e| !matches!(e.kind.as_str(), "guard" | "hit" | "defeated")),
        "ghost contact {e:?}"
    );
    assert_eq!(
        (start.x_mm, start.z_mm, start.facing),
        (a.view().x_mm, a.view().z_mm, a.view().facing)
    );
}
#[test]
fn gravity_reversal_above_a_reformed_desk_lands_and_can_walk_off() {
    let mut a = to_tick(245);
    run(&mut a, I::default(), 45);
    assert_eq!(a.view().y_mm, 3200);
    let mut r = a.active_rules().1.clone();
    r.flip_delay_ticks = 40;
    a.commit_rules(1, r).unwrap();
    assert!(a
        .step(I {
            interact: true,
            ..I::default()
        })
        .unwrap()
        .iter()
        .any(|e| e.kind == "gather"));
    run(
        &mut a,
        I {
            side: -1,
            ..I::default()
        },
        20,
    );
    assert_eq!((a.view().x_mm, a.view().z_mm), (0, -2600));
    run(&mut a, I::default(), 65);
    let supported = a.view();
    assert_eq!(
        supported.y_mm, 1300,
        "fall must stop on desk's collision top"
    );
    assert!(supported.grounded);
    let mut restore = Adventure::restore(&a.checkpoint()).unwrap();
    run(
        &mut restore,
        I {
            forward: 1,
            ..I::default()
        },
        5,
    );
    run(&mut restore, I::default(), 40);
    assert_eq!(
        restore.view().z_mm,
        -3100,
        "walk must not be trapped in furniture"
    );
    assert_eq!(restore.view().y_mm, 0);
    assert!(restore.view().grounded);
}

#[test]
fn reward_and_partial_timer_are_tied_to_authoritative_arcade_progress() {
    let mut a = to_tick(1179);
    assert_eq!(a.view().area, "arcade");
    let ok = a.checkpoint();
    assert_eq!(Adventure::restore(&ok).unwrap().checkpoint(), ok);
    let mut bad: serde_json::Value = serde_json::from_slice(&ok).unwrap();
    bad["stamp"] = true.into();
    assert!(Adventure::restore(&serde_json::to_vec(&bad).unwrap()).is_err());
    bad["stamp"] = false.into();
    bad["light_until"] = serde_json::Value::Null;
    assert!(Adventure::restore(&serde_json::to_vec(&bad).unwrap()).is_err());
    let tape = parse_adventure_input(ROUTE).unwrap();
    let mut earned = 0;
    for &i in &tape[1179..] {
        earned += a
            .step(i)
            .unwrap()
            .into_iter()
            .filter(|e| e.kind == "stamp")
            .count();
    }
    assert_eq!(earned, 1);
    let mut a = Adventure::restore(&a.checkpoint()).unwrap();
    assert_eq!(a.view().stamps, 1);
    assert!(run(
        &mut a,
        I {
            interact: true,
            ..I::default()
        },
        12
    )
    .iter()
    .all(|e| e.kind != "stamp"));
    assert_eq!(a.view().stamps, 1);
}

#[test]
fn every_canonical_game_checkpoint_round_trips_with_identical_following_input() {
    let mut continuous = Adventure::new();
    let tape = parse_adventure_input(ROUTE).unwrap();
    for (i, input) in tape.into_iter().enumerate() {
        let before = continuous.checkpoint();
        let mut reloaded = Adventure::restore(&before).unwrap_or_else(|e| panic!("tick {i}: {e}"));
        assert_eq!(before, reloaded.checkpoint());
        assert_eq!(
            continuous.step(input).unwrap(),
            reloaded.step(input).unwrap()
        );
        assert_eq!(continuous.checkpoint(), reloaded.checkpoint());
    }
    assert_eq!(continuous.view().tick, 1331);
    assert_eq!(continuous.view().stamps, 1);
}
