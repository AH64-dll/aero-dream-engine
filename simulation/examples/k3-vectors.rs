use aero_simulation::{apply_batch, RuleInput};
fn main() {
    for rev in [1, 2] {
        for mask in 0..32 {
            for tick in [9, 10, 11] {
                for damage in [1, 2] {
                    let mut out = [0];
                    apply_batch(
                        rev,
                        &[RuleInput {
                            mask,
                            tick,
                            closing: 10,
                            hp: 30,
                            damage,
                        }],
                        &mut out,
                    )
                    .unwrap();
                    println!("{rev},{mask},{tick},10,30,{damage},{}", out[0])
                }
            }
        }
    }
}
