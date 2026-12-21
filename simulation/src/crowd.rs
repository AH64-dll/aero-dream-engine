//! Optional deterministic multi-actor scenario; patrols live in the player's actual room.
//! This is a small reference broadphase, not a general physics engine.
use crate::{Error, Event, Input, World};
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Patrol {
    pub id: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub travel_mm: u32,
    dir: i32,
}
#[derive(Clone)]
pub struct OccupiedLobby {
    pub player: World,
    patrols: Vec<Patrol>,
    pair_stops: u64,
}
impl OccupiedLobby {
    /// Opt-in authored diagnostic, not the default game's population.
    pub fn new(player: World, count: u8) -> Result<Self, &'static str> {
        if !(1..=10).contains(&count) {
            return Err("expected 1..10 patrols");
        }
        let mut p = Vec::new();
        for i in 0..count {
            let x = -3300 + (i % 5) as i32 * 430;
            let z = if i < 5 { -450 } else { 0 };
            if player.blocks_actor(x, z) {
                return Err("spawn blocked");
            }
            p.push(Patrol {
                id: i,
                x_mm: x,
                z_mm: z,
                travel_mm: 0,
                dir: if i % 2 == 0 { 1 } else { -1 },
            });
        }
        Ok(Self {
            player,
            patrols: p,
            pair_stops: 0,
        })
    }
    pub fn patrols(&self) -> &[Patrol] {
        &self.patrols
    }
    pub fn pair_stops(&self) -> u64 {
        self.pair_stops
    }
    pub fn step(&mut self, input: Input) -> Result<Vec<Event>, Error> {
        let ev = self.player.step(input)?;
        let player = self.player.view();
        for i in 0..self.patrols.len() {
            let a = self.patrols[i];
            let x = a.x_mm + a.dir * 13;
            let z = a.z_mm;
            let overlap = |ox: i32, oz: i32| (ox - x).abs() < 220 && (oz - z).abs() < 220;
            let other = self
                .patrols
                .iter()
                .any(|p| p.id != a.id && overlap(p.x_mm, p.z_mm));
            if other {
                self.pair_stops += 1;
            }
            if other
                || overlap(player.x_mm, player.z_mm)
                || self.player.blocks_actor(x, z)
                || !(-4000..=-1100).contains(&x)
            {
                self.patrols[i].dir = -a.dir;
            } else {
                self.patrols[i].x_mm = x;
                self.patrols[i].travel_mm = self.patrols[i].travel_mm.saturating_add(13);
            }
        }
        Ok(ev)
    }
}
