//! Three predeclared edits exercised on the real authoritative adventure via ordinary controls.
//! These are fixed engineering controls, not autonomous discovery or agent-productivity trials.
use aero_app::adventure::ROUTE;
use aero_simulation::adventure::{
    parse_adventure_input, Adventure, AdventureInput as I, AdventureRules,
};
fn input() -> Vec<I> {
    parse_adventure_input(ROUTE).unwrap()
}
fn until(n: usize) -> Adventure {
    let mut a = Adventure::new();
    for i in input()[..n].iter() {
        a.step(*i).unwrap();
    }
    a
}
fn edit(a: &mut Adventure, f: impl Fn(&mut AdventureRules)) {
    let (rev, r) = a.active_rules();
    let mut r = r.clone();
    f(&mut r);
    a.commit_rules(rev, r).unwrap();
}
#[test]
fn de4_delayed_exit_saves_once_and_releases_normal_controls() {
    let mut normal = until(136);
    let mut changed = until(136);
    let use_key = I {
        interact: true,
        ..Default::default()
    };
    assert!(normal
        .step(use_key)
        .unwrap()
        .iter()
        .any(|e| e.kind == "enter" && e.tick == 137));
    edit(&mut changed, |r| r.exit_fade_ticks += 12);
    let start = changed.step(use_key).unwrap();
    assert!(start.iter().any(|e| e.kind == "fade" && e.value == 12));
    let mut count = 0;
    for t in 138..=149 {
        if t == 143 {
            changed = Adventure::restore(&changed.checkpoint()).unwrap();
        }
        let ev = changed
            .step(I {
                forward: 1,
                ..use_key
            })
            .unwrap();
        if t < 149 {
            assert!(!changed.view().drain_completed);
            assert!(ev.is_empty());
        }
        for x in ev {
            if x.kind == "enter" {
                assert_eq!(x.subject, "dream-lab");
                assert_eq!(x.tick, 149);
                count += 1;
            }
        }
    }
    assert_eq!(count, 1);
    assert!(changed.view().drain_completed);
    let z = changed.view().z_mm;
    assert!(changed
        .step(I {
            forward: 1,
            ..Default::default()
        })
        .unwrap()
        .iter()
        .all(|e| e.kind != "enter"));
    assert_ne!(changed.view().z_mm, z);
    assert!(
        Adventure::restore(&changed.checkpoint())
            .unwrap()
            .view()
            .drain_completed
    );
    println!("DE4 137 -> 149 (12 ticks), 1 persisted quest and controls restored; duplicate interaction ignored; mid-fade restore passed");
}
#[test]
fn dl4_new_effect_seed_restores_phase_and_exact_authority() {
    let mut changed = until(152);
    let mut reference = until(152);
    edit(&mut changed, |r| r.effect_seed += 1);
    let moves = input();
    for i in &moves[152..161] {
        changed.step(*i).unwrap();
        reference.step(*i).unwrap();
    }
    assert_eq!(changed.view().scatter_age_ticks, Some(8));
    assert_eq!(
        changed.view().scatter_seed,
        reference.view().scatter_seed + 1
    );
    let start = changed.checkpoint();
    assert_ne!(
        aero_content::k2::sha256(&start),
        aero_content::k2::sha256(&reference.checkpoint())
    );
    let mut restored = Adventure::restore(&start).unwrap();
    for i in &moves[161..245] {
        assert_eq!(changed.step(*i).unwrap(), restored.step(*i).unwrap());
        assert_eq!(
            changed.view().scatter_age_ticks,
            restored.view().scatter_age_ticks
        );
        assert_eq!(changed.checkpoint(), restored.checkpoint());
    }
    println!("DL4 checkpoint age=8, changed seed diverged from control; 84 exact post-restore states and effect phases matched");
}
#[test]
fn lu4_real_defeat_delayed_retry_one_win_one_saved_stamp() {
    let moves = input();
    let mut a = Adventure::new();
    for x in &moves {
        a.step(*x).unwrap();
        if a.view().area == "lullaby" {
            break;
        }
    }
    let enter = a.view().tick as usize;
    edit(&mut a, |r| r.retry_delay_ticks += 9);
    for _ in 0..45 {
        a.step(I {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    let mut n = 0;
    for _ in 0..500 {
        for e in a.step(Default::default()).unwrap() {
            if e.kind == "hurt" {
                n += 1;
            }
        }
        if a.view().hp == 0 {
            break;
        }
    }
    assert_eq!(a.view().hp, 0);
    assert_eq!(n, 3);
    let raw = a.checkpoint();
    let mut invalid: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    invalid["dead"] = false.into();
    assert!(Adventure::restore(&serde_json::to_vec(&invalid).unwrap()).is_err());
    let mut default_wait = Adventure::restore(&raw).unwrap();
    edit(&mut default_wait, |r| r.retry_delay_ticks = 0);
    let key = I {
        retry: true,
        ..Default::default()
    };
    let base = default_wait
        .step(key)
        .unwrap()
        .into_iter()
        .find(|e| e.kind == "retry")
        .unwrap()
        .tick;
    let mut a = Adventure::restore(&raw).unwrap();
    let mut retried = 0;
    for j in 0..=9 {
        if j == 4 {
            a = Adventure::restore(&a.checkpoint()).unwrap();
        }
        for e in a.step(key).unwrap() {
            if e.kind == "retry" {
                assert_eq!(e.tick, base + 9);
                retried += 1;
            }
        }
        if j < 9 {
            assert_eq!(a.view().hp, 0);
        }
    }
    assert_eq!(retried, 1);
    assert_eq!(a.view().hp, 3);
    let mut wins = 0;
    let mut stamps = 0;
    for i in &moves[enter..] {
        for e in a.step(*i).unwrap() {
            if e.kind == "defeated" && e.subject == "lullaby-heart" {
                wins += 1;
            }
            if e.kind == "stamp" {
                stamps += 1;
            }
        }
    }
    assert_eq!((wins, stamps), (1, 1));
    assert_eq!(a.view().boss_hp, 0);
    assert_eq!(
        Adventure::restore(&a.checkpoint()).unwrap().view().stamps,
        1
    );
    println!("LU4 three genuine hits, normal defeat and saved delay +9, one subsequent legitimate boss victory and one persisted stamp; inconsistent defeat refused");
}
