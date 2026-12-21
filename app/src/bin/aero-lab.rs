//! Developer-only local replay workbench. No arbitrary filesystem access from messages.
//! Evaluate each revision on the same immutable input stream. Scrub by restoring a
//! sparse checkpoint then advancing ordinary inputs. The new history publishes last.
use aero_app::{adventure::ROUTE, persistence::read_capped};
use aero_content::k2::sha256;
use aero_simulation::adventure::{
    parse_adventure_input, Adventure, AdventureEvent, AdventureInput, AdventureRules,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, BufRead, Read, Write},
    path::Path,
};
#[path = "lab/project.rs"]
mod project;
type Result<T> = std::result::Result<T, String>;
const STRIDE: usize = 120;
const LIMIT: usize = 16384;
const HISTORY: usize = 32;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Set {
    field: String,
    value: Value,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Move {
    id: String,
    x_mm: i32,
    z_mm: i32,
    #[serde(default)]
    snap_mm: Option<i32>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    kind: String,
    count: usize,
    #[serde(default)]
    subject: Option<String>,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Help,
    Bookmarks,
    Bookmark {
        base: u64,
        name: String,
        at: Option<usize>,
    },
    Rules,
    Deps {
        #[serde(default)]
        id: Option<String>,
    },
    Scene {
        at: usize,
        kind: Option<String>,
    },
    Events {
        from: Option<usize>,
        kind: Option<String>,
    },
    Verify {
        checks: Vec<Check>,
    },
    Trial {
        base: u64,
        #[serde(default)]
        set: Vec<Set>,
        #[serde(default)]
        moves: Vec<Move>,
        #[serde(default)]
        checks: Vec<Check>,
        #[serde(default)]
        commit: bool,
    },
    Undo {
        base: u64,
    },
    Redo {
        base: u64,
    },
    Export,
    #[cfg(feature = "pbr")]
    Frame {
        at: usize,
        #[serde(default)]
        pixels: bool,
        #[serde(default)]
        before: bool,
        #[serde(default)]
        reduced: bool,
    },
}
struct Run {
    rules: AdventureRules,
    checkpoints: Vec<Vec<u8>>,
    events: Vec<AdventureEvent>,
    final_hash: String,
}
impl Run {
    fn build(inputs: &[AdventureInput], rules: AdventureRules) -> Result<Self> {
        rules.check_placement_conflicts()?;
        let mut world = Adventure::new();
        world.commit_rules(world.active_rules().0, rules.clone())?;
        let mut checkpoints = vec![world.checkpoint()];
        let mut events = Vec::new();
        for (i, cmd) in inputs.iter().enumerate() {
            events.extend(world.step(*cmd)?);
            if (i + 1) % STRIDE == 0 {
                let bytes = world.checkpoint();
                world = Adventure::restore(&bytes)?;
                checkpoints.push(bytes);
            }
        }
        Ok(Self {
            rules,
            checkpoints,
            events,
            final_hash: sha256(&world.checkpoint()),
        })
    }
    fn at(&self, inputs: &[AdventureInput], at: usize) -> Result<Adventure> {
        if at > inputs.len() {
            return Err("tick-out-of-range".into());
        }
        let mut w = Adventure::restore(&self.checkpoints[at / STRIDE])?;
        for cmd in &inputs[(at / STRIDE) * STRIDE..at] {
            w.step(*cmd)?;
        }
        Ok(w)
    }
    fn check(&self, checks: &[Check]) -> Result<Value> {
        if checks.len() > 32 {
            return Err("check-budget".into());
        }
        let mut observed = Vec::new();
        for c in checks {
            if !Adventure::EVENT_KINDS.contains(&c.kind.as_str())
                || c.kind.len() > 64
                || c.subject.as_ref().is_some_and(|s| s.len() > 64)
            {
                return Err("invalid-event".into());
            }
            let count = self
                .events
                .iter()
                .filter(|e| e.kind == c.kind && c.subject.as_ref().is_none_or(|s| e.subject == *s))
                .count();
            if count != c.count {
                return Err(format!("{} expected {} observed {count}", c.kind, c.count));
            }
            observed.push(count);
        }
        Ok(json!(observed))
    }
}
fn snap(n: i32, grid: i32) -> Result<i32> {
    if !(1..=1000).contains(&grid) || !(-10000..=10000).contains(&n) {
        return Err("bad-grid-or-position".into());
    }
    Ok(((n.abs() + grid / 2) / grid) * grid * n.signum())
}
fn dependency_edges(
    id: &str,
    kind: &str,
) -> (
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
) {
    match kind {
        "valve" => (
            &[],
            &["drain", "lab-door"],
            &["use_radius_mm", "exit_fade_ticks"],
        ),
        "desk" => (
            &[],
            &["gravity-console", "lab-door"],
            &["desk_delay_ticks", "scatter_ticks", "effect_seed"],
        ),
        "switch" => (
            &["desk"],
            &["lab-door"],
            &["flip_delay_ticks", "gravity_per_tick"],
        ),
        "memory" => (
            &[],
            &["television", "reading-seat", "sofa"],
            &["use_radius_mm", "first_memory_x_offset_mm"],
        ),
        "seat" => (&[], &["television"], &["seat_camera_lift_mm"]),
        "tuner" => (
            &[
                "amber-memory",
                "river-memory",
                "park-memory",
                "evening-memory",
                "porch-memory",
                "rain-memory",
            ],
            &["sofa"],
            &["tv_hum_millidb"],
        ),
        "toy" => (
            &[],
            &["lullaby-heart", "arcade-gate"],
            &["gather_ticks", "open_ticks"],
        ),
        "enemy" => (
            &["bell", "kite", "top", "doll", "moon"],
            &["arcade-gate"],
            &[
                "slam_warn_tick",
                "slam_impact_tick",
                "hit_begin",
                "hit_end",
                "recovery",
                "retry_delay_ticks",
            ],
        ),
        "beacon" if id == "horizon" => (&["return"], &[], &[]),
        "beacon" => (&[], &["return"], &["use_radius_mm"]),
        "portal" => (&[], &[], &["exit_fade_ticks"]),
        _ => (&[], &[], &[]),
    }
}
fn rule_affected_objects(field: &str) -> &'static [&'static str] {
    match field {
        "slam_warn_tick" | "slam_impact_tick" | "hit_begin" | "hit_end" | "recovery"
        | "retry_delay_ticks" => &["lullaby-heart", "arcade-gate"],
        "gather_ticks" | "open_ticks" => &["bell", "kite", "top", "doll", "moon", "lullaby-heart"],
        "desk_delay_ticks" | "scatter_ticks" | "effect_seed" => &["desk"],
        "flip_delay_ticks" | "gravity_per_tick" => &["gravity-console", "lab-door"],
        "first_memory_x_offset_mm" => &["amber-memory", "television"],
        "seat_camera_lift_mm" => &["reading-seat", "television"],
        "tv_hum_millidb" => &["television", "sofa"],
        "exit_fade_ticks" => &["drain", "lab-door"],
        "use_radius_mm" => &[
            "east-valve",
            "west-valve",
            "central-valve",
            "drain",
            "green",
            "blue",
            "apricot",
        ],
        _ => &[],
    }
}
fn counts(events: &[AdventureEvent]) -> BTreeMap<&str, i64> {
    let mut m = BTreeMap::new();
    for e in events {
        *m.entry(e.kind.as_str()).or_default() += 1;
    }
    m
}
struct Lab {
    project: Option<project::Project>,
    bookmarks: BTreeMap<String, usize>,
    revision: u64,
    inputs: Vec<AdventureInput>,
    input_hash: String,
    current: Run,
    undo: Vec<AdventureRules>,
    redo: Vec<AdventureRules>,
    #[cfg(feature = "pbr")]
    gpu: Option<aero_presentation::pbr::OfflineRenderer>,
}
impl Lab {
    fn require(&self, base: u64) -> Result<()> {
        if self.revision != base {
            return Err("stale-base".into());
        }
        if let Some(project) = &self.project {
            project.require(base)?;
        }
        Ok(())
    }
    fn apply(
        &mut self,
        next: Run,
        undo: Vec<AdventureRules>,
        redo: Vec<AdventureRules>,
    ) -> Result<()> {
        let revision = self.revision.checked_add(1).ok_or("revision exhausted")?;
        if let Some(project) = &mut self.project {
            project.save(
                revision,
                &self.input_hash,
                &next,
                &undo,
                &redo,
                &self.bookmarks,
            )?;
        }
        self.revision = revision;
        self.current = next;
        self.undo = undo;
        self.redo = redo;
        Ok(())
    }
    fn request(&mut self, req: Request) -> Result<Value> {
        use Request::*;
        match req {
            Help => Ok(
                json!({"v":1,"ticks":self.inputs.len(),"input":self.input_hash,"build":aero_app::binary_identity(),"commands":["rules","deps","scene","events","trial","verify","undo","redo","export","bookmarks","bookmark"],"persistent":self.project.is_some(),"undo":self.undo.len(),"redo":self.redo.len(),"frame":cfg!(feature="pbr"),"events":Adventure::EVENT_KINDS,"history_limit":HISTORY,"example":{"op":"trial","base":self.revision,"moves":[{"id":"bell","x_mm":-2050,"z_mm":-2400,"snap_mm":50}],"checks":[{"kind":"stamp","count":1}],"commit":false}}),
            ),
            Bookmarks => Ok(json!(self.bookmarks)),
            Bookmark { base, name, at } => {
                self.require(base)?;
                if !project::valid_name(&name) {
                    return Err("invalid bookmark name".into());
                }
                let mut next = self.bookmarks.clone();
                if let Some(t) = at {
                    if t > self.inputs.len() {
                        return Err("tick-out-of-range".into());
                    }
                    next.insert(name, t);
                } else {
                    next.remove(&name);
                }
                if next.len() > 32 || next == self.bookmarks {
                    return Err("bookmark limit or no change".into());
                }
                let revision = base.checked_add(1).ok_or("revision exhausted")?;
                if let Some(project) = &mut self.project {
                    project.save(
                        revision,
                        &self.input_hash,
                        &self.current,
                        &self.undo,
                        &self.redo,
                        &next,
                    )?;
                }
                self.revision = revision;
                self.bookmarks = next;
                Ok(json!(self.bookmarks))
            }
            Rules => Ok(json!(self.current.rules)),
            Deps { id } => {
                let mut entries = Vec::new();
                let mut seen = BTreeSet::new();
                let rules_sha =
                    sha256(&serde_json::to_vec(&self.current.rules).map_err(|e| e.to_string())?);
                let mut all_objects = Vec::new();
                for tick in [0usize, 140, 325, 530, 1145, 1285] {
                    if tick <= self.inputs.len() {
                        let w = self.current.at(&self.inputs, tick)?;
                        let area = w.view().area;
                        for o in w.objects() {
                            if seen.insert(o.id.clone()) {
                                all_objects.push((area.clone(), o));
                            }
                        }
                    }
                }
                for (area, o) in &all_objects {
                    if id.as_ref().is_some_and(|want| want != &o.id) {
                        continue;
                    }
                    let (depends_on, affects, rule_fields) = dependency_edges(&o.id, &o.kind);
                    entries.push(json!({
                        "id": o.id,
                        "area": area,
                        "kind": o.kind,
                        "source_fixture": "fixtures/gameplay/adventure/rooms.csv",
                        "depends_on": depends_on,
                        "affects": affects,
                        "rule_fields": rule_fields,
                    }));
                }
                if id.is_some() && entries.is_empty() {
                    return Err("unknown-object".into());
                }
                Ok(json!({
                    "source": "fixtures/gameplay/adventure/rooms.csv",
                    "project_revision": self.revision,
                    "rules_sha256": rules_sha,
                    "input_sha256": self.input_hash,
                    "objects": entries,
                }))
            }
            Scene { at, kind } => {
                let w = self.current.at(&self.inputs, at)?;
                let mut objects = w.objects();
                objects.retain(|o| kind.as_ref().is_none_or(|k| o.kind == *k));
                Ok(
                    json!({"state":w.view(),"objects_mm":objects,"checkpoint":sha256(&w.checkpoint())}),
                )
            }
            Events { from, kind } => {
                let start = from.unwrap_or(0);
                let page: Vec<_> = self
                    .current
                    .events
                    .iter()
                    .enumerate()
                    .skip(start)
                    .filter(|(_, e)| kind.as_ref().is_none_or(|k| e.kind == *k))
                    .take(25)
                    .collect();
                Ok(
                    json!({"rows":page.iter().take(24).map(|(_,e)|e).collect::<Vec<_>>(),"next":page.get(24).map(|(i,_)|*i)}),
                )
            }
            Verify { checks } => {
                let observed = self.current.check(&checks)?;
                let mut fresh = Adventure::new();
                fresh.commit_rules(fresh.active_rules().0, self.current.rules.clone())?;
                let mut events = Vec::new();
                for cmd in &self.inputs {
                    events.extend(fresh.step(*cmd)?);
                }
                if events != self.current.events
                    || sha256(&fresh.checkpoint()) != self.current.final_hash
                {
                    return Err("replay-diverged".into());
                }
                Ok(
                    json!({"uninterrupted_matches":true,"events":counts(&events),"checked":observed,"final":fresh.view(),"hash":self.current.final_hash}),
                )
            }
            Trial {
                base,
                set,
                moves,
                checks,
                commit,
            } => {
                self.require(base)?;
                if !(1..=32).contains(&(set.len() + moves.len())) {
                    return Err("edit-budget".into());
                }
                let mut fields = BTreeSet::new();
                let mut r = json!(self.current.rules);
                for change in set {
                    if change.field == "placements" || !fields.insert(change.field.clone()) {
                        return Err("duplicate-or-reserved-field".into());
                    }
                    let slot = r.get_mut(&change.field).ok_or("unknown-rule")?;
                    *slot = change.value;
                }
                let mut rules: AdventureRules =
                    serde_json::from_value(r).map_err(|_| "invalid-rule-type")?;
                let mut ids = BTreeSet::new();
                for m in moves {
                    if !ids.insert(m.id.clone()) {
                        return Err("duplicate-object".into());
                    }
                    let grid = m.snap_mm.unwrap_or(1);
                    rules
                        .placements
                        .insert(m.id, [snap(m.x_mm, grid)?, snap(m.z_mm, grid)?]);
                }
                if rules == self.current.rules {
                    return Err("no-change".into());
                }
                let candidate = Run::build(&self.inputs, rules)?;
                let observed = candidate.check(&checks)?;
                let mut delta = counts(&candidate.events);
                for (k, v) in counts(&self.current.events) {
                    *delta.entry(k).or_default() -= v;
                }
                delta.retain(|_, v| *v != 0);
                let first = self
                    .current
                    .events
                    .iter()
                    .zip(&candidate.events)
                    .take_while(|(a, b)| a == b)
                    .count();
                let mut affected = BTreeSet::new();
                for obj in &ids {
                    affected.insert(obj.clone());
                    let kind = match obj.as_str() {
                        "east-valve" | "west-valve" | "central-valve" => "valve",
                        "bell" | "kite" | "top" | "doll" | "moon" => "toy",
                        "green" | "blue" | "apricot" => "beacon",
                        _ if obj.ends_with("-memory") => "memory",
                        _ => "",
                    };
                    let (_, downstream, _) = dependency_edges(obj, kind);
                    for d in downstream {
                        affected.insert((*d).to_string());
                    }
                }
                for f in &fields {
                    for d in rule_affected_objects(f) {
                        affected.insert((*d).to_string());
                    }
                }
                let receipt = json!({"committed":commit,"fields":fields,"objects":ids,"affected_objects":affected,"candidate":candidate.final_hash,"event_count_delta":delta,"first_difference":{"before":self.current.events.get(first),"after":candidate.events.get(first)},"checked":observed});
                if commit {
                    let mut undo = self.undo.clone();
                    if undo.len() >= HISTORY {
                        undo.remove(0);
                    }
                    undo.push(self.current.rules.clone());
                    self.apply(candidate, undo, Vec::new())?;
                }
                Ok(receipt)
            }
            Undo { base } | Redo { base } => {
                self.require(base)?;
                let mut undo = self.undo.clone();
                let mut redo = self.redo.clone();
                let (source, dest) = if matches!(req, Undo { .. }) {
                    (&mut undo, &mut redo)
                } else {
                    (&mut redo, &mut undo)
                };
                let next = Run::build(&self.inputs, source.pop().ok_or("empty-history")?)?;
                dest.push(self.current.rules.clone());
                self.apply(next, undo, redo)?;
                Ok(json!({"hash":self.current.final_hash}))
            }
            Export => Ok(
                json!([{"before_tick":1,"expected_revision":Adventure::new().active_rules().0,"rules":self.current.rules}]),
            ),
            #[cfg(feature = "pbr")]
            Frame {
                at,
                reduced,
                pixels,
                before,
            } => {
                self.require(self.revision)?;
                let prior;
                let run = if before {
                    prior = Run::build(
                        &self.inputs,
                        self.undo.last().ok_or("empty-history")?.clone(),
                    )?;
                    &prior
                } else {
                    &self.current
                };
                let w = run.at(&self.inputs, at)?;
                let scene = aero_app::adventure::scene_options(&w, &Default::default(), reduced)?;
                if self.gpu.is_none() {
                    let mut g = aero_presentation::pbr::OfflineRenderer::new(640, 360)?;
                    aero_app::adventure::install_art(&mut g)?;
                    self.gpu = Some(g);
                }
                let g = self.gpu.as_mut().unwrap();
                let cap = g.render_area(&scene, &w.view().area, reduced)?;
                cap.require(&scene.tag)?;
                let mut response = json!({"origin":"offscreen","before":before,"input":self.input_hash,"project_revision":self.revision,"size":[640,360],"tick":at,"reduced":reduced,"camera":"player","build":cap.tag.build,"content":cap.tag.content,"rule":cap.tag.rule,"shader":cap.tag.shader,"session":cap.tag.session,"rgba8":sha256(cap.pixels.as_flattened()),"driver":g.driver});
                if pixels {
                    use std::fmt::Write as _;
                    let data = cap.ppm();
                    let mut hex = String::with_capacity(data.len() * 2);
                    for byte in data {
                        write!(&mut hex, "{byte:02x}").unwrap();
                    }
                    response["ppm_hex"] = Value::String(hex);
                }
                Ok(response)
            }
        }
    }
}
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    #[cfg(feature = "desktop")]
    let playtest = if args.peek().is_some_and(|arg| arg == "--playtest") {
        args.next();
        let revision = args
            .next()
            .and_then(|v| v.to_str()?.parse::<u64>().ok())
            .ok_or("expected project revision")?;
        let at = args
            .next()
            .and_then(|v| v.to_str()?.parse::<usize>().ok())
            .ok_or("expected replay tick")?;
        Some((revision, at))
    } else {
        None
    };
    let project_dir = if args.peek().is_some_and(|arg| arg == "--project") {
        args.next();
        Some(args.next().ok_or("expected project directory")?)
    } else {
        None
    };
    let input = if let Some(file) = args.next() {
        read_capped(Path::new(&file), 2_000_000)?
    } else {
        ROUTE.as_bytes().to_owned()
    };
    let rules = if let Some(file) = args.next() {
        serde_json::from_slice(&read_capped(Path::new(&file), 8192)?)
            .map_err(|_| "invalid rules")?
    } else {
        AdventureRules::authored()
    };
    if args.next().is_some() {
        return Err("usage: aero-lab [--project DIR] [INPUT.csv [RULES.json]]".into());
    }
    let inputs = parse_adventure_input(std::str::from_utf8(&input).map_err(|_| "input encoding")?)?;
    let current = Run::build(&inputs, rules)?;
    let mut lab = Lab {
        project: None,
        bookmarks: BTreeMap::new(),
        revision: 1,
        inputs,
        input_hash: sha256(&input),
        current,
        undo: vec![],
        redo: vec![],
        #[cfg(feature = "pbr")]
        gpu: None,
    };
    if let Some(dir) = project_dir {
        lab.project = Some(project::Project::open(Path::new(&dir), &mut lab)?);
    }
    #[cfg(feature = "desktop")]
    if let Some((revision, at)) = playtest {
        lab.require(revision)?;
        let world = lab.current.at(&lab.inputs, at)?;
        eprintln!(
            "Playtest r{revision} / tick {at} / state {}",
            sha256(&world.checkpoint())
        );
        return aero_app::adventure::playtest(world, revision);
    }
    let mut stdin = io::stdin().lock();
    let mut out = io::stdout().lock();
    loop {
        let mut line = Vec::new();
        let n = stdin
            .by_ref()
            .take(LIMIT as u64 + 1)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        let result = if n > LIMIT {
            if !line.ends_with(b"\n") {
                stdin.skip_until(b'\n').map_err(|e| e.to_string())?;
            }
            Err("request-too-large".into())
        } else {
            serde_json::from_slice(&line)
                .map_err(|_| "invalid-request".into())
                .and_then(|r| lab.request(r))
        };
        let mut receipt = match result {
            Ok(data) => json!({"ok":true,"result":data}),
            Err(error) => json!({"ok":false,"error":error}),
        };
        receipt["revision"] = lab.revision.into();
        writeln!(out, "{receipt}")
            .and_then(|_| out.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
