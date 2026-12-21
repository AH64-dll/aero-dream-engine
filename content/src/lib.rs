//! Deterministic authored content. Positive fixtures are original synthetic assets, not Aero Dream sources.
//! Version 1: UTF-8, one record per line, seven TAB-separated fields; keys and values are bounded.
use aero_contracts::AssetId;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const FORMAT: &str = "aero-content-v1";
pub const MAX_RECORDS: usize = 8192;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
pub const LOBBY: &str = include_str!("../../fixtures/content/src/lobby.aero");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub code: &'static str,
    pub source: Option<String>,
    pub line: usize,
    pub id: String,
    pub field: String,
    pub detail: String,
}
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} source={} line={} id={} field={}: {}",
            self.code,
            self.source.as_deref().unwrap_or("<manifest>"),
            self.line,
            self.id,
            self.field,
            self.detail
        )
    }
}
impl std::error::Error for Problem {}
fn problem(code: &'static str, line: usize, id: &str, field: &str, detail: &str) -> Problem {
    Problem {
        code,
        source: None,
        line,
        id: id.into(),
        field: field.into(),
        detail: detail.into(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Room,
    Material,
    Transform,
    Collider,
    Clip,
    Attack,
    Effect,
    Trigger,
    Prop,
    Camera,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Material => "material",
            Self::Transform => "transform",
            Self::Collider => "collider",
            Self::Clip => "clip",
            Self::Attack => "attack",
            Self::Effect => "effect",
            Self::Trigger => "trigger",
            Self::Prop => "prop",
            Self::Camera => "camera",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        [
            Self::Room,
            Self::Material,
            Self::Transform,
            Self::Collider,
            Self::Clip,
            Self::Attack,
            Self::Effect,
            Self::Trigger,
            Self::Prop,
            Self::Camera,
        ]
        .into_iter()
        .find(|k| k.name() == s)
    }
    pub fn reload_class(self) -> &'static str {
        match self {
            Self::Material | Self::Effect | Self::Prop | Self::Camera => "after-presentation-ready",
            Self::Clip | Self::Attack => "next-action",
            _ => "tick-boundary",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub id: String,
    pub kind: Kind,
    pub license: String,
    pub credit: String,
    pub source: String,
    pub fields: BTreeMap<String, String>,
    pub deps: BTreeSet<String>,
    pub line: usize,
}
impl Record {
    fn err(&self, code: &'static str, field: &str, detail: &str) -> Problem {
        let mut p = problem(code, self.line, &self.id, field, detail);
        p.source = Some(self.source.clone());
        p
    }
    pub fn field(&self, k: &str) -> Result<&str, Problem> {
        self.fields
            .get(k)
            .map(String::as_str)
            .ok_or_else(|| self.err("missing-field", k, "required under this kind"))
    }
    pub fn float(&self, k: &str) -> Result<f32, Problem> {
        number(self, self.field(k)?, k)
    }
    pub fn ticks(&self, k: &str) -> Result<u32, Problem> {
        self.field(k)?
            .parse::<u32>()
            .ok()
            .filter(|n| *n <= 3_600_000)
            .ok_or_else(|| {
                self.err(
                    "invalid-tick",
                    k,
                    "expected unsigned decimal simulation ticks (<=3600000)",
                )
            })
    }
    pub fn vector<const N: usize>(&self, k: &str) -> Result<[f32; N], Problem> {
        let mut a = [0.0; N];
        let mut parts = self.field(k)?.split(',');
        for x in &mut a {
            let s = parts
                .next()
                .ok_or_else(|| self.err("bad-vector", k, "too few components"))?;
            *x = number(self, s, k)?;
        }
        if parts.next().is_some() {
            return Err(self.err("bad-vector", k, "too many components"));
        }
        Ok(a)
    }
    fn encode(&self) -> String {
        let props = self
            .fields
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(";");
        let deps = self
            .deps
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.id,
            self.kind.name(),
            self.license,
            self.credit,
            self.source,
            props,
            if deps.is_empty() { "-" } else { &deps }
        )
    }
}
fn number(r: &Record, s: &str, k: &str) -> Result<f32, Problem> {
    s.parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| r.err("invalid-number", k, "expected a finite f32"))
}
fn id_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.split('.').all(|v| !v.is_empty())
        && s.bytes().all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'-' | b'_')
        })
        && AssetId::parse(s).is_ok()
}
fn source_ok(s: &str) -> bool {
    s.starts_with("src/")
        && s.len() <= 256
        && s.split('/').all(|e| {
            !e.is_empty()
                && e != ".."
                && e != "."
                && e.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'-' | b'_'))
        })
}

#[derive(Clone, Debug)]
pub struct Manifest {
    records: BTreeMap<String, Record>,
}
impl Manifest {
    pub fn parse(input: &str) -> Result<Self, Problem> {
        if input.len() > MAX_BYTES {
            return Err(problem("too-large", 0, "", "manifest", "4 MiB cap"));
        }
        let mut lines = input.lines();
        if lines.next() != Some(FORMAT) {
            return Err(problem(
                "wrong-version",
                1,
                "",
                "schema",
                "expected aero-content-v1",
            ));
        }
        let mut records = BTreeMap::new();
        for (i, s) in lines.enumerate() {
            let line = i + 2;
            if s.is_empty() || s.starts_with('#') {
                continue;
            }
            if records.len() >= MAX_RECORDS || s.len() > 8192 {
                return Err(problem(
                    "too-large",
                    line,
                    "",
                    "record",
                    "record size/count cap",
                ));
            }
            let v = s.split('\t').collect::<Vec<_>>();
            if v.len() != 7 {
                return Err(problem(
                    "bad-row",
                    line,
                    "",
                    "record",
                    "need seven TAB fields",
                ));
            }
            let (id, kind, license, credit, source) = (v[0], v[1], v[2], v[3], v[4]);
            if !id_ok(id) {
                return Err(problem("bad-id", line, id, "id", "invalid authored ID"));
            }
            let kind = Kind::parse(kind)
                .ok_or_else(|| problem("bad-kind", line, id, "kind", "unknown kind"))?;
            if !matches!(
                license,
                "LicenseRef-ProjectFixture" | "CC0-1.0" | "CC-BY-4.0" | "MIT"
            ) {
                return Err(problem(
                    "unsupported-license",
                    line,
                    id,
                    "license",
                    "not in reviewed policy",
                ));
            }
            if credit.trim().is_empty() || credit.chars().any(char::is_control) {
                return Err(problem(
                    "bad-credit",
                    line,
                    id,
                    "credit",
                    "required printable attribution",
                ));
            }
            if !source_ok(source) {
                return Err(problem(
                    "bad-path",
                    line,
                    id,
                    "source",
                    "expected relative src/ provenance locator",
                ));
            }
            let mut fields = BTreeMap::new();
            for kv in v[5].split(';') {
                let (k, val) = kv.split_once('=').ok_or_else(|| {
                    problem("bad-field", line, id, "fields", "expected key=value")
                })?;
                if k.is_empty()
                    || val.is_empty()
                    || val.chars().any(char::is_control)
                    || fields.insert(k.into(), val.into()).is_some()
                {
                    return Err(problem(
                        "bad-field",
                        line,
                        id,
                        k,
                        "duplicate, empty or invalid field",
                    ));
                }
            }
            let mut deps = BTreeSet::new();
            if v[6] != "-" {
                for d in v[6].split(',') {
                    if !id_ok(d) || !deps.insert(d.to_owned()) {
                        return Err(problem(
                            "bad-dep",
                            line,
                            id,
                            "deps",
                            "invalid or duplicate dependency",
                        ));
                    }
                }
            }
            let row = Record {
                id: id.to_string(),
                kind,
                license: license.into(),
                credit: credit.into(),
                source: source.into(),
                fields,
                deps,
                line,
            };
            if records.insert(id.to_owned(), row).is_some() {
                return Err(problem("duplicate-id", line, id, "id", "already authored"));
            }
        }
        if records.is_empty() {
            return Err(problem(
                "empty-manifest",
                1,
                "",
                "records",
                "need at least one record",
            ));
        }
        let m = Self { records };
        m.order()?;
        for r in m.records.values() {
            m.check(r)?;
        }
        Ok(m)
    }
    pub fn get(&self, id: &str) -> Option<&Record> {
        self.records.get(id)
    }
    pub fn records(&self) -> impl Iterator<Item = &Record> {
        self.records.values()
    }
    pub fn encode(&self) -> String {
        let mut s = format!("{FORMAT}\n");
        for r in self.records.values() {
            s.push_str(&r.encode());
            s.push('\n');
        }
        s
    }
    /// Stable dependency-first traversal with no recursive stack use.
    pub fn order(&self) -> Result<Vec<String>, Problem> {
        let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
        let mut reverse: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut ready = BTreeSet::new();
        for r in self.records.values() {
            indegree.insert(&r.id, r.deps.len());
            if r.deps.is_empty() {
                ready.insert(r.id.as_str());
            }
            for d in &r.deps {
                if !self.records.contains_key(d) {
                    return Err(r.err("missing-dependency", "deps", d));
                }
                reverse.entry(d).or_default().push(&r.id);
            }
        }
        let mut out = Vec::new();
        while let Some(k) = ready.iter().next().copied() {
            ready.remove(k);
            out.push(k.to_string());
            if let Some(users) = reverse.get(k) {
                for &u in users {
                    let n = indegree.get_mut(u).expect("known owner");
                    *n -= 1;
                    if *n == 0 {
                        ready.insert(u);
                    }
                }
            }
        }
        if out.len() != self.records.len() {
            let blocked = indegree
                .iter()
                .find(|(_, n)| **n > 0)
                .map(|(k, _)| *k)
                .unwrap_or("");
            return Err(self.records[blocked].err(
                "dependency-cycle",
                "deps",
                "graph contains a cycle",
            ));
        }
        Ok(out)
    }
    pub fn affected(&self, changed: &BTreeSet<String>) -> Result<BTreeSet<String>, Problem> {
        let mut out = changed.clone();
        for id in changed {
            if !self.records.contains_key(id) {
                return Err(problem("unknown-edit", 0, id, "id", "ID not in candidate"));
            }
        }
        for id in self.order()? {
            if self.records[&id].deps.iter().any(|d| out.contains(d)) {
                out.insert(id);
            }
        }
        Ok(out)
    }
    fn reference<'a>(&'a self, r: &Record, key: &str, type_: Kind) -> Result<&'a Record, Problem> {
        let id = r.field(key)?;
        let target = self
            .get(id)
            .ok_or_else(|| r.err("missing-reference", key, id))?;
        if !r.deps.contains(id) || target.kind != type_ {
            return Err(r.err(
                "reference-mismatch",
                key,
                "declare dependency and use correct resource type",
            ));
        }
        Ok(target)
    }
    fn check(&self, r: &Record) -> Result<(), Problem> {
        use Kind::*;
        let keys: &[&str] = match r.kind {
            Room => &["camera"],
            Material => &["albedo", "roughness"],
            Transform => &["position", "rotation"],
            Collider => &["transform", "half"],
            Clip => &["duration"],
            Attack => &["clip", "start", "end", "chain"],
            Effect => &["density"],
            Trigger => &["collider", "action"],
            Prop => &["transform", "material", "half"],
            Camera => &["transform", "fov"],
        };
        if let Some(k) = r.fields.keys().find(|k| !keys.contains(&k.as_str())) {
            return Err(r.err("unknown-field", k, "not part of this schema"));
        }
        for k in keys {
            r.field(k)?;
        }
        match r.kind {
            Room => {
                self.reference(r, "camera", Camera)?;
            }
            Transform => {
                let p = r.vector::<3>("position")?;
                if p.iter().any(|v| v.abs() > 1_000_000.) {
                    return Err(r.err("out-of-range", "position", "outside world budget"));
                }
                let q = r.vector::<4>("rotation")?;
                if (q.iter().map(|v| v * v).sum::<f32>() - 1.).abs() > 0.0001 {
                    return Err(r.err("out-of-range", "rotation", "must be unit quaternion xyzw"));
                }
            }
            Collider | Prop => {
                self.reference(r, "transform", Transform)?;
                if r.kind == Prop {
                    self.reference(r, "material", Material)?;
                }
                if r.vector::<3>("half")?
                    .iter()
                    .any(|&v| v <= 0. || v > 1_000_000.)
                {
                    return Err(r.err(
                        "invalid-bounds",
                        "half",
                        "expected positive half extents in metres",
                    ));
                }
            }
            Material => {
                if !r
                    .vector::<3>("albedo")?
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
                {
                    return Err(r.err("out-of-range", "albedo", "linear RGB components in [0,1]"));
                }
                if !(0.0..=1.0).contains(&r.float("roughness")?) {
                    return Err(r.err("out-of-range", "roughness", "expected [0,1]"));
                }
            }
            Clip => {
                if r.ticks("duration")? == 0 {
                    return Err(r.err("out-of-range", "duration", "positive ticks required"));
                }
            }
            Attack => {
                let clip = self.reference(r, "clip", Clip)?;
                let begin = r.ticks("start")?;
                let end = r.ticks("end")?;
                if r.field("chain")? != "none" {
                    let c = r.ticks("chain")?;
                    if c < end || c >= clip.ticks("duration")? {
                        return Err(r.err(
                            "invalid-chain",
                            "chain",
                            "require end <= chain < duration or none",
                        ));
                    }
                }
                if begin >= end || end > clip.ticks("duration")? {
                    return Err(r.err(
                        "invalid-window",
                        "end",
                        "require start < exclusive end <= clip duration",
                    ));
                }
            }
            Effect => {
                if !(0.0..=1.0).contains(&r.float("density")?) {
                    return Err(r.err("out-of-range", "density", "expected [0,1]"));
                }
            }
            Trigger => {
                self.reference(r, "collider", Collider)?;
                if !matches!(
                    r.field("action")?,
                    "turn-valve" | "enter-route" | "hit-target"
                ) {
                    return Err(r.err(
                        "unknown-action",
                        "action",
                        "not a supported fixture action",
                    ));
                }
            }
            Camera => {
                self.reference(r, "transform", Transform)?;
                if !(15.0..=120.0).contains(&r.float("fov")?) {
                    return Err(r.err("out-of-range", "fov", "vertical FOV degrees [15,120]"));
                }
            }
        }
        Ok(())
    }
}

/// Exercises K1 wire revision + large string tick and K2 through this compiled consumer.
pub fn g0_probe() -> Result<(), String> {
    use aero_contracts::{decode_reference, ErrorCode, REFERENCE_BAD_VERSION, REFERENCE_V1};
    let r = decode_reference(REFERENCE_V1).map_err(|e| e.to_string())?;
    if r.tick != 9_007_199_254_740_993
        || decode_reference(REFERENCE_BAD_VERSION) != Err(ErrorCode::InvalidSchema)
    {
        return Err("K1 reference changed".into());
    }
    let m = Manifest::parse(LOBBY).map_err(|p| p.to_string())?;
    let valve = m.get(r.id.as_str()).ok_or("missing shared valve ID")?;
    if valve.kind != Kind::Prop || valve.source != "src/lobby.aero" {
        return Err("valve metadata mismatch".into());
    }
    if Manifest::parse(&LOBBY.replace("ren.clip.a\tclip", "missing.clip\tclip"))
        .map(|_| ())
        .unwrap_err()
        .code
        != "missing-dependency"
    {
        return Err("missing clip incorrectly accepted".into());
    }
    Ok(())
}
#[test]
fn shared_probe() {
    g0_probe().unwrap()
}
pub mod k2;

pub mod art;
pub mod cells;
pub mod cooker;
pub mod overlay;
pub mod scene_profile;
