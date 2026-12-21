//! Aero Dream's deterministic *synthetic* fixtures. This is not a Godot parity claim.
#![forbid(unsafe_code)]
mod rules;
pub use rules::*;
mod world;
pub use world::*;

mod gate;
pub use gate::*;
/// Public integration vector. Numeric toy mask fixture plus real K1 decoding.
/// Expected gameplay must still be judged externally.
pub fn g0_probe() -> Result<(), String> {
    aero_contracts::g0_probe()?;
    let v = RuleInput {
        mask: 31,
        tick: 9,
        closing: 10,
        hp: 30,
        damage: 2,
    };
    let mut n = [0, 0];
    apply_batch(2, &[v, RuleInput { tick: 10, ..v }], &mut n).map_err(|e| format!("{e:?}"))?;
    if n != [27, 30] {
        return Err(format!("mask timing {n:?}"));
    }
    let old = n;
    if apply_batch(2, &[v, RuleInput { damage: 0, ..v }], &mut n) != Err(RuleError::Damage)
        || n != old
    {
        return Err("bad input not rejected atomically".into());
    }
    let mut world = World::fixture();
    let o = world
        .step(Input {
            interact: true,
            ..Input::default()
        })
        .map_err(|e| format!("{e:?}"))?;
    if !o.contains(&Event::InteractRejected) || world.view().valve {
        return Err("remote valve activated".into());
    }
    Ok(())
}

mod layout;

pub mod adventure;

pub mod migration;

pub mod crowd;
