//! Synthetic encounter gate for timing and state-identity exercises (not a game port).
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Sing,
    Open,
    Defeat,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HitId {
    pub actor_slot: u32,
    pub actor_generation: u32,
    pub swing: u64,
    pub target_generation: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateEvent {
    Unmade(u8),
    Opened(u64),
    Closed,
    Hit(u32),
    Duplicate,
    Held,
    Defeated,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    pub hp: u32,
    pub phase: Phase,
    pub mask: u8,
    pub closes: Option<u64>,
    seen: BTreeSet<HitId>,
    next: u64,
}
impl Gate {
    pub fn fixture() -> Self {
        Self {
            hp: 30,
            phase: Phase::Sing,
            mask: 0,
            closes: None,
            seen: BTreeSet::new(),
            next: 0,
        }
    }
    /// Resolve fifth-toy transition before damage at same tick. Window [open,close).
    /// Input is evaluator-only; ordinary players must reach toys with normal controls.
    pub fn tick(
        &mut self,
        tick: u64,
        unmake: &[u8],
        hit: Option<(HitId, u32)>,
        open_duration: u64,
    ) -> Result<Vec<GateEvent>, &'static str> {
        if tick != self.next {
            return Err("sequence");
        }
        if unmake.iter().any(|t| *t >= 5) {
            return Err("toy");
        }
        if open_duration == 0
            || open_duration > 3600
            || tick.checked_add(open_duration).is_none()
            || tick == u64::MAX
        {
            return Err("duration");
        }
        if hit.is_some_and(|(_, d)| d == 0 || d > 30) {
            return Err("damage");
        }
        self.next += 1;
        let mut e = Vec::new();
        if self.phase == Phase::Open && Some(tick) == self.closes {
            self.phase = Phase::Sing;
            self.mask = 0;
            self.closes = None;
            e.push(GateEvent::Closed)
        }
        if self.phase == Phase::Sing {
            for &id in unmake {
                let bit = 1 << id;
                if self.mask & bit == 0 {
                    self.mask |= bit;
                    e.push(GateEvent::Unmade(id))
                }
            }
            if self.mask == 31 {
                self.phase = Phase::Open;
                self.closes = Some(tick + open_duration);
                e.push(GateEvent::Opened(tick + open_duration))
            }
        }
        if let Some((id, d)) = hit {
            if self.phase != Phase::Open {
                e.push(GateEvent::Held)
            } else if !self.seen.insert(id) {
                e.push(GateEvent::Duplicate)
            } else {
                self.hp = self.hp.saturating_sub(d);
                e.push(GateEvent::Hit(self.hp));
                if self.hp == 0 {
                    self.phase = Phase::Defeat;
                    self.closes = None;
                    e.push(GateEvent::Defeated)
                }
            }
        }
        Ok(e)
    }
}
