//! Deterministic 60Hz input scheduler. Presentation/time-of-day are deliberately not stored here.
use aero_contracts::ErrorCode;
use aero_simulation::{Event, Input, View, World};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
pub const FIXED_HZ: u32 = 60;
const MAX_PENDING: usize = 4096;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    Forward,
    Back,
    Left,
    Right,
    TurnLeft,
    TurnRight,
    Interact,
    Attack,
    Dash,
    Interrupt,
    Focus,
}
impl Button {
    pub fn parse(v: &str) -> Result<Self, ErrorCode> {
        match v {
            "forward" => Ok(Self::Forward),
            "back" => Ok(Self::Back),
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            "turn-left" => Ok(Self::TurnLeft),
            "turn-right" => Ok(Self::TurnRight),
            "interact" => Ok(Self::Interact),
            "attack" => Ok(Self::Attack),
            "dash" => Ok(Self::Dash),
            "interrupt" => Ok(Self::Interrupt),
            "focus" => Ok(Self::Focus),
            _ => Err(ErrorCode::InvalidValue),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub tick: u64,
    pub source: u16,
    pub seq: u64,
    pub btn: Button,
    pub down: bool,
}
pub fn parse_actions(text: &str) -> Result<Vec<Edge>, ErrorCode> {
    let mut out = Vec::new();
    if text.len() > 1_000_000 {
        return Err(ErrorCode::InvalidValue);
    }
    for ln in text.lines() {
        let s = ln.trim();
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        let mut f = s.split_whitespace();
        let t = f
            .next()
            .and_then(|v| v.parse().ok())
            .filter(|t| *t > 0)
            .ok_or(ErrorCode::InvalidValue)?;
        let btn = Button::parse(f.next().ok_or(ErrorCode::InvalidValue)?)?;
        let down = match f.next() {
            Some("down") => true,
            Some("up") => false,
            _ => return Err(ErrorCode::InvalidValue),
        };
        if f.next().is_some() {
            return Err(ErrorCode::InvalidValue);
        }
        out.push(Edge {
            tick: t,
            source: 0,
            seq: out.len() as u64 + 1,
            btn,
            down,
        });
        if out.len() > MAX_PENDING {
            return Err(ErrorCode::InvalidValue);
        }
    }
    Ok(out)
}
#[derive(Clone, Debug)]
pub struct TimedEvent {
    pub tick: u64,
    pub ordinal: u32,
    pub event: Event,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub state: View,
    pub hash: String,
    pub events: Vec<TimedEvent>,
}
#[derive(Clone)]
pub struct Runtime {
    pub world: World,
    profile: String,
    build: String,
    content: String,
    pending: BTreeMap<(u64, u16, u64), Edge>,
    held: BTreeSet<(u16, Button)>,
    unfocused: BTreeSet<u16>,
    sequences: BTreeMap<u16, u64>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    schema: u32,
    profile: String,
    build: String,
    content: String,
    world: Vec<u8>,
    pending: Vec<Edge>,
    held: Vec<(u16, Button)>,
    unfocused: Vec<u16>,
    seq: Vec<(u16, u64)>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sealed {
    sha256: String,
    payload: Saved,
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
impl Runtime {
    pub fn new(build: &str, content: &str) -> Self {
        Self {
            world: World::fixture(),
            profile: "lobby-local-60hz/v1".into(),
            build: build.into(),
            content: content.into(),
            pending: BTreeMap::new(),
            held: BTreeSet::new(),
            unfocused: BTreeSet::new(),
            sequences: BTreeMap::new(),
        }
    }
    pub fn schedule(&mut self, e: Edge) -> Result<(), ErrorCode> {
        if self.pending.len() >= MAX_PENDING
            || e.tick <= self.world.view().tick
            || e.tick > self.world.view().tick.saturating_add(600_000)
            || e.seq == 0
        {
            return Err(ErrorCode::OutOfOrder);
        }
        let k = (e.tick, e.source, e.seq);
        if self
            .sequences
            .get(&e.source)
            .is_some_and(|min| e.seq <= *min)
            || self
                .pending
                .values()
                .any(|v| v.source == e.source && v.seq == e.seq)
        {
            return Err(ErrorCode::DuplicateRequest);
        }
        if self.pending.values().any(|v| {
            v.source == e.source
                && (v.tick < e.tick && v.seq > e.seq || v.tick > e.tick && v.seq < e.seq)
        }) {
            return Err(ErrorCode::OutOfOrder);
        }
        self.pending.insert(k, e);
        Ok(())
    }
    fn saved(&self) -> Saved {
        Saved {
            schema: 1,
            profile: self.profile.clone(),
            build: self.build.clone(),
            content: self.content.clone(),
            world: self.world.checkpoint(),
            pending: self.pending.values().cloned().collect(),
            held: self.held.iter().copied().collect(),
            unfocused: self.unfocused.iter().copied().collect(),
            seq: self.sequences.iter().map(|(k, v)| (*k, *v)).collect(),
        }
    }
    pub fn rebind_content(&mut self, digest: &str) -> Result<(), ErrorCode> {
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ErrorCode::InvalidValue);
        }
        self.content = digest.to_string();
        Ok(())
    }
    pub fn checkpoint(&self) -> Vec<u8> {
        let payload = self.saved();
        let sha256 = digest(&serde_json::to_vec(&payload).unwrap());
        serde_json::to_vec(&Sealed { sha256, payload }).unwrap()
    }
    pub fn hash(&self) -> String {
        digest(&serde_json::to_vec(&self.saved()).unwrap())
    }
    pub fn restore(&mut self, raw: &[u8]) -> Result<(), ErrorCode> {
        if raw.len() > 2_000_000 {
            return Err(ErrorCode::InvalidValue);
        }
        let s: Sealed = serde_json::from_slice(raw).map_err(|_| ErrorCode::InvalidSchema)?;
        if s.sha256 != digest(&serde_json::to_vec(&s.payload).unwrap()) {
            return Err(ErrorCode::InvalidValue);
        }
        let p = s.payload;
        if p.schema != 1
            || p.profile != self.profile
            || p.content != self.content
            || p.build != self.build
        {
            return Err(ErrorCode::IncompatibleVersion);
        }
        let w = World::restore(&p.world).map_err(|_| ErrorCode::InvalidValue)?;
        let mut fresh = Self::new(&p.build, &p.content);
        fresh.world = w;
        for (k, v) in p.seq {
            if fresh.sequences.insert(k, v).is_some() {
                return Err(ErrorCode::InvalidValue);
            }
        }
        for v in p.unfocused {
            if !fresh.unfocused.insert(v) {
                return Err(ErrorCode::InvalidValue);
            }
        }
        for (v, b) in p.held {
            if b == Button::Focus || fresh.unfocused.contains(&v) || !fresh.held.insert((v, b)) {
                return Err(ErrorCode::InvalidValue);
            }
        }
        for e in p.pending {
            fresh.schedule(e)?
        }
        *self = fresh;
        Ok(())
    }
    pub fn tick(&mut self) -> Result<Snapshot, ErrorCode> {
        let next = self
            .world
            .view()
            .tick
            .checked_add(1)
            .filter(|t| *t < u64::MAX - 1)
            .ok_or(ErrorCode::InvalidValue)?;
        let mut pressed = BTreeSet::new();
        let keys = self
            .pending
            .range((next, 0, 0)..=(next, u16::MAX, u64::MAX))
            .map(|(k, _)| *k)
            .collect::<Vec<_>>();
        for k in keys {
            let e = self.pending.remove(&k).unwrap();
            let high = self.sequences.entry(e.source).or_default();
            *high = (*high).max(e.seq);
            if e.btn == Button::Focus {
                if e.down {
                    self.unfocused.remove(&e.source);
                } else {
                    self.unfocused.insert(e.source);
                    self.held.retain(|(src, _)| *src != e.source);
                    pressed.retain(|(src, _)| *src != e.source);
                }
                continue;
            }
            if self.unfocused.contains(&e.source) {
                continue;
            }
            let key = (e.source, e.btn);
            if e.down {
                if self.held.insert(key) {
                    pressed.insert(key);
                }
            } else {
                self.held.remove(&key);
            }
        }
        let h = |b| self.held.iter().any(|(_, v)| *v == b) as i8;
        let p = |b| pressed.iter().any(|(_, v)| *v == b);
        let v = Input {
            side: h(Button::Right) - h(Button::Left),
            forward: h(Button::Forward) - h(Button::Back),
            turn: p(Button::TurnRight) as i8 - p(Button::TurnLeft) as i8,
            interact: p(Button::Interact),
            attack: p(Button::Attack),
            interrupt: p(Button::Interrupt),
            dash: p(Button::Dash),
            unfocused: false,
        };
        let events = self
            .world
            .step(v)
            .map_err(|_| ErrorCode::InvalidValue)?
            .into_iter()
            .enumerate()
            .map(|(i, event)| TimedEvent {
                tick: next,
                ordinal: i as u32,
                event,
            })
            .collect();
        Ok(Snapshot {
            state: self.world.view(),
            hash: self.hash(),
            events,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const TRACE: &str = include_str!("../../scenarios/lobby-normal.tsv");
    #[test]
    fn route_restores_and_100_replays() {
        let mut rt = Runtime::new("a", "b");
        for e in parse_actions(TRACE).unwrap() {
            rt.schedule(e).unwrap()
        }
        let mut hits = vec![];
        for _ in 0..65 {
            let s = rt.tick().unwrap();
            hits.extend(s.events.into_iter().map(|e| e.event));
        }
        let before = rt.checkpoint();
        let mut later = vec![];
        for _ in 0..30 {
            let s = rt.tick().unwrap();
            hits.extend(s.events.into_iter().map(|e| e.event));
            later.push(s.hash)
        }
        assert!(
            hits.contains(&Event::Valve)
                && hits.contains(&Event::Blocked)
                && hits.iter().any(|e| matches!(e, Event::Hit { .. }))
        );
        for _ in 0..100 {
            let mut r = Runtime::new("a", "b");
            r.restore(&before).unwrap();
            for expected in &later {
                assert_eq!(&r.tick().unwrap().hash, expected)
            }
        }
        assert!(Runtime::new("wrong", "b").restore(&before).is_err());
        let unchanged = rt.hash();
        let mut invalid = before.clone();
        invalid[90] ^= 1;
        assert!(rt.restore(&invalid).is_err());
        assert_eq!(rt.hash(), unchanged);
    }
    #[test]
    fn loss_of_focus_releases_held_and_future_capture() {
        let mut r = Runtime::new("a", "b");
        let events =
            parse_actions("1 forward down\n2 focus up\n3 attack down\n4 focus down").unwrap();
        for e in events.into_iter().rev() {
            r.schedule(e).unwrap()
        }
        assert_eq!(r.tick().unwrap().state.z_mm, -100);
        for _ in 0..3 {
            let s = r.tick().unwrap();
            assert_eq!((s.state.z_mm, s.state.stage), (-100, None))
        }
        assert!(r
            .schedule(parse_actions("1 forward up").unwrap().remove(0))
            .is_err());
    }
    #[test]
    fn exhausted_tick_leaves_pending_and_saved_state_untouched() {
        let r = Runtime::new("a", "b");
        let mut saved = r.saved();
        let mut wrapper: serde_json::Value = serde_json::from_slice(&saved.world).unwrap();
        wrapper["world"]["tick"] = (u64::MAX - 2).into();
        saved.world = serde_json::to_vec(&wrapper).unwrap();
        let sha256 = digest(&serde_json::to_vec(&saved).unwrap());
        let mut resumed = Runtime::new("a", "b");
        resumed
            .restore(
                &serde_json::to_vec(&Sealed {
                    sha256,
                    payload: saved,
                })
                .unwrap(),
            )
            .unwrap();
        resumed
            .schedule(Edge {
                tick: u64::MAX - 1,
                source: 0,
                seq: 1,
                btn: Button::Attack,
                down: true,
            })
            .unwrap();
        let before = resumed.checkpoint();
        assert!(resumed.tick().is_err());
        assert_eq!(before, resumed.checkpoint());
    }
}
