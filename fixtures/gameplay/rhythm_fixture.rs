// Independent test driver for the fixture functions, rather than a variable-delta solver.
// Include as a standalone rust test from the package until G1 promotion is approved.
use aero_simulation::*;
fn script(t: u64) -> Input {
    let mut i = Input::default();
    if (1..=20).contains(&t) {
        i.side = 1
    }
    if (21..=50).contains(&t) {
        i.forward = 1
    }
    if t == 51 {
        i.interact = true
    }
    if [52, 62, 77, 115].contains(&t) {
        i.attack = true
    }
    i
}
fn run(fps: u64, hitch: bool) -> (Vec<(u64, Event)>, Vec<u8>, usize) {
    let mut w = World::fixture();
    let mut out = Vec::new();
    let mut sampled = 0;
    let mut tick = 0;
    for frame in 1..=3 * fps {
        // Four missed render slots in the middle. Simulation debt is retained; a later frame
        // performs the unexecuted ticks in order. This exercises D, NOT the renderer loop.
        if hitch && (fps..fps + 4).contains(&frame) {
            continue;
        }
        while tick < frame * 60 / fps {
            tick += 1;
            for e in w.step(script(tick)).unwrap() {
                out.push((tick, e))
            }
        }
        sampled += 1;
        std::hint::black_box(w.view());
    }
    (out, w.checkpoint(), sampled)
}
#[test]
fn same_three_stage_trace_across_30_60_144_and_no_present_ticks() {
    let (a, b, _) = run(60, false);
    for hz in [30, 60, 144] {
        for dropped in [false, true] {
            let (c, d, n) = run(hz, dropped);
            assert_eq!(a, c);
            assert_eq!(b, d);
            assert_eq!(n, hz as usize * 3 - if dropped { 4 } else { 0 })
        }
    }
    let hits: Vec<_> = a
        .iter()
        .filter_map(|(t, e)| {
            if let Event::Hit {
                index,
                swing,
                damage,
                ..
            } = e
            {
                Some((*t, *index, *swing, *damage))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert_eq!(
        hits.iter().map(|(_, i, _, _)| *i).collect::<Vec<_>>(),
        vec![0, 1, 2, 0]
    );
    assert!(hits.windows(2).all(|v| v[0].0 < v[1].0 && v[0].2 < v[1].2));
    assert_eq!(World::restore(&b).unwrap().view().target_hp, 23)
}
#[test]
fn authored_hit_window_checks_both_edges_and_before_we_get_in_range() {
    // Face -Z, put player x=2m, z=-2.6. Target is 1.3m away. Two 0.1m forward ticks
    // cross the inclusive 1.1m range. Delay those ticks so contact is on each edge.
    for (enter, expected) in [
        (4, Some(5)),
        (5, Some(5)),
        (7, Some(7)),
        (8, None),
        (9, None),
    ] {
        let mut w = World::fixture();
        for _ in 0..20 {
            w.step(Input {
                side: 1,
                ..Default::default()
            })
            .unwrap();
        }
        for _ in 0..26 {
            w.step(Input {
                forward: 1,
                ..Default::default()
            })
            .unwrap();
        }
        let mut seen = Vec::new();
        for t in 0..25 {
            let i = Input {
                attack: t == 0,
                forward: if t == enter - 1 || t == enter { 1 } else { 0 },
                ..Default::default()
            };
            for e in w.step(i).unwrap() {
                if matches!(e, Event::Hit { .. }) {
                    seen.push(t)
                }
            }
        }
        assert_eq!(
            seen,
            expected.into_iter().collect::<Vec<_>>(),
            "entry {enter}"
        );
    }
}
