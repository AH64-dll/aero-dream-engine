use aero_content::{
    overlay::{Edit, Workspace},
    Manifest, LOBBY,
};
#[test]
fn atomic_rollback_promotion_and_conflict() {
    let mut w = Workspace::new(Manifest::parse(LOBBY).unwrap()).unwrap();
    let seed = w.digest().to_owned();
    let a = w
        .stage(1, &seed, &[Edit::fog_milli(55), Edit::start_ticks(4)])
        .unwrap();
    let b = w.stage(1, &seed, &[Edit::start_ticks(2)]).unwrap();
    assert_eq!(a.diff().len(), 2);
    assert_eq!(w.digest(), seed);
    assert_eq!(w.apply(&a).unwrap(), 2);
    assert_eq!(w.apply(&b).unwrap_err().code, "conflict");
    assert_eq!(w.authored_digest(), seed);
    let next = w.digest().to_owned();
    assert_eq!(w.rollback(2).unwrap(), 3);
    assert_eq!(w.digest(), seed);
    assert_eq!(w.apply(&a).unwrap_err().code, "conflict");
    assert_eq!(w.rollback(3).unwrap_err().code, "no-checkpoint");
    let a = w
        .stage(3, &seed, &[Edit::fog_milli(55), Edit::start_ticks(4)])
        .unwrap();
    w.apply(&a).unwrap();
    assert_eq!(w.promote(3, &seed).unwrap_err().code, "conflict");
    let src = w.promote(4, &seed).unwrap();
    let restored = Workspace::new(Manifest::parse(&src).unwrap()).unwrap();
    assert_eq!(restored.digest(), next);
    assert_eq!(
        restored
            .active()
            .get("ren.combo.a")
            .unwrap()
            .ticks("start")
            .unwrap(),
        4
    );
}
#[test]
fn late_failure_never_leaks_early_field_and_can_recover() {
    let mut w = Workspace::new(Manifest::parse(LOBBY).unwrap()).unwrap();
    let seed = w.digest().to_owned();
    let invalid = w
        .stage(
            1,
            &seed,
            &[
                Edit::fog_milli(90),
                Edit::new("ren.combo.a", "clip", "no.such.clip"),
            ],
        )
        .unwrap_err();
    assert_eq!(invalid.code, "missing-dependency");
    assert_eq!(invalid.field, "clip");
    assert!(invalid.detail.contains("no.such.clip"));
    assert_eq!(invalid.source.as_deref(), Some("src/lobby.aero"));
    for edits in [
        vec![Edit::fog_milli(1001)],
        vec![Edit::start_ticks(8)],
        vec![Edit::start_ticks(2), Edit::start_ticks(3)],
        vec![Edit::new("lobby.fog", "density", "0.5;density=0.4")],
    ] {
        assert!(w.stage(1, &seed, &edits).is_err());
    }
    assert_eq!(w.digest(), seed);
    assert_eq!(
        w.active()
            .get("lobby.fog")
            .unwrap()
            .float("density")
            .unwrap(),
        0.04
    );
    let ok = w
        .stage(
            1,
            &seed,
            &[Edit::new("lobby.valve", "material", "lobby.green")],
        )
        .unwrap();
    assert!(ok
        .manifest()
        .get("lobby.valve")
        .unwrap()
        .deps
        .contains("lobby.green"));
    assert!(!ok
        .manifest()
        .get("lobby.valve")
        .unwrap()
        .deps
        .contains("lobby.coral"));
    assert!(w.apply(&ok).is_ok());
}
