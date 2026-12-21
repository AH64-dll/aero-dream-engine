//! Pure, fixed-step services. No network, graphics, device, script loader or audio in the kernel.
pub mod clock;
pub mod modules;
pub mod resource;
pub mod state;
use aero_contracts::{ErrorCode, Handle};
#[derive(Default)]
pub struct Arena<T> {
    items: Vec<(u32, Option<T>)>,
}
impl<T> Arena<T> {
    pub fn new() -> Self {
        Self { items: vec![] }
    }
    pub fn insert(&mut self, value: T) -> Result<Handle, ErrorCode> {
        if let Some((i, (g, item))) = self
            .items
            .iter_mut()
            .enumerate()
            .find(|(_, (g, v))| v.is_none() && *g < u32::MAX)
        {
            *g += 1;
            *item = Some(value);
            return Ok(Handle {
                slot: i as u32,
                generation: *g,
            });
        }
        let slot = self
            .items
            .len()
            .try_into()
            .map_err(|_| ErrorCode::InvalidValue)?;
        self.items.push((1, Some(value)));
        Ok(Handle {
            slot,
            generation: 1,
        })
    }
    pub fn get(&self, h: Handle) -> Result<&T, ErrorCode> {
        self.items
            .get(h.slot as usize)
            .filter(|(g, _)| *g == h.generation)
            .and_then(|(_, x)| x.as_ref())
            .ok_or(ErrorCode::StaleHandle)
    }
    pub fn remove(&mut self, h: Handle) -> Result<T, ErrorCode> {
        self.items
            .get_mut(h.slot as usize)
            .filter(|(g, _)| *g == h.generation)
            .and_then(|(_, x)| x.take())
            .ok_or(ErrorCode::StaleHandle)
    }
}
pub fn seconds_to_ticks_60(s: &str) -> Result<u64, ErrorCode> {
    let (w, f) = s.split_once('.').unwrap_or((s, ""));
    if w.is_empty()
        || !w.bytes().all(|b| b.is_ascii_digit())
        || !f.bytes().all(|b| b.is_ascii_digit())
        || f.len() > 9
        || s.ends_with('.')
    {
        return Err(ErrorCode::InvalidValue);
    }
    let whole = w
        .parse::<u64>()
        .ok()
        .and_then(|v| v.checked_mul(60))
        .ok_or(ErrorCode::InvalidValue)?;
    let n = f.parse::<u64>().unwrap_or(0) * 60;
    whole
        .checked_add(n.div_ceil(10_u64.pow(f.len() as u32)))
        .ok_or(ErrorCode::InvalidValue)
}
pub fn g0_probe() -> Result<(), String> {
    use modules::*;
    aero_contracts::g0_probe()?;
    let mut a = Arena::new();
    let h = a.insert(1).map_err(|e| e.to_string())?;
    a.remove(h).map_err(|e| e.to_string())?;
    let h2 = a.insert(2).map_err(|e| e.to_string())?;
    if h.slot != h2.slot || a.get(h) != Err(ErrorCode::StaleHandle) {
        return Err("generational handle not protected".into());
    }
    let sets = profile(false);
    resolve(&sets).map_err(|e| format!("valid graph {e}"))?;
    let tests = [
        (
            vec![module("m", "x", &[("y", 1)]), module("n", "y", &[("x", 1)])],
            ErrorCode::DependencyCycle,
        ),
        (
            vec![module("game", "game", &[("collision", 1)])],
            ErrorCode::MissingCapability,
        ),
        (
            vec![module("a", "collision", &[]), module("b", "collision", &[])],
            ErrorCode::DuplicateProvider,
        ),
        (
            vec![module("a", "x", &[]), module("b", "y", &[("x", 2)])],
            ErrorCode::IncompatibleVersion,
        ),
    ];
    for (bad, want) in tests {
        if resolve(&bad) != Err(want) {
            return Err(format!("failed guard {want}"));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn g0() {
        g0_probe().unwrap()
    }
    #[test]
    fn exact_durations() {
        for (s, n) in [("0.25", 15), ("0.27", 17), ("0.000000001", 1), ("1", 60)] {
            assert_eq!(seconds_to_ticks_60(s), Ok(n))
        }
        for s in [
            "-1",
            "NaN",
            ".2",
            "1.",
            "1.2345678901",
            "18446744073709551615",
        ] {
            assert!(seconds_to_ticks_60(s).is_err())
        }
    }
}
