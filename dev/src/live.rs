//! Private dev-only host connection. No filesystem, sockets, process launch or hidden queries.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    io::{self, BufRead, Write},
};
const MAX_FRAME: usize = 256 * 1024;
const MAX_REQUEST: usize = 4096;
const MAX_CACHE: usize = 4 * 1024 * 1024;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Player,
    Author,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Cli,
    Mcp,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayInput {
    pub side: i8,
    pub forward: i8,
    pub turn: i8,
    pub interact: bool,
    pub attack: bool,
    pub interrupt: bool,
    pub dash: bool,
}
#[derive(Clone, Debug)]
pub struct Photo {
    pub tick: u64,
    pub generation: u64,
    pub camera: String,
    pub origin: String,
    pub png: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameContext {
    pub session: String,
    pub build: String,
    pub content: String,
    pub rule: String,
    pub shader: String,
    pub generation: u64,
}
pub trait GameIo {
    /// Independently pinned runtime identity. None means preview only.
    fn frame_context(&self) -> Option<FrameContext> {
        None
    }

    fn tick(&self) -> u64;
    fn step(&mut self, input: PlayInput) -> Result<(), String>;
    fn frame(&mut self) -> Result<Photo, String>;
    /// Author-only digest of validated pixels. A host without rendering must refuse.
    fn pixel_digest(&mut self) -> Result<String, String> {
        Err("no-render".into())
    }
    fn focus(&self) -> bool {
        true
    }
    /// Reconstruct a separate same-build world from the session's initial state.
    fn replay(&mut self, _inputs: &[PlayInput]) -> Result<bool, String> {
        Err("replay-unavailable".into())
    }
    /// Return a public project-relative source description for this allowed key.
    fn inspect(&self, _key: &str) -> Result<Value, String> {
        Err("inspect-unavailable".into())
    }
    /// Tick-boundary transactions are implemented by the host/cooker, not this transport.
    fn edit(&mut self, _cmd: &Edit) -> Result<Value, String> {
        Err("edits-unavailable".into())
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "verb", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    Stage {
        base: u64,
        fog_milli: Option<u16>,
        sword_start: Option<u16>,
    },
    Apply {
        base: u64,
        transaction: u64,
    },
    Compare {
        transaction: u64,
    },
    Revert {
        base: u64,
        transaction: u64,
    },
    Promote {
        base: u64,
        transaction: u64,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "verb", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Discover {
        topic: Option<String>,
        cursor: Option<u16>,
        limit: Option<u8>,
    },
    Hold {
        key: Key,
        down: bool,
    },
    Step {
        ticks: u8,
        pulse: Option<Pulse>,
    },
    Release,
    Observe,
    Bookmark,
    Probe,
    Drive {
        segments: Vec<Segment>,
    },
    Replay,
    Inspect {
        key: String,
    },
    Edit {
        change: Edit,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    pub ticks: u8,
    #[serde(default)]
    pub side: i8,
    #[serde(default)]
    pub forward: i8,
    pub pulse: Option<Pulse>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key {
    Forward,
    Back,
    Left,
    Right,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pulse {
    Use,
    Attack,
    TurnLeft,
    TurnRight,
    Dash,
    Interrupt,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wire {
    pub v: u8,
    pub id: u32,
    pub op: Command,
}
pub struct Bound {
    access: Access,
    held: [bool; 4],
    seq: u64,
    history: Vec<PlayInput>,
    cache: BTreeMap<u32, (Wire, Value)>,
    bytes: usize,
    closed: bool,
}
fn err(e: &str) -> Value {
    json!({"status":"error","code":e})
}
fn edit_fault(e: &str) -> &'static str {
    // Never forward OS error paths, parser dumps or engine state. Only bounded stable
    // developer codes on an already authorized edit, and no solver information.
    let prefix = e.split(':').next().unwrap_or("");
    const SAFE: &[&str] = &[
        "stale-base",
        "conflict",
        "stale-revision",
        "invalid-base",
        "stale-transaction",
        "source-conflict",
        "stale-source",
        "not-active",
        "unknown-transaction",
        "transaction-budget",
        "bad-edit",
        "invalid-window",
        "out-of-range",
        "missing-dependency",
        "cycle",
        "no-render",
        "proof-required",
        "promotion-destination-not-configured",
        "promotion-directory-absent",
        "destination-conflict",
        "clean-rebuild-mismatch",
        "edits-unavailable",
        "human-overlay-conflict",
        "generation-conflict",
    ];
    SAFE.iter()
        .copied()
        .find(|k| *k == prefix)
        .unwrap_or("edit-refused")
}
fn encode64(data: &[u8]) -> String {
    const C: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let t = ((chunk[0] as u32) << 16)
            | ((chunk.get(1).copied().unwrap_or(0) as u32) << 8)
            | chunk.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            s.push(if i > chunk.len() {
                '='
            } else {
                C[((t >> (18 - 6 * i)) & 63) as usize] as char
            })
        }
    }
    s
}
impl Bound {
    pub fn new(access: Access) -> Self {
        Self {
            access,
            held: [false; 4],
            seq: 0,
            history: Vec::new(),
            cache: BTreeMap::new(),
            bytes: 0,
            closed: false,
        }
    }
    pub fn disconnect(&mut self) {
        self.held = [false; 4];
        self.closed = true
    }
    pub fn focus_lost(&mut self) {
        self.held = [false; 4]
    }
    pub fn request<G: GameIo>(&mut self, g: &mut G, r: Wire) -> Value {
        if self.closed {
            return err("disconnected");
        }
        if !g.focus() {
            self.focus_lost()
        }
        if r.v != 1 {
            return err("unsupported-version");
        }
        if let Some((other, response)) = self.cache.get(&r.id) {
            return if other == &r {
                response.clone()
            } else {
                err("idempotency-conflict")
            };
        }
        // Reserve the maximum possible size before changing any live world state. Never
        // perform a write and only afterwards discover its idempotency result won't fit.
        let reserve = if matches!(r.op, Command::Observe) {
            MAX_FRAME.div_ceil(3) * 4 + 2048
        } else {
            16384
        };
        if self.cache.len() >= 1024 || self.bytes + reserve > MAX_CACHE {
            return err("session-full");
        }
        let sequence_before = self.seq;
        let result = self.run(g, &r.op);
        let mut out = match result {
            Ok(v) => json!({"status":"ok","result":v}),
            Err(e) => err(e),
        };
        if out["status"] == "error" && matches!(&r.op, Command::Step { .. } | Command::Drive { .. })
        {
            // A multi-tick call may have completed a prefix before losing focus
            // or being refused by the host. This is a cached historical receipt,
            // not evidence of a resulting hit/pose or the current camera frame.
            out["progress"] = json!({
                "accepted_ticks": self.seq - sequence_before,
                "tick": g.tick().to_string(),
                "seq": self.seq.to_string(),
                "proof": "intent_only"
            });
        }
        if out["status"] == "error"
            && self.access == Access::Author
            && matches!(r.op, Command::Edit { .. } | Command::Inspect { .. })
        {
            if let Some(context) = g.frame_context() {
                out["retained_generation"] = context.generation.to_string().into();
            }
        }
        out["id"] = r.id.into();
        out["v"] = 1.into();
        self.bytes += out.to_string().len();
        self.cache.insert(r.id, (r, out.clone()));
        out
    }
    fn run<G: GameIo>(&mut self, g: &mut G, c: &Command) -> Result<Value, &'static str> {
        use Command::*;
        const PLAYER: [&str; 6] = ["discover", "hold", "step", "release", "observe", "drive"];
        const AUTHOR: [&str; 11] = [
            "discover", "hold", "step", "release", "observe", "bookmark", "replay", "inspect",
            "edit", "probe", "drive",
        ];
        match c {
            Discover {
                topic,
                cursor,
                limit,
            } => {
                let lim = limit.unwrap_or(3);
                if !(1..=4).contains(&lim) || topic.as_ref().is_some_and(|s| s.len() > 32) {
                    return Err("bad-page");
                }
                let start = usize::from(cursor.unwrap_or(0));
                let topic = topic.as_deref().unwrap_or("");
                let mut ids = if self.access == Access::Player {
                    PLAYER.to_vec()
                } else {
                    AUTHOR.to_vec()
                };
                if !topic.is_empty() {
                    ids = match (self.access, topic) {
                        (Access::Author, "fog") => vec!["lobby.fog/density"],
                        (Access::Author, "sword") => vec!["ren.combo.a/start"],
                        _ => ids.into_iter().filter(|x| *x == topic).collect(),
                    }
                }
                let rows: Vec<_> = ids.iter().skip(start).take(usize::from(lim)).collect();
                let end = start + rows.len();
                Ok(
                    json!({"entries":rows,"truncated":end<ids.len(),"next_cursor":if end<ids.len(){Some(end)}else{None}}),
                )
            }
            Hold { key, down } => {
                if !g.focus() {
                    return Err("focus-lost");
                }
                self.held[*key as usize] = *down;
                Ok(json!({"input":"latched","proof":"intent_only"}))
            }
            Release => {
                self.held = [false; 4];
                Ok(json!({"released":true}))
            }
            Step { ticks, pulse } => {
                if !g.focus() {
                    return Err("focus-lost");
                }
                if !(1..=60).contains(ticks) {
                    return Err("tick-budget");
                }
                if self.history.len() + usize::from(*ticks) > 36000 {
                    return Err("replay-budget");
                }
                let [f, b, l, r] = self.held;
                for n in 0..*ticks {
                    if !g.focus() {
                        self.focus_lost();
                        return Err("focus-lost-partial");
                    }
                    let p = if n == 0 { *pulse } else { None };
                    let inp = PlayInput {
                        side: r as i8 - l as i8,
                        forward: f as i8 - b as i8,
                        turn: if p == Some(Pulse::TurnRight) {
                            1
                        } else if p == Some(Pulse::TurnLeft) {
                            -1
                        } else {
                            0
                        },
                        interact: p == Some(Pulse::Use),
                        attack: p == Some(Pulse::Attack),
                        interrupt: p == Some(Pulse::Interrupt),
                        dash: p == Some(Pulse::Dash),
                    };
                    g.step(inp).map_err(|_| "runtime-refused")?;
                    self.history.push(inp);
                    self.seq += 1;
                }
                Ok(
                    json!({"seq":self.seq.to_string(),"tick":g.tick().to_string(),"proof":"intent_only"}),
                )
            }
            Drive { segments } => {
                // An independent finite gesture. Never inherit or leave held movement keys.
                if segments.is_empty()
                    || segments.len() > 32
                    || segments.iter().any(|s| {
                        !(1..=60).contains(&s.ticks)
                            || !(-1..=1).contains(&s.side)
                            || !(-1..=1).contains(&s.forward)
                    })
                {
                    return Err("bad-segment");
                }
                let total: usize = segments.iter().map(|s| usize::from(s.ticks)).sum();
                if total > 60 {
                    return Err("tick-budget");
                }
                if self.history.len() + total > 36000 {
                    return Err("replay-budget");
                }
                let mut receipt = Ok(Value::Null);
                for s in segments {
                    self.held = [s.forward > 0, s.forward < 0, s.side < 0, s.side > 0];
                    receipt = self.run(
                        g,
                        &Step {
                            ticks: s.ticks,
                            pulse: s.pulse,
                        },
                    );
                    self.held = [false; 4];
                    if receipt.is_err() {
                        break;
                    }
                }
                receipt
            }
            Probe => {
                if self.access != Access::Author {
                    return Err("forbidden");
                }
                let ctx = g.frame_context().ok_or("unbound-frame-context")?;
                let tick = g.tick();
                let digest = g.pixel_digest().map_err(|_| "no-render")?;
                if g.tick() != tick
                    || g.frame_context().as_ref() != Some(&ctx)
                    || ctx.generation == 0
                    || [
                        &ctx.session,
                        &ctx.build,
                        &ctx.content,
                        &ctx.rule,
                        &ctx.shader,
                    ]
                    .iter()
                    .any(|s| s.is_empty() || s.len() > 128)
                    || digest.len() != 64
                    || !digest.bytes().all(|c| c.is_ascii_hexdigit())
                {
                    return Err("frame-context-mismatch");
                }
                Ok(
                    json!({"tick":tick.to_string(),"context":ctx,"camera":"player","proof":"rgb8-sha256","digest":digest}),
                )
            }
            Observe | Bookmark => {
                if matches!(c, Bookmark) && self.access != Access::Author {
                    return Err("forbidden");
                }
                let f = g.frame().map_err(|_| "no-render")?;
                if f.tick != g.tick()
                    || f.camera != "player"
                    || !["offscreen", "displayed"].contains(&f.origin.as_str())
                    || f.generation == 0
                {
                    return Err("stale-or-wrong-frame");
                }
                if f.png.len() > MAX_FRAME {
                    return Err("image-budget");
                }
                if f.png.len() < 24 || !f.png.starts_with(b"\x89PNG\r\n\x1a\n") {
                    return Err("invalid-png");
                }
                let mut result = json!({"tick":f.tick.to_string(),"seq":self.seq.to_string(),"generation":f.generation.to_string(),"camera":f.camera,"origin":f.origin,"mime":"image/png","byte_count":f.png.len(),"truncated":false});
                let ctx = g.frame_context();
                if let Some(ref ctx) = ctx {
                    if ctx.generation != f.generation
                        || [
                            &ctx.session,
                            &ctx.build,
                            &ctx.content,
                            &ctx.rule,
                            &ctx.shader,
                        ]
                        .iter()
                        .any(|v| v.is_empty() || v.len() > 128)
                    {
                        return Err("frame-context-mismatch");
                    }
                    result["context"] = json!(ctx);
                    result["proof"] = "completed-frame".into();
                } else if matches!(c, Bookmark) {
                    return Err("unbound-frame-context");
                } else {
                    result["proof"] = "preview_only".into()
                }
                if matches!(c, Observe) {
                    result["data"] = encode64(&f.png).into();
                }
                Ok(result)
            }
            Replay => {
                if self.access != Access::Author {
                    return Err("forbidden");
                }
                if self.history.is_empty() {
                    return Err("empty-replay");
                }
                let same = g.replay(&self.history).map_err(|_| "replay-unavailable")?;
                Ok(
                    json!({"matched":same,"steps":self.history.len(),"mode":"replay","discovery":false}),
                )
            }
            Inspect { key } => {
                if self.access != Access::Author {
                    return Err("forbidden");
                }
                if !["lobby.fog/density", "ren.combo.a/start", "lobby.valve"]
                    .contains(&key.as_str())
                {
                    return Err("unknown-key");
                }
                let v = g.inspect(key).map_err(|_| "inspect-unavailable")?;
                if v.to_string().len() > 8192 {
                    return Err("reply-budget");
                }
                Ok(v)
            }
            Edit { change } => {
                if self.access != Access::Author {
                    return Err("forbidden");
                }
                if let self::Edit::Stage {
                    fog_milli,
                    sword_start,
                    ..
                } = change
                {
                    if fog_milli.is_none() && sword_start.is_none()
                        || fog_milli.is_some_and(|x| x > 1000)
                        || sword_start.is_some_and(|x| x > 240)
                    {
                        return Err("edit-range");
                    }
                }
                let v = g.edit(change).map_err(|e| edit_fault(&e))?;
                if v.to_string().len() > 8192 {
                    return Err("reply-budget");
                }
                Ok(v)
            }
        }
    }
}
pub fn start_stdio<G: GameIo>(g: &mut G, role: Access, t: Transport) -> io::Result<()> {
    serve(g, role, t, io::stdin().lock(), io::stdout().lock())
}
pub fn serve<G: GameIo, R: BufRead, W: Write>(
    g: &mut G,
    role: Access,
    t: Transport,
    mut input: R,
    mut output: W,
) -> io::Result<()> {
    let mut s = Bound::new(role);
    let mut mcp = Mcp::default();
    loop {
        let mut buf = Vec::with_capacity(256);
        let mut excess = false;
        let mut end = false;
        loop {
            let b = input.fill_buf()?;
            if b.is_empty() {
                end = true;
                break;
            }
            let n = b
                .iter()
                .position(|x| *x == b'\n')
                .map_or(b.len(), |i| i + 1);
            let done = b[n - 1] == b'\n';
            if !excess {
                // The payload cap excludes either LF or CRLF framing.
                if buf.len() + n > MAX_REQUEST + 2 {
                    excess = true
                } else {
                    buf.extend_from_slice(&b[..n]);
                }
            }
            input.consume(n);
            if done {
                break;
            }
        }
        if buf.is_empty() && !excess && end {
            break;
        }
        if buf.last() == Some(&b'\n') {
            buf.pop();
            if buf.last() == Some(&b'\r') {
                buf.pop();
            }
        }
        if buf.len() > MAX_REQUEST {
            excess = true
        }
        let o = if excess {
            // The full request is deliberately discarded without parsing its ID. Preserve
            // each transport's error framing so an MCP client can interpret this response.
            Some(match t {
                Transport::Cli => err("payload-too-large"),
                Transport::Mcp => json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {"code": -32600, "message": "payload-too-large"}
                }),
            })
        } else {
            match t {
                Transport::Cli => Some(
                    serde_json::from_slice::<Wire>(&buf)
                        .map_or_else(|_| err("invalid-request"), |r| s.request(g, r)),
                ),
                Transport::Mcp => mcp.accept(g, &mut s, &buf),
            }
        };
        if let Some(o) = o {
            serde_json::to_writer(&mut output, &o)?;
            writeln!(output)?;
            output.flush()?
        }
        if end {
            break;
        }
    }
    s.disconnect();
    Ok(())
}
#[derive(Default)]
struct Mcp {
    phase: u8,
}
impl Mcp {
    fn accept<G: GameIo>(&mut self, g: &mut G, s: &mut Bound, b: &[u8]) -> Option<Value> {
        let envelope: Value = match strict_value(b) {
            Ok(v) => v,
            Err(_) => {
                return Some(
                    json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"parse error"}}),
                )
            }
        };
        let id = &envelope["id"];
        let method = envelope["method"].as_str().unwrap_or("");
        let fail = |code: i32, message: &str| {
            Some(json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}))
        };
        if envelope["jsonrpc"] != "2.0" {
            return fail(-32600, "invalid request");
        }
        if id.is_null() {
            if method == "notifications/initialized" && self.phase == 1 {
                self.phase = 2;
            }
            return None;
        }
        let result = match method {
            "initialize" if self.phase == 0 => {
                self.phase = 1;
                json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"aero-local","version":"0.1.0"}})
            }
            "ping" => json!({}),
            _ if self.phase != 2 => return fail(-32001, "not initialized"),
            "tools/list" => {
                json!({"tools":[{"name":"aero_play","description":"Bound local game input. Discover verbs from this connection.","inputSchema":{"type":"object","properties":{"v":{"type":"integer","const":1},"id":{"type":"integer","minimum":0},"op":{"type":"object"}},"required":["v","id","op"],"additionalProperties":false}}]})
            }
            "tools/call" if envelope["params"]["name"] == "aero_play" => {
                let response =
                    serde_json::from_value::<Wire>(envelope["params"]["arguments"].clone())
                        .map_or_else(|_| err("invalid-request"), |r| s.request(g, r));
                let mut small = response.clone();
                let mut parts = Vec::new();
                if let Some(result) = small.get_mut("result").and_then(Value::as_object_mut) {
                    if let Some(data) = result.remove("data") {
                        parts.push(json!({"type":"image","mimeType":"image/png","data":data}))
                    }
                }
                parts.insert(0, json!({"type":"text","text":small.to_string()}));
                json!({"content":parts,"isError":response["status"]=="error"})
            }
            _ => return fail(-32601, "unknown method or tool"),
        };
        Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
    }
}

/// Preserve ambiguity rejection in MCP before unwrapping nested arguments.
fn strict_value(bytes: &[u8]) -> Result<Value, serde_json::Error> {
    use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
    struct Seed;
    struct Strict;
    impl<'de> DeserializeSeed<'de> for Seed {
        type Value = Value;
        fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
            d.deserialize_any(Strict)
        }
    }
    impl<'de> Visitor<'de> for Strict {
        type Value = Value;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a JSON value without duplicate keys")
        }
        fn visit_bool<E: Error>(self, x: bool) -> Result<Value, E> {
            Ok(x.into())
        }
        fn visit_i64<E: Error>(self, x: i64) -> Result<Value, E> {
            Ok(x.into())
        }
        fn visit_u64<E: Error>(self, x: u64) -> Result<Value, E> {
            Ok(x.into())
        }
        fn visit_f64<E: Error>(self, x: f64) -> Result<Value, E> {
            serde_json::Number::from_f64(x)
                .map(Value::Number)
                .ok_or_else(|| E::custom("nonfinite"))
        }
        fn visit_str<E: Error>(self, x: &str) -> Result<Value, E> {
            Ok(x.into())
        }
        fn visit_unit<E: Error>(self) -> Result<Value, E> {
            Ok(Value::Null)
        }
        fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Value, S::Error> {
            let mut a = Vec::new();
            while let Some(x) = seq.next_element_seed(Seed)? {
                a.push(x)
            }
            Ok(a.into())
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Value, M::Error> {
            let mut ob = serde_json::Map::new();
            while let Some(k) = map.next_key::<String>()? {
                if ob.contains_key(&k) {
                    return Err(M::Error::custom("duplicate key"));
                }
                ob.insert(k, map.next_value_seed(Seed)?);
            }
            Ok(ob.into())
        }
    }
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let v = Seed.deserialize(&mut d)?;
    d.end()?;
    Ok(v)
}
