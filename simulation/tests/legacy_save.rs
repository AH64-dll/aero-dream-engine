//! The old bytes and expected events were emitted by actual build cda9dd5, using ordinary input.
use aero_simulation::{
    adventure::{parse_adventure_input, replay_adventure, Adventure, AdventureEvent},
    migration::import_standalone_v2,
};
const ALL: &str = include_str!("../../fixtures/gameplay/adventure/scripted-normal.csv");
const EVENTS: &str = include_str!("../../fixtures/gameplay/migration-v2/events.ndjson");
#[test]
fn prior_engine_checkpoints_preserve_future_actions_and_earned_progress() {
    let keys = parse_adventure_input(ALL).unwrap();
    let oracle: Vec<AdventureEvent> = EVENTS
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    for (cut, save) in [
        (
            0,
            &include_bytes!("../../fixtures/gameplay/migration-v2/0.json")[..],
        ),
        (
            660,
            &include_bytes!("../../fixtures/gameplay/migration-v2/660.json")[..],
        ),
        (
            1250,
            &include_bytes!("../../fixtures/gameplay/migration-v2/1250.json")[..],
        ),
        (
            1331,
            &include_bytes!("../../fixtures/gameplay/migration-v2/1331.json")[..],
        ),
    ] {
        assert!(Adventure::restore(save).is_err());
        let mut a = import_standalone_v2(save).unwrap();
        assert_eq!(a.view().tick, cut as u64);
        if cut == 660 {
            assert_eq!(a.presentation_phase().0, Some(1));
            assert!(a.view().open);
            assert_eq!(a.view().boss_hp, 30);
        }
        let migrated = a.checkpoint();
        a = Adventure::restore(&migrated).unwrap();
        let suffix = replay_adventure(&mut a, &keys[cut..]).unwrap();
        let expected: Vec<_> = oracle
            .iter()
            .filter(|e| e.tick > cut as u64)
            .cloned()
            .collect();
        assert_eq!(suffix, expected, "after prior save t{cut}");
        assert_eq!(a.view().area, "broken-sky");
        assert_eq!(a.view().stamps, 1);
    }
}
#[test]
fn unsupported_prior_presentations_and_foreign_schemas_explicitly_refuse() {
    let during = include_bytes!("../../fixtures/gameplay/migration-v2/170.json");
    assert_eq!(
        import_standalone_v2(during).unwrap_err(),
        "legacy-effect-unrecorded"
    );
    let fresh = include_str!("../../fixtures/gameplay/migration-v2/0.json");
    for s in [
        fresh.replace("\"schema\":2", "\"schema\":42"),
        fresh.replace("\"hp\":3", "\"hp\":12"),
        fresh.replace("\"area\":0", "\"rooms\":0"),
        fresh.replace("\"recovery\":18", "\"missing\":18"),
    ] {
        assert!(import_standalone_v2(s.as_bytes()).is_err());
    }
}
