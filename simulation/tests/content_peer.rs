//! D independently consumes B's public API via real game steps, not scoring internals.
use aero_content::{
    overlay::{Edit, Workspace},
    scene_profile::Profile,
    Manifest, LOBBY,
};
use aero_simulation::{
    adventure::{parse_adventure_input, Adventure},
    Event, Input, World,
};

#[test]
fn rejected_group_preserves_content_digest_authority_and_future_gameplay() {
    let mut content = Workspace::new(Manifest::parse(LOBBY).unwrap()).unwrap();
    let mut room = World::from_manifest(content.active()).unwrap();
    for _ in 0..20 {
        room.step(Input {
            side: 1,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..30 {
        room.step(Input {
            forward: 1,
            ..Default::default()
        })
        .unwrap();
    }
    let digest = content.digest().to_owned();
    let before = room.checkpoint();
    let bad = content
        .stage(
            1,
            &digest,
            &[
                Edit::fog_milli(100),
                Edit::new("ren.combo.a", "clip", "missing.clip"),
            ],
        )
        .unwrap_err();
    assert_eq!(
        (bad.code, bad.id.as_str(), bad.field.as_str()),
        ("missing-dependency", "ren.combo.a", "clip")
    );
    assert!(bad.detail.contains("missing.clip"));
    assert_eq!(bad.source.as_deref(), Some("src/lobby.aero"));
    assert_eq!(digest, content.digest());
    assert_eq!(content.revision(), 1);
    assert_eq!(room.checkpoint(), before);
    let attack = Input {
        attack: true,
        ..Default::default()
    };
    room.step(attack).unwrap();
    let good = content
        .stage(1, &digest, &[Edit::fog_milli(100), Edit::start_ticks(7)])
        .unwrap();
    room.update_rules_from_manifest(1, good.manifest()).unwrap();
    assert_eq!(content.apply(&good).unwrap(), 2);
    assert!(content.apply(&good).is_err());
    assert_eq!(room.view().pinned_revision, Some(1));
    let track = |w: &mut World| {
        (1..=24)
            .filter(|_| {
                w.step(Input::default())
                    .unwrap()
                    .iter()
                    .any(|e| matches!(e, Event::Hit { .. }))
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(track(&mut room), [5]);
    room.step(attack).unwrap();
    assert_eq!(track(&mut room), [7]);
    let h = content.rollback(2).unwrap();
    assert_eq!(h, 3);
    assert_eq!(content.digest(), digest);
    room.update_rules_from_manifest(2, content.active())
        .unwrap();
    room.step(attack).unwrap();
    assert_eq!(track(&mut room), [5]);
}
#[test]
fn invalid_scene_group_preserves_original_drain_and_reachable_exit() {
    let base = Profile::default();
    let mut game = Adventure::new();
    game.apply_scene_profile(&base).unwrap();
    let before = game.checkpoint();
    let bad = base
        .stage(&[
            ("use_radius_mm", "850"),
            ("drain_target", "aero:missing:drain"),
        ])
        .unwrap_err();
    assert_eq!(
        (bad.code, bad.field.as_str(), bad.source.as_deref()),
        (
            "missing-reference",
            "drain_target",
            Some("fixtures/content/src/scene-profile.json")
        )
    );
    assert_eq!(base.drain_target(), "drain");
    assert_eq!(game.active_rules().1.use_radius_mm, 700);
    assert_eq!(before, game.checkpoint());
    let controls = parse_adventure_input(include_str!(
        "../../fixtures/gameplay/adventure/scripted-normal.csv"
    ))
    .unwrap();
    let mut enters = Vec::new();
    for i in controls {
        game.step(i).unwrap();
        if game.view().area == "dream-lab" {
            enters.push(game.view().tick);
            break;
        }
    }
    assert_eq!(enters, [137]);
}
#[test]
fn author_visible_geometry_marks_do_not_change_physics_domain() {
    let base = Profile::default();
    let edit = base
        .stage(&[("street_cutoff_m", "2"), ("broken_chair", "true")])
        .unwrap();
    let site = base
        .decor("neighborhood")
        .into_iter()
        .find(|s| s.id == "street-hours")
        .unwrap();
    let eye = [0., 1.55, 0.];
    assert!(base.draws("neighborhood", site.id, site.center, eye));
    assert!(!edit.draws("neighborhood", site.id, site.center, eye));
    assert!(edit.draws("neighborhood", site.id, site.center, site.center));
    assert!(!base
        .decor("broken-sky")
        .iter()
        .any(|s| s.id == "bs-chair-back"));
    assert!(edit
        .decor("broken-sky")
        .iter()
        .any(|s| s.id == "bs-chair-back"));
    let mut a = Adventure::new();
    a.apply_scene_profile(&base).unwrap();
    let mut b = Adventure::new();
    b.apply_scene_profile(&edit).unwrap();
    assert_eq!(a.checkpoint(), b.checkpoint());
}
