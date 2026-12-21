// Seat A independently exercises E's local protocol, using bound identities and actual Rust crate.
use aero_dev::{Action, Envelope, Op, Reply, Role, Sandbox, Session};
fn m(id: u64, session: u64, op: Op) -> Envelope {
    Envelope {
        protocol: 1,
        id,
        session,
        op,
        claimed: None,
    }
}
#[test]
fn authority_and_retained_state() {
    let mut w = Sandbox::default();
    let mut p = Session::attach(3, Role::Player);
    let mut a = Session::attach(4, Role::Author);
    assert_eq!(
        p.handle(
            &mut w,
            m(
                1,
                3,
                Op::Input {
                    action: Action::Right,
                    down: true
                }
            )
        ),
        Ok(Reply::Intent)
    );
    assert_eq!(p.held().count(), 1);
    assert_eq!(p.handle(&mut w, m(2, 3, Op::Audit)), Err("forbidden"));
    assert_eq!(p.handle(&mut w, m(2, 4, Op::Observe)), Err("wrong-session"));
    assert_eq!(w.revision, 1);
    p.focused(false);
    assert_eq!(p.held().count(), 0);
    let mut m1 = m(
        5,
        4,
        Op::Discover {
            topic: "fog".into(),
            cursor: 0,
            limit: 1,
        },
    );
    let ok = a.handle(&mut w, m1.clone());
    assert!(matches!(ok, Ok(Reply::Page(_))));
    assert_eq!(a.handle(&mut w, m1.clone()), ok);
    m1.op = Op::Observe;
    assert_eq!(a.handle(&mut w, m1), Err("forbidden"));
    let mut m2 = m(6, 4, Op::Inspect("lobby.fog/density".into()));
    m2.protocol = 2;
    assert_eq!(a.handle(&mut w, m2), Err("unsupported-version"));
    assert_eq!(w.revision, 1);
}
