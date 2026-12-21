use crate::{
    layout::{load_rules, Layout},
    Rules,
};
use aero_content::{Manifest, LOBBY};
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub side: i8,
    pub forward: i8,
    pub turn: i8,
    pub interact: bool,
    pub attack: bool,
    pub interrupt: bool,
    pub dash: bool,
    pub unfocused: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    MissingCollision,
    UnsupportedLayout,
    InvalidInput,
    StaleRevision,
    InvalidRules,
    InvalidCheckpoint,
    Exhausted,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Event {
    Blocked,
    Valve,
    InteractRejected,
    Stage {
        index: u8,
        swing: u64,
        revision: u32,
    },
    Hit {
        index: u8,
        swing: u64,
        revision: u32,
        damage: u8,
    },
    Miss {
        index: u8,
        swing: u64,
    },
    Interrupted,
    Dash,
    Cue(&'static str),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Swing {
    index: u8,
    id: u64,
    clock: u16,
    freeze: u8,
    landed: bool,
    queued: bool,
    rules: Rules,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct View {
    pub tick: u64,
    pub x_mm: i32,
    pub z_mm: i32,
    pub facing: u8,
    pub valve: bool,
    pub target_hp: u8,
    pub revision: u32,
    pub pinned_revision: Option<u32>,
    pub stage: Option<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    layout: Layout,
    tick: u64,
    x: i32,
    z: i32,
    facing: u8,
    valve: bool,
    hp: u8,
    next: u64,
    rules: Rules,
    swing: Option<Swing>,
    cool: u8,
    dash_cool: u8,
    dash_ticks: u8,
}
impl World {
    pub fn new(collision: bool) -> Result<Self, Error> {
        if !collision {
            return Err(Error::MissingCollision);
        }
        Self::from_manifest(&Manifest::parse(LOBBY).map_err(|_| Error::InvalidRules)?)
    }
    pub fn from_manifest(m: &Manifest) -> Result<Self, Error> {
        Ok(Self {
            layout: Layout::load(m)?,
            tick: 0,
            x: 0,
            z: 0,
            facing: 0,
            valve: false,
            hp: 30,
            next: 0,
            rules: load_rules(m)?,
            swing: None,
            cool: 0,
            dash_cool: 0,
            dash_ticks: 0,
        })
    }
    pub(crate) fn blocks_actor(&self, x: i32, z: i32) -> bool {
        self.layout.blocked(x, z, self.valve)
    }
    pub fn fixture() -> Self {
        Self::new(true).expect("valid fixture")
    }
    /// Typed, already-validated content candidate. Active actions keep their old pinned rules.
    pub fn update_rules_from_manifest(&mut self, base: u32, m: &Manifest) -> Result<(), Error> {
        if self.rules.revision != base {
            return Err(Error::StaleRevision);
        }
        let mut next = load_rules(m)?;
        next.revision = base.checked_add(1).ok_or(Error::InvalidRules)?;
        self.rules = next;
        Ok(())
    }
    pub fn change_rules(&mut self, base: u32, table: &str) -> Result<(), Error> {
        if base != self.rules.revision {
            return Err(Error::StaleRevision);
        }
        self.rules = Rules::parse(base.checked_add(1).ok_or(Error::InvalidRules)?, table)
            .map_err(|_| Error::InvalidRules)?;
        Ok(())
    }
    pub fn view(&self) -> View {
        View {
            tick: self.tick,
            x_mm: self.x,
            z_mm: self.z,
            facing: self.facing,
            valve: self.valve,
            target_hp: self.hp,
            revision: self.rules.revision,
            pinned_revision: self.swing.as_ref().map(|s| s.rules.revision),
            stage: self.swing.as_ref().map(|s| s.index),
        }
    }
    fn start(&mut self, i: u8, events: &mut Vec<Event>) {
        self.next += 1;
        self.swing = Some(Swing {
            index: i,
            id: self.next,
            clock: 0,
            freeze: 0,
            landed: false,
            queued: false,
            rules: self.rules.clone(),
        });
        events.push(Event::Stage {
            index: i,
            swing: self.next,
            revision: self.rules.revision,
        });
        events.push(Event::Cue(
            ["ren.clip.a", "ren.clip.b", "ren.clip.c"][i as usize],
        ));
    }
    fn move_one(&mut self, dx: i32, dz: i32, out: &mut Vec<Event>) {
        let mut block = false;
        if dx != 0 {
            if self.layout.blocked(self.x + dx, self.z, self.valve) {
                block = true
            } else {
                self.x += dx
            }
        }
        if dz != 0 {
            if self.layout.blocked(self.x, self.z + dz, self.valve) {
                block = true
            } else {
                self.z += dz
            }
        }
        if block && !out.contains(&Event::Blocked) {
            out.push(Event::Blocked)
        }
    }
    fn forward(&self) -> (i32, i32) {
        [(0, -1), (1, 0), (0, 1), (-1, 0)][self.facing as usize]
    }
    fn can_hit(&self) -> bool {
        let (dx, dz) = (
            self.layout.target[0] - self.x,
            self.layout.target[1] - self.z,
        );
        let (fx, fz) = self.forward();
        let reach = if self.dash_ticks > 0 { 1350 } else { 1100 };
        (dx * fx + dz * fz) > 0
            && (dx * fz - dz * fx).abs() <= 400
            && dx * dx + dz * dz <= reach * reach
            && !self
                .layout
                .occluded((self.x, self.z), self.layout.target, self.valve)
    }
    pub fn step(&mut self, mut i: Input) -> Result<Vec<Event>, Error> {
        if self.tick >= u64::MAX - 1 || self.next >= u64::MAX - 1 {
            return Err(Error::Exhausted);
        }
        if !(-1..=1).contains(&i.forward)
            || !(-1..=1).contains(&i.side)
            || !(-1..=1).contains(&i.turn)
        {
            return Err(Error::InvalidInput);
        }
        if i.unfocused {
            i = Input::default()
        } // events are edge pulses, no held buttons stored.
        self.tick += 1;
        self.facing = (self.facing as i8 + i.turn).rem_euclid(4) as u8;
        let mut e = Vec::new();
        self.cool = self.cool.saturating_sub(1);
        self.dash_cool = self.dash_cool.saturating_sub(1);
        if i.interrupt && self.swing.take().is_some() {
            self.cool = 4;
            e.push(Event::Interrupted)
        }
        if i.dash && self.dash_cool == 0 {
            self.dash_ticks = 3;
            self.dash_cool = 16;
            e.push(Event::Dash)
        }
        let (fx, fz) = self.forward();
        let step = if i.forward != 0 && i.side != 0 {
            71
        } else {
            100
        };
        self.move_one(
            (fx * i.forward as i32 - fz * i.side as i32) * step,
            (fz * i.forward as i32 + fx * i.side as i32) * step,
            &mut e,
        );
        if self.dash_ticks > 0 {
            for _ in 0..2 {
                self.move_one(fx * 100, fz * 100, &mut e)
            }
        }
        if i.interact {
            let dx = self.layout.valve[0] - self.x;
            let dz = self.layout.valve[1] - self.z;
            if dx * dx + dz * dz <= 600 * 600
                && !self
                    .layout
                    .occluded((self.x, self.z), self.layout.valve, self.valve)
            {
                if !self.valve {
                    self.valve = true;
                    e.push(Event::Valve);
                    e.push(Event::Cue("lobby.valve.turn"))
                }
            } else {
                e.push(Event::InteractRejected)
            }
        }
        if i.attack && !i.interrupt {
            if let Some(s) = &mut self.swing {
                if s.index < 2 && s.clock >= s.rules.attacks[s.index as usize].end {
                    s.queued = true
                }
            } else if self.cool == 0 {
                self.start(0, &mut e)
            }
        }
        let touches = self.can_hit();
        let mut chain = None;
        if let Some(mut s) = self.swing.take() {
            let a = &s.rules.attacks[s.index as usize];
            if s.freeze > 0 {
                s.freeze -= 1;
                self.swing = Some(s)
            } else {
                if !s.landed && s.clock >= a.begin && s.clock < a.end && touches && self.hp > 0 {
                    self.hp = self.hp.saturating_sub(a.damage);
                    s.landed = true;
                    s.freeze = a.hitstop;
                    e.push(Event::Hit {
                        index: s.index,
                        swing: s.id,
                        revision: s.rules.revision,
                        damage: a.damage,
                    });
                    e.push(Event::Cue("ren.sword.contact"))
                }
                if !s.landed && s.clock + 1 == a.end {
                    e.push(Event::Miss {
                        index: s.index,
                        swing: s.id,
                    });
                }
                s.clock += 1;
                if s.queued && a.chain.is_some_and(|t| s.clock >= t) {
                    chain = Some(s.index + 1)
                } else if s.clock >= a.total {
                    self.cool = 3
                } else {
                    self.swing = Some(s)
                }
            }
        }
        if let Some(index) = chain {
            self.start(index, &mut e)
        }
        self.dash_ticks = self.dash_ticks.saturating_sub(1);
        Ok(e)
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<T> {
    schema: u8,
    profile: String,
    world: T,
}
impl World {
    /// Local sandbox bytes, not signed network saves. Fixed-order structs, integer-only fields.
    pub fn checkpoint(&self) -> Vec<u8> {
        serde_json::to_vec(&Envelope {
            schema: 2,
            profile: "lobby-authority-v2".into(),
            world: self,
        })
        .expect("serializable simulation state")
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > 16384 {
            return Err(Error::InvalidCheckpoint);
        }
        let e: Envelope<World> =
            serde_json::from_slice(bytes).map_err(|_| Error::InvalidCheckpoint)?;
        let w = e.world;
        if e.schema != 2
            || e.profile != "lobby-authority-v2"
            || !(-4500..=4500).contains(&w.x)
            || !(-5300..=500).contains(&w.z)
            || !w.layout.valid()
            || w.layout.blocked(w.x, w.z, w.valve)
            || w.tick >= u64::MAX - 1
            || w.next > w.tick
            || w.hp > 30
            || w.facing > 3
            || w.cool > 4
            || w.dash_cool > 16
            || w.dash_ticks > 3
        {
            return Err(Error::InvalidCheckpoint);
        }
        fn validate(r: &Rules) -> bool {
            let mut table = String::from("clip,total,begin,end,chain,damage,hitstop\n");
            for a in &r.attacks {
                use std::fmt::Write;
                let _ = writeln!(
                    table,
                    "{},{},{},{},{},{},{}",
                    a.clip,
                    a.total,
                    a.begin,
                    a.end,
                    a.chain
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "none".into()),
                    a.damage,
                    a.hitstop
                );
            }
            Rules::parse(r.revision, &table).is_ok_and(|x| x == *r)
        }
        if !validate(&w.rules) {
            return Err(Error::InvalidCheckpoint);
        }
        if let Some(s) = &w.swing {
            if s.index > 2
                || s.id == 0
                || s.id != w.next
                || !validate(&s.rules)
                || s.rules.revision > w.rules.revision
                || s.clock >= s.rules.attacks[s.index as usize].total
                || s.freeze > s.rules.attacks[s.index as usize].hitstop
                || s.queued && s.index == 2
            {
                return Err(Error::InvalidCheckpoint);
            }
        }
        Ok(w)
    }
}
