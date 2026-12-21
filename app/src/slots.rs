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
fn head(dir: &Path) -> Result<u64> {
    let mut top = 0;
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
            top = top.max(value)
        }
    }
    Ok(top)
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
            let p = path(&dir, chosen);
            if p.is_symlink() {
                return Err("unexpected slot link".into());
            }
            decode(&read_capped(&p,32_768)?,chosen).map_err(|e|format!("{e} at generation {chosen}. Use --recover N to explicitly select a prior generation."))?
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
        if decode(&bytes, n)?.checkpoint() != world {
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
    let (mut c, mut recovered) = Slot::open(&dir, Some(1)).unwrap();
    for m in &moves[660..] {
        recovered.step(*m).unwrap();
    }
    assert_eq!(recovered.checkpoint(), world.checkpoint());
    assert_eq!(c.publish(&recovered), Ok(3));
    assert_eq!(fs::read(path(&dir, 2)).unwrap(), b"{");
    fs::remove_dir_all(dir).unwrap();
}
