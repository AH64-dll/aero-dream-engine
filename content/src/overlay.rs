//! K2 overlays: candidate construction never mutates active state. Generation AND
//! content digest guard state; rollback increments the generation (no ABA).
use super::{k2::CookPlan, problem, Kind, Manifest, Problem};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub id: String,
    pub field: String,
    pub value: String,
}
impl Edit {
    pub fn new(id: &str, field: &str, value: &str) -> Self {
        Self {
            id: id.into(),
            field: field.into(),
            value: value.into(),
        }
    }
    pub fn fog_milli(v: u32) -> Self {
        Self::new(
            "lobby.fog",
            "density",
            &format!("{}.{:03}", v / 1000, v % 1000),
        )
    }
    pub fn start_ticks(v: u32) -> Self {
        Self::new("ren.combo.a", "start", &v.to_string())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub id: String,
    pub field: String,
    pub before: String,
    pub after: String,
}
#[derive(Clone, Debug)]
pub struct Prepared {
    base: u64,
    base_digest: String,
    manifest: Manifest,
    digest: String,
    diff: Vec<Difference>,
    affected: BTreeSet<String>,
}
impl Prepared {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn diff(&self) -> &[Difference] {
        &self.diff
    }
    pub fn affected(&self) -> &BTreeSet<String> {
        &self.affected
    }
}
#[derive(Clone, Debug)]
pub struct Workspace {
    generation: u64,
    authored_digest: String,
    authored: Manifest,
    active_digest: String,
    active: Manifest,
    previous: Option<(Manifest, String)>,
}
fn digest(m: &Manifest) -> Result<String, Problem> {
    Ok(CookPlan::from_manifest(m)?.content_digest)
}
fn state_error(code: &'static str, detail: &str) -> Problem {
    problem(code, 0, "", "revision", detail)
}
fn is_ref(k: Kind, f: &str) -> bool {
    matches!(
        (k, f),
        (Kind::Room, "camera")
            | (Kind::Camera, "transform")
            | (Kind::Prop, "transform" | "material")
            | (Kind::Collider, "transform")
            | (Kind::Attack, "clip")
            | (Kind::Trigger, "collider")
    )
}
impl Workspace {
    pub fn new(manifest: Manifest) -> Result<Self, Problem> {
        let h = digest(&manifest)?;
        Ok(Self {
            generation: 1,
            authored_digest: h.clone(),
            authored: manifest.clone(),
            active_digest: h,
            active: manifest,
            previous: None,
        })
    }
    pub fn revision(&self) -> u64 {
        self.generation
    }
    pub fn digest(&self) -> &str {
        &self.active_digest
    }
    pub fn authored_digest(&self) -> &str {
        &self.authored_digest
    }
    pub fn active(&self) -> &Manifest {
        &self.active
    }
    pub fn authored(&self) -> &Manifest {
        &self.authored
    }
    pub fn stage(&self, base: u64, base_digest: &str, edits: &[Edit]) -> Result<Prepared, Problem> {
        if self.generation != base || self.active_digest != base_digest {
            return Err(state_error(
                "conflict",
                "stale active generation or digest; resnapshot",
            ));
        }
        if edits.is_empty() || edits.len() > 256 {
            return Err(state_error("batch-size", "require 1..=256 changes"));
        }
        let mut next = self.active.clone();
        let mut seen = BTreeSet::new();
        let mut diffs = Vec::new();
        let mut ids = BTreeSet::new();
        for e in edits {
            if !seen.insert((&e.id, &e.field)) {
                return Err(problem(
                    "duplicate-edit",
                    0,
                    &e.id,
                    &e.field,
                    "field changed twice in one overlay",
                ));
            }
            let r = next.records.get_mut(&e.id).ok_or_else(|| {
                problem(
                    "unknown-edit",
                    0,
                    &e.id,
                    &e.field,
                    "ID not in current scene",
                )
            })?;
            if !r.fields.contains_key(&e.field) {
                return Err(r.err(
                    "unknown-field",
                    &e.field,
                    "field not declared in current resource",
                ));
            }
            if e.value.len() > 4096
                || e.value.is_empty()
                || e.value.contains([';', '='])
                || e.value.chars().any(char::is_control)
            {
                return Err(r.err("bad-field", &e.field, "not one scalar/vector/ID"));
            }
            let old = r
                .fields
                .insert(e.field.clone(), e.value.clone())
                .expect("known field");
            if old == e.value {
                continue;
            }
            if is_ref(r.kind, &e.field) {
                if !r.fields.values().any(|v| v == &old) {
                    r.deps.remove(&old);
                }
                r.deps.insert(e.value.clone());
            }
            ids.insert(r.id.clone());
            diffs.push(Difference {
                id: r.id.clone(),
                field: e.field.clone(),
                before: old,
                after: e.value.clone(),
            });
        }
        if diffs.is_empty() {
            return Err(state_error("no-change", "edits did not change any value"));
        }
        // A missing binding in an authored edit should name the actual field, not only
        // the derived dependency list. Preserve parser-level "deps" for unbound graph edges.
        for d in &diffs {
            let r = next.get(&d.id).expect("validated edit ID");
            if is_ref(r.kind, &d.field) && next.get(&d.after).is_none() {
                return Err(r.err(
                    "missing-dependency",
                    &d.field,
                    &format!("unresolved '{}'; previous revision retained", d.after),
                ));
            }
        }
        next.order()?;
        for r in next.records() {
            next.check(r)?;
        }
        let canonical = next.encode();
        if canonical.len() > super::MAX_BYTES {
            return Err(state_error(
                "too-large",
                "candidate exceeds source size budget",
            ));
        }
        // Require round-trip exactly through the authored format before exposing a candidate.
        Manifest::parse(&canonical)?;
        let affected = next.affected(&ids)?;
        let next_hash = digest(&next)?;
        diffs.sort_by(|a, b| (&a.id, &a.field).cmp(&(&b.id, &b.field)));
        Ok(Prepared {
            base,
            base_digest: base_digest.into(),
            manifest: next,
            digest: next_hash,
            diff: diffs,
            affected,
        })
    }
    pub fn apply(&mut self, p: &Prepared) -> Result<u64, Problem> {
        if p.base != self.generation || p.base_digest != self.active_digest {
            return Err(state_error(
                "conflict",
                "candidate base no longer matches; resnapshot before staging",
            ));
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| state_error("generation-exhausted", "new session required"))?;
        self.previous = Some((
            std::mem::replace(&mut self.active, p.manifest.clone()),
            std::mem::replace(&mut self.active_digest, p.digest.clone()),
        ));
        self.generation = generation;
        Ok(generation)
    }
    pub fn rollback(&mut self, expected: u64) -> Result<u64, Problem> {
        if expected != self.generation {
            return Err(state_error("conflict", "stale rollback request"));
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or_else(|| state_error("generation-exhausted", "new session required"))?;
        let (m, h) = self.previous.take().ok_or_else(|| {
            state_error("no-checkpoint", "no retained previous content generation")
        })?;
        self.active = m;
        self.active_digest = h;
        self.generation = generation;
        Ok(generation)
    }
    /// Explicit in-memory promotion only. Persist returned text atomically in the owning review host.
    pub fn promote(
        &mut self,
        expected: u64,
        expected_authored_digest: &str,
    ) -> Result<String, Problem> {
        if self.generation != expected || self.authored_digest != expected_authored_digest {
            return Err(state_error(
                "conflict",
                "active or authored base changed; merge independently",
            ));
        }
        let s = self.active.encode();
        self.authored = self.active.clone();
        self.authored_digest.clone_from(&self.active_digest);
        Ok(s)
    }
}
