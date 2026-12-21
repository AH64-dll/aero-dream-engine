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
    Rules,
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
fn counts(events: &[AdventureEvent]) -> BTreeMap<&str, i64> {
    let mut m = BTreeMap::new();
    for e in events {
        *m.entry(e.kind.as_str()).or_default() += 1;
    }
    m
}
struct Lab {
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
        Ok(())
    }
    fn request(&mut self, req: Request) -> Result<Value> {
        use Request::*;
        match req {
            Help => Ok(
                json!({"v":1,"ticks":self.inputs.len(),"input":self.input_hash,"build":aero_app::binary_identity(),"commands":["rules","scene","events","trial","verify","undo","redo","export"],"frame":cfg!(feature="pbr"),"events":Adventure::EVENT_KINDS,"history_limit":HISTORY,"example":{"op":"trial","base":self.revision,"moves":[{"id":"bell","x_mm":-2050,"z_mm":-2400,"snap_mm":50}],"checks":[{"kind":"stamp","count":1}],"commit":false}}),
            ),
            Rules => Ok(json!(self.current.rules)),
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
                let receipt = json!({"committed":commit,"fields":fields,"objects":ids,"candidate":candidate.final_hash,"event_count_delta":delta,"first_difference":{"before":self.current.events.get(first),"after":candidate.events.get(first)},"checked":observed});
                if commit {
                    if self.undo.len() >= HISTORY {
                        self.undo.remove(0);
                    }
                    self.undo.push(self.current.rules.clone());
                    self.redo.clear();
                    self.current = candidate;
                    self.revision += 1;
                }
                Ok(receipt)
            }
            Undo { base } | Redo { base } => {
                self.require(base)?;
                let (source, dest) = if matches!(req, Undo { .. }) {
                    (&mut self.undo, &mut self.redo)
                } else {
                    (&mut self.redo, &mut self.undo)
                };
                let next = Run::build(&self.inputs, source.last().ok_or("empty-history")?.clone())?;
                source.pop();
                dest.push(self.current.rules.clone());
                self.current = next;
                self.revision += 1;
                Ok(json!({"hash":self.current.final_hash}))
            }
            Export => Ok(
                json!([{"before_tick":1,"expected_revision":Adventure::new().active_rules().0,"rules":self.current.rules}]),
            ),
            #[cfg(feature = "pbr")]
            Frame { at, reduced } => {
                let w = self.current.at(&self.inputs, at)?;
                let scene = aero_app::adventure::scene_options(&w, &Default::default(), reduced)?;
                if self.gpu.is_none() {
                    let mut g = aero_presentation::pbr::OfflineRenderer::new(640, 360)?;
                    aero_app::adventure::install_art(&mut g)?;
                    self.gpu = Some(g);
                }
                let g = self.gpu.as_mut().unwrap();
                let cap = g.render_area(&scene, &w.view().area, reduced)?;
                cap.require(&scene.tag)?;
                Ok(
                    json!({"origin":"offscreen","size":[640,360],"tick":at,"reduced":reduced,"camera":"player","build":cap.tag.build,"content":cap.tag.content,"rule":cap.tag.rule,"shader":cap.tag.shader,"session":cap.tag.session,"rgba8":sha256(cap.pixels.as_flattened()),"driver":g.driver}),
                )
            }
        }
    }
}
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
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
        return Err("usage: aero-lab [INPUT.csv [RULES.json]]".into());
    }
    let inputs = parse_adventure_input(std::str::from_utf8(&input).map_err(|_| "input encoding")?)?;
    let current = Run::build(&inputs, rules)?;
    let mut lab = Lab {
        revision: 1,
        inputs,
        input_hash: sha256(&input),
        current,
        undo: vec![],
        redo: vec![],
        #[cfg(feature = "pbr")]
        gpu: None,
    };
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
