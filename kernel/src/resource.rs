//! Two-phase immutable configuration changes. The held generation remains available through Arc leases.
use aero_contracts::ErrorCode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tuning {
    pub generation: u64,
    pub fog_milli: u32,
    pub attack_ticks: u32,
}
#[derive(Default, Clone, Debug)]
pub struct Patch {
    pub fog_milli: Option<u32>,
    pub attack_ticks: Option<u32>,
}
#[derive(Debug, Clone)]
pub struct Prepared {
    base: u64,
    proposal: Tuning,
    key: String,
}
#[derive(Clone)]
pub struct Store {
    active: Arc<Tuning>,
    applied: BTreeMap<String, (u64, Tuning)>,
}
impl Default for Store {
    fn default() -> Self {
        Self {
            active: Arc::new(Tuning {
                generation: 1,
                fog_milli: 35,
                attack_ticks: 15,
            }),
            applied: BTreeMap::new(),
        }
    }
}
impl Store {
    pub fn lease(&self) -> Arc<Tuning> {
        self.active.clone()
    }
    pub fn prepare(
        &self,
        key: &str,
        base: u64,
        p: Patch,
        dependent_ready: bool,
    ) -> Result<Prepared, ErrorCode> {
        if key.is_empty() || key.len() > 128 || p.attack_ticks.is_none() && p.fog_milli.is_none() {
            return Err(ErrorCode::InvalidValue);
        }
        if base != self.active.generation {
            return Err(ErrorCode::Conflict);
        }
        let mut v = (*self.active).clone();
        if let Some(n) = p.fog_milli {
            if n > 1000 {
                return Err(ErrorCode::InvalidValue);
            }
            v.fog_milli = n
        }
        if let Some(n) = p.attack_ticks {
            if !(1..=600).contains(&n) {
                return Err(ErrorCode::InvalidValue);
            }
            v.attack_ticks = n
        }
        if !dependent_ready {
            return Err(ErrorCode::NotAssessed);
        }
        v.generation = v.generation.checked_add(1).ok_or(ErrorCode::InvalidValue)?;
        Ok(Prepared {
            base,
            proposal: v,
            key: key.into(),
        })
    }
    pub fn commit_at_boundary(&mut self, p: Prepared) -> Result<u64, ErrorCode> {
        if let Some((base, val)) = self.applied.get(&p.key) {
            return if *base == p.base && val == &p.proposal {
                Ok(val.generation)
            } else {
                Err(ErrorCode::DuplicateRequest)
            };
        }
        if self.active.generation != p.base {
            return Err(ErrorCode::Conflict);
        }
        self.active = Arc::new(p.proposal.clone());
        self.applied.insert(p.key, (p.base, p.proposal));
        Ok(self.active.generation)
    }
    pub fn accept_async(&self, generation: u64) -> Result<(), ErrorCode> {
        if self.active.generation == generation {
            Ok(())
        } else {
            Err(ErrorCode::Conflict)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_active_while_preparing_then_exactly_one_winner() {
        let mut s = Store::default();
        let old = s.lease();
        let p = Patch {
            fog_milli: Some(99),
            attack_ticks: Some(17),
        };
        assert!(s.prepare("a", 1, p.clone(), false).is_err());
        assert_eq!(*s.lease(), *old);
        let a = s.prepare("a", 1, p.clone(), true).unwrap();
        let b = s.prepare("b", 1, p, true).unwrap();
        assert_eq!(s.commit_at_boundary(a.clone()), Ok(2));
        assert_eq!(s.commit_at_boundary(b), Err(ErrorCode::Conflict));
        assert_eq!(s.commit_at_boundary(a), Ok(2));
        assert_eq!(old.attack_ticks, 15);
        assert_eq!(s.lease().attack_ticks, 17);
        assert_eq!(s.accept_async(1), Err(ErrorCode::Conflict));
    }
}
