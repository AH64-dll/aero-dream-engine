//! Isolated first-party test module only. Never linked/loaded by the game.
use aero_simulation::{apply_batch, RuleInput};
#[repr(C)]
pub struct Row {
    pub mask: u32,
    pub tick: u32,
    pub close: u32,
    pub hp: u32,
    pub damage: u32,
}
#[cfg(not(missing_symbol))]
#[no_mangle]
pub extern "C" fn aero_k3_descriptor_v1() -> u64 {
    let version = if cfg!(wrong_version) { 2u64 } else { 1 };
    let schema = if cfg!(wrong_schema) { 2u64 } else { 1 };
    let size = std::mem::size_of::<Row>() as u64 + u64::from(cfg!(wrong_layout));
    let features = if cfg!(wrong_features) { 3 } else { 1 };
    (version << 48) | (schema << 32) | (size << 16) | features
}
/// # Safety
/// Only the sibling audited worker calls this function. Both arrays have n live
/// aligned elements, are disjoint, and no pointer is retained after returning.
#[no_mangle]
pub unsafe extern "C" fn aero_k3_batch_v1(rev: u32, p: *const Row, out: *mut u32, n: usize) -> i32 {
    if (cfg!(behavior_one) && rev != 1) || (cfg!(behavior_two) && rev != 2) {
        return -3;
    }
    if p.is_null() || out.is_null() || n == 0 || n > 512 {
        return -1;
    }
    let input = std::slice::from_raw_parts(p, n)
        .iter()
        .map(|r| RuleInput {
            mask: r.mask,
            tick: r.tick,
            closing: r.close,
            hp: r.hp,
            damage: r.damage,
        })
        .collect::<Vec<_>>();
    match apply_batch(rev, &input, std::slice::from_raw_parts_mut(out, n)) {
        Ok(()) => 0,
        Err(_) => -2,
    }
}
