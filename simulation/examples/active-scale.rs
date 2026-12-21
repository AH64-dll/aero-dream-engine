//! Predeclared wall-time characterization; never asserts end-user frame-rate or host health.
use aero_simulation::{
    adventure::{parse_adventure_input, Adventure},
    apply_batch, RuleInput,
};
use std::{hint::black_box, time::Instant};
fn main() {
    let frames = parse_adventure_input(include_str!(
        "../../fixtures/gameplay/adventure/scripted-normal.csv"
    ))
    .unwrap();
    let start = 600;
    let steps = 240;
    let mut seed = Adventure::new();
    for &i in &frames[..start] {
        seed.step(i).unwrap();
    }
    let mut want = seed.clone();
    for &i in &frames[start..start + steps] {
        want.step(i).unwrap();
    }
    let expected = want.checkpoint();
    println!("pair,category,width,steps,elapsed_ns,logical_bytes_per_final_world");
    for pair in 0..108 {
        let order = if pair % 2 == 0 { [1, 10] } else { [10, 1] };
        for width in order {
            let mut worlds = vec![seed.clone(); width];
            let t = Instant::now();
            for &input in &frames[start..start + steps] {
                for w in &mut worlds {
                    black_box(w.step(black_box(input)).unwrap());
                }
            }
            let ns = t.elapsed().as_nanos();
            for w in &worlds {
                assert_eq!(w.checkpoint(), expected)
            }
            if pair >= 8 {
                println!(
                    "{},adventure,{width},{steps},{ns},{}",
                    pair - 8,
                    expected.len()
                )
            }
            let n = width * 32;
            let v: Vec<_> = (0..n)
                .map(|k| RuleInput {
                    mask: (k % 32) as u32,
                    tick: 9,
                    closing: 10,
                    hp: 30,
                    damage: 2,
                })
                .collect();
            let mut o = vec![999; n];
            let t = Instant::now();
            for _ in 0..1000 {
                apply_batch(2, black_box(&v), black_box(&mut o)).unwrap()
            }
            let ns = t.elapsed().as_nanos();
            for (idx, p) in o.into_iter().enumerate() {
                assert_eq!(p, if idx % 32 == 31 { 27 } else { 30 })
            }
            if pair >= 8 {
                println!("{},rules,{n},1000,{ns},0", pair - 8)
            }
        }
    }
}
