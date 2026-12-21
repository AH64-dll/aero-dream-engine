//! Local development controls. A session is assigned by the host at creation.
//! These types are not linked by the shipping application. No networking, paths,
//! shell commands, reflection or arbitrary evaluator is exposed by this crate.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
pub const WIRE_VERSION: u16 = 1;
pub const MAX_KEYS: usize = 256;
pub const MAX_PAGE: u8 = 4;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Player,
    Author,
    Evaluator,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Forward,
    Back,
    Left,
    Right,
    TurnLeft,
    TurnRight,
    Jump,
    Use,
    Attack,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Discover {
        topic: String,
        cursor: u16,
        limit: u8,
    },
    Inspect(String),
    Observe,
    Input {
        action: Action,
        down: bool,
    },
    Stage {
        base: u64,
        edits: Vec<(String, i32)>,
    },
    Apply {
        base: u64,
        tx: u64,
    },
    Capture {
        revision: u64,
    },
    Test,
    Compare,
    Rollback {
        base: u64,
        tx: u64,
    },
    Promote {
        base: u64,
        tx: u64,
    },
    Audit,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub protocol: u16,
    pub session: u64,
    pub id: u64,
    pub claimed: Option<Role>,
    pub op: Op,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub entries: Vec<&'static str>,
    pub next: Option<u16>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Page(Page),
    Intent,
    Value {
        field: String,
        value: i32,
        revision: u64,
    },
    Staged(u64),
    Applied(u64),
    RolledBack(u64),
    Comparison(Vec<(String, i32)>),
    NotAssessed(&'static str),
    Audit(u64),
}
pub type Result<T> = std::result::Result<T, &'static str>;
#[derive(Debug, Clone)]
pub struct Session {
    id: u64,
    role: Role,
    cache: BTreeMap<u64, (Envelope, Result<Reply>)>,
    held: BTreeSet<Action>,
    focused: bool,
    live: bool,
}
impl Session {
    pub fn attach(id: u64, role: Role) -> Self {
        Self {
            id,
            role,
            cache: BTreeMap::new(),
            held: BTreeSet::new(),
            focused: true,
            live: true,
        }
    }
    pub fn focused(&mut self, value: bool) {
        self.focused = value;
        if !value {
            self.held.clear()
        }
    }
    pub fn disconnect(&mut self) {
        self.focused(false);
        self.live = false;
    }
    pub fn held(&self) -> impl Iterator<Item = &Action> {
        self.held.iter()
    }
    pub fn role(&self) -> Role {
        self.role
    }
    pub fn handle(&mut self, world: &mut Sandbox, m: Envelope) -> Result<Reply> {
        if !self.live {
            return Err("disconnected");
        }
        if m.protocol != WIRE_VERSION {
            return Err("unsupported-version");
        }
        if m.session != self.id {
            return Err("wrong-session");
        }
        if m.claimed.is_some_and(|r| r != self.role) {
            return Err("forbidden");
        }
        let ok = match self.role {
            Role::Player => matches!(m.op, Op::Discover { .. } | Op::Input { .. } | Op::Observe),
            Role::Author => !matches!(m.op, Op::Audit | Op::Input { .. } | Op::Observe),
            Role::Evaluator => matches!(m.op, Op::Discover { .. } | Op::Audit),
        };
        if !ok {
            return Err("forbidden");
        }
        if let Some((old, r)) = self.cache.get(&m.id) {
            return if old == &m {
                r.clone()
            } else {
                Err("idempotency-conflict")
            };
        }
        if self.cache.len() == MAX_KEYS {
            return Err("session-full");
        }
        let r = self.dispatch(world, &m.op);
        self.cache.insert(m.id, (m, r.clone()));
        r
    }
    fn dispatch(&mut self, w: &mut Sandbox, op: &Op) -> Result<Reply> {
        use Op::*;
        match op {
            Discover {
                topic,
                cursor,
                limit,
            } => {
                if topic.len() > 40 || *limit == 0 || *limit > MAX_PAGE {
                    return Err("bad-page");
                }
                let verbs: &[&str] = match self.role {
                    Role::Player => &["action", "discover", "observe"],
                    Role::Author => &[
                        "apply", "capture", "compare", "discover", "inspect", "promote",
                        "rollback", "stage", "test",
                    ],
                    Role::Evaluator => &["audit", "discover"],
                };
                let raw: Vec<&'static str> = if self.role == Role::Author && !topic.is_empty() {
                    FIELDS
                        .iter()
                        .filter(|f| f.topic == topic)
                        .map(|f| f.key)
                        .collect()
                } else {
                    verbs
                        .iter()
                        .copied()
                        .filter(|v| topic.is_empty() || *v == topic)
                        .collect()
                };
                let start = usize::from(*cursor);
                let end = start + usize::from(*limit);
                let entries = raw
                    .iter()
                    .copied()
                    .skip(start)
                    .take((*limit).into())
                    .collect();
                Ok(Reply::Page(Page {
                    entries,
                    next: (end < raw.len()).then_some(end as u16),
                }))
            }
            Input { action, down } => {
                if !self.focused {
                    return Err("focus-lost");
                }
                if *down {
                    self.held.insert(*action);
                } else {
                    self.held.remove(action);
                }
                Ok(Reply::Intent)
            }
            Observe => Ok(Reply::NotAssessed("fixture-no-camera")),
            Audit => Ok(Reply::Audit(w.revision)),
            Inspect(key) => {
                let value = w.values.get(key.as_str()).ok_or("missing-field")?;
                Ok(Reply::Value {
                    field: key.clone(),
                    value: *value,
                    revision: w.revision,
                })
            }
            Stage { base, edits } => {
                if *base != w.revision {
                    return Err("stale-base");
                }
                if edits.is_empty() || edits.len() > FIELDS.len() {
                    return Err("bad-edit-list");
                }
                if w.txs.len() >= 8 {
                    return Err("stage-limit");
                }
                let mut patch = BTreeMap::new();
                for (k, v) in edits {
                    let f = FIELDS.iter().find(|f| f.key == k).ok_or("bad-edit-key")?;
                    if patch.insert(f.key, *v).is_some() {
                        return Err("bad-edit-key");
                    }
                    if !(f.min..=f.max).contains(v) {
                        return Err("out-of-range");
                    }
                }
                let tx = w.next;
                w.next = w.next.checked_add(1).ok_or("counter-limit")?;
                w.txs.insert(
                    tx,
                    Txn {
                        owner: self.id,
                        base: *base,
                        before: w.values.clone(),
                        patch,
                    },
                );
                Ok(Reply::Staged(tx))
            }
            Apply { base, tx } => {
                if *base != w.revision {
                    return Err("stale-base");
                }
                let t = w
                    .txs
                    .get(tx)
                    .filter(|t| t.owner == self.id)
                    .ok_or("unknown-transaction")?;
                if t.base != *base {
                    return Err("stale-transaction");
                }
                if w.active.is_some() {
                    return Err("candidate-active");
                }
                w.revision = w.revision.checked_add(1).ok_or("counter-limit")?;
                w.values.extend(&t.patch);
                w.active = Some(*tx);
                Ok(Reply::Applied(w.revision))
            }
            Capture { revision } => {
                if *revision != w.revision {
                    return Err("stale-capture");
                }
                Ok(Reply::NotAssessed("fixture-no-camera"))
            }
            Test => Ok(Reply::NotAssessed("no-oracle-or-runtime")),
            Compare => {
                let t = w
                    .active
                    .and_then(|id| w.txs.get(&id))
                    .filter(|t| t.owner == self.id)
                    .ok_or("not-active")?;
                Ok(Reply::Comparison(
                    t.patch.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
                ))
            }
            Rollback { base, tx } | Promote { base, tx } => {
                if *base != w.revision {
                    return Err("stale-base");
                }
                let t = w
                    .txs
                    .get(tx)
                    .filter(|t| t.owner == self.id && w.active == Some(*tx))
                    .ok_or("not-active")?;
                if matches!(op, Promote { .. }) {
                    return Err("proof-required");
                }
                w.revision = w.revision.checked_add(1).ok_or("counter-limit")?;
                w.values = t.before.clone();
                w.active = None;
                w.txs.clear();
                Ok(Reply::RolledBack(w.revision))
            }
        }
    }
}
struct Field {
    key: &'static str,
    topic: &'static str,
    min: i32,
    max: i32,
    initial: i32,
}
const FIELDS: [Field; 2] = [
    Field {
        key: "lobby.fog/density",
        topic: "fog",
        min: 0,
        max: 1000,
        initial: 40,
    },
    Field {
        key: "ren.combo.a/start",
        topic: "sword",
        min: 0,
        max: 240,
        initial: 5,
    },
];
#[derive(Debug, Clone)]
struct Txn {
    owner: u64,
    base: u64,
    before: BTreeMap<&'static str, i32>,
    patch: BTreeMap<&'static str, i32>,
}
/// This is a contract fixture, not a live engine. A real build must supply
/// acknowledged tick-boundary mutation and independent presentation evidence.
#[derive(Debug, Clone)]
pub struct Sandbox {
    pub revision: u64,
    next: u64,
    active: Option<u64>,
    values: BTreeMap<&'static str, i32>,
    txs: BTreeMap<u64, Txn>,
}
impl Default for Sandbox {
    fn default() -> Self {
        Self {
            revision: 1,
            next: 1,
            active: None,
            values: FIELDS.iter().map(|f| (f.key, f.initial)).collect(),
            txs: BTreeMap::new(),
        }
    }
}
pub fn g0_probe() -> std::result::Result<(), String> {
    use aero_contracts::{decode_reference, REFERENCE_BAD_VERSION, REFERENCE_V1};
    let _ = decode_reference(REFERENCE_V1).map_err(|e| format!("{e:?}"))?;
    if decode_reference(REFERENCE_BAD_VERSION).is_ok() {
        return Err("accepted invalid K1 contract".into());
    }
    let mut player = Session::attach(1, Role::Player);
    let mut w = Sandbox::default();
    let req = Envelope {
        protocol: 1,
        session: 1,
        id: 1,
        claimed: None,
        op: Op::Input {
            action: Action::Forward,
            down: true,
        },
    };
    if player.handle(&mut w, req.clone()) != Ok(Reply::Intent)
        || player.handle(&mut w, req.clone()) != Ok(Reply::Intent)
    {
        return Err("duplicate action".into());
    }
    if player.handle(
        &mut w,
        Envelope {
            claimed: Some(Role::Author),
            ..req
        },
    ) != Err("forbidden")
    {
        return Err("role escalation".into());
    }
    player.disconnect();
    if player.held().count() != 0 {
        return Err("held after disconnect".into());
    }
    Ok(())
}

pub mod live;
