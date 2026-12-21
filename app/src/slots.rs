//! A local slot is a directory of immutable generations. Publication is one no-replace
//! link. The highest committed generation is the head, so a killed writer leaves
//! either the previous head or the complete new one. Never select older progress silently.
use crate::persistence::{read_capped, write_save_new};
use aero_content::k2::sha256;
use aero_simulation::adventure::Adventure;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
const SCHEMA: &str = "aero-progress/1";
fn content() -> String {
    sha256(include_bytes!(
        "../../fixtures/gameplay/adventure/rooms.csv"
    ))
}
fn decode(bytes: &[u8], id: u64) -> Result<Adventure> {
    let j: Value = serde_json::from_slice(bytes).map_err(|_| "damaged slot")?;
    if j["format"] != SCHEMA || j["generation"] != id || j["layout"] != content() {
        return Err("incompatible progress format, generation or layout".into());
    }
    let state = j["state"].as_str().ok_or("missing state")?.as_bytes();
    if j["sha256"] != sha256(state) {
        return Err("corrupt progress".into());
    }
    let world = Adventure::restore(state).map_err(str::to_owned)?;
    if *world.active_rules().1 != aero_simulation::adventure::AdventureRules::authored() {
        return Err("different rule set, explicit migration required".into());
    }
    Ok(world)
}
fn path(dir: &Path, n: u64) -> PathBuf {
    dir.join(format!("progress-{n:020}.json"))
}
fn generations(dir: &Path) -> Result<Vec<u64>> {
    let mut ids = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let name = entry.map_err(|e| e.to_string())?.file_name();
        let name = name.to_string_lossy();
        if let Some(n) = name
            .strip_prefix("progress-")
            .and_then(|s| s.strip_suffix(".json"))
        {
            let value = n.parse::<u64>().map_err(|_| "invalid slot filename")?;
            if value == 0 || format!("{value:020}") != n {
                return Err("invalid generation".into());
            }
            ids.push(value)
        }
    }
    Ok(ids)
}
fn head(dir: &Path) -> Result<u64> {
    Ok(generations(dir)?.into_iter().max().unwrap_or(0))
}
const MAX_PROGRESS: u64 = 32768;
fn load(dir: &Path, id: u64) -> Result<Adventure> {
    let p = path(dir, id);
    if p.is_symlink() {
        return Err("unexpected slot link".into());
    }
    decode(&read_capped(&p, MAX_PROGRESS)?, id)
}
/// Inspect without opening a writer or falling back to another generation.
pub fn history(dir: &Path) -> Result<Vec<Value>> {
    let mut ids = generations(dir)?;
    ids.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ids
        .into_iter()
        .map(|id| match load(dir, id) {
            Ok(world) => {
                let v = world.view();
                json!({"generation":id,"tick":v.tick,"area":v.area,"hp":v.hp,"stamps":v.stamps})
            }
            Err(error) => json!({"generation":id,"error":error}),
        })
        .collect())
}
pub struct Slot {
    dir: PathBuf,
    generation: u64,
}
impl Slot {
    pub fn open(dir: &Path, recover: Option<u64>) -> Result<(Self, Adventure)> {
        let dir = dir
            .canonicalize()
            .map_err(|e| format!("choose an existing slot directory: {e}"))?;
        let generation = head(&dir)?;
        let chosen = recover.unwrap_or(generation);
        if chosen > generation || recover == Some(0) {
            return Err("unknown generation".into());
        }
        let a = if chosen == 0 {
            Adventure::new()
        } else {
            load(&dir, chosen).map_err(|e| format!("{e} at generation {chosen}. Check slot-history DIR and use --recover N to select a prior generation."))?
        };
        Ok((Self { dir, generation }, a))
    }
    pub fn publish(&mut self, a: &Adventure) -> Result<u64> {
        if self.generation != head(&self.dir)? {
            return Err("stale slot writer".into());
        }
        let n = self
            .generation
            .checked_add(1)
            .ok_or("generation exhausted")?;
        let world = a.checkpoint();
        let bytes=serde_json::to_vec(&json!({"format":SCHEMA,"generation":n,"layout":content(),
            "state":std::str::from_utf8(&world).map_err(|_|"invalid state")?,"sha256":sha256(&world)})).map_err(|e|e.to_string())?;
        if bytes.len() as u64 > MAX_PROGRESS || decode(&bytes, n)?.checkpoint() != world {
            return Err("progress verification failed".into());
        }
        write_save_new(&path(&self.dir, n), &bytes)?;
        self.generation = n;
        Ok(n)
    }
}

#[test]
fn stale_writer_torn_write_and_explicit_recovery() {
    let dir = std::env::temp_dir().join(format!("aero-slot-{}", crate::session_identity()));
    fs::create_dir(&dir).unwrap();
    let (mut a, mut world) = Slot::open(&dir, None).unwrap();
    let (mut b, _) = Slot::open(&dir, None).unwrap();
    let moves = aero_simulation::adventure::parse_adventure_input(crate::adventure::ROUTE).unwrap();
    for m in &moves[..660] {
        world.step(*m).unwrap();
    }
    assert_eq!(a.publish(&world), Ok(1));
    fs::write(dir.join(".aero-save-interrupted"), b"incomplete").unwrap();
    assert!(b.publish(&world).is_err());
    assert_eq!(
        Slot::open(&dir, None).unwrap().1.checkpoint(),
        world.checkpoint()
    );
    for m in &moves[660..] {
        world.step(*m).unwrap();
    }
    assert_eq!(a.publish(&world), Ok(2));
    assert_eq!(Slot::open(&dir, None).unwrap().1.view().stamps, 1);
    fs::write(path(&dir, 2), b"{").unwrap();
    assert!(Slot::open(&dir, None).is_err());
    let rows = history(&dir).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["generation"], 2);
    assert!(rows[0]["error"].is_string());
    assert_eq!(rows[1]["tick"], 660);
    assert!(Slot::open(&dir, None).is_err());
    let (mut c, mut recovered) = Slot::open(&dir, Some(1)).unwrap();
    for m in &moves[660..] {
        recovered.step(*m).unwrap();
    }
    assert_eq!(recovered.checkpoint(), world.checkpoint());
    assert_eq!(c.publish(&recovered), Ok(3));
    assert_eq!(fs::read(path(&dir, 2)).unwrap(), b"{");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn defeat_retry_and_single_reward_survive_generations() {
    use aero_simulation::adventure::{parse_adventure_input, AdventureInput};
    let dir = std::env::temp_dir().join(format!("aero-defeat-{}", crate::session_identity()));
    fs::create_dir(&dir).unwrap();
    let moves = parse_adventure_input(crate::adventure::ROUTE).unwrap();
    let (mut slot, mut a) = Slot::open(&dir, None).unwrap();
    for cmd in &moves[..660] {
        a.step(*cmd).unwrap();
    }
    assert_eq!(a.view().area, "lullaby");
    // Stand at the heart until the window closes and three slams land.
    for _ in 0..1000 {
        a.step(Default::default()).unwrap();
        if a.view().hp == 0 {
            break;
        }
    }
    assert_eq!(a.view().hp, 0);
    assert_eq!(a.view().prompt.as_deref(), Some("retry"));
    slot.publish(&a).unwrap();
    let mut b = Slot::open(&dir, None).unwrap().1;
    assert_eq!(a.view(), b.view());
    let mut retries = 0;
    for i in 0..610 {
        let cmd = AdventureInput {
            retry: i == 0,
            ..Default::default()
        };
        let events = a.step(cmd).unwrap();
        assert_eq!(events, b.step(cmd).unwrap());
        retries += events.iter().filter(|e| e.kind == "retry").count();
        if i == 0 {
            slot.publish(&b).unwrap();
            b = Slot::open(&dir, None).unwrap().1;
        }
        if retries > 0 {
            break;
        }
    }
    assert_eq!(retries, 1);
    assert_eq!(b.view().hp, 3);
    assert_eq!(b.view(), a.view());
    assert_eq!(b.view().stamps, 0);
    let mut winner = Adventure::new();
    let mut rewards = 0;
    for cmd in moves {
        let events = winner.step(cmd).unwrap();
        if events.iter().any(|e| e.kind == "stamp") {
            rewards += 1;
            slot.publish(&winner).unwrap();
            let restored = Slot::open(&dir, None).unwrap().1;
            assert_eq!(restored.view(), winner.view());
            winner = restored;
        }
    }
    assert_eq!(rewards, 1);
    for _ in 0..120 {
        let events = winner
            .step(AdventureInput {
                interact: true,
                retry: true,
                ..Default::default()
            })
            .unwrap();
        assert!(!events.iter().any(|e| e.kind == "stamp"));
    }
    assert_eq!(winner.view().stamps, 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn incompatible_progress_is_preserved_for_explicit_recovery() {
    let dir = std::env::temp_dir().join(format!("aero-schema-{}", crate::session_identity()));
    fs::create_dir(&dir).unwrap();
    let (mut slot, a) = Slot::open(&dir, None).unwrap();
    slot.publish(&a).unwrap();
    slot.publish(&a).unwrap();
    let last = path(&dir, 2);
    let raw = fs::read(&last).unwrap();
    for (key, value) in [
        ("format", json!("aero-progress/999")),
        ("layout", json!("other")),
        ("sha256", json!("bad")),
        ("generation", json!(3)),
    ] {
        let mut j: Value = serde_json::from_slice(&raw).unwrap();
        j[key] = value;
        let bytes = serde_json::to_vec(&j).unwrap();
        fs::write(&last, &bytes).unwrap();
        assert!(Slot::open(&dir, None).is_err());
        assert_eq!(Slot::open(&dir, Some(1)).unwrap().1.view(), a.view());
        assert_eq!(fs::read(&last).unwrap(), bytes);
    }
    fs::remove_dir_all(dir).unwrap();
}
