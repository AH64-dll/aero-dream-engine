//! Immutable project revisions. Only the command line grants a storage directory.
//! Each file contains bounded undo and redo stacks and can be opened independently.
use super::*;
use aero_app::persistence::write_save_new;
use serde::Serialize;
use std::{fs, path::PathBuf};

const MAX_BYTES: u64 = 512 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    format: String,
    input: String,
    base: String,
    revision: u64,
    current: AdventureRules,
    final_hash: String,
    undo: Vec<AdventureRules>,
    redo: Vec<AdventureRules>,
    bookmarks: BTreeMap<String, usize>,
}

pub(super) struct Project {
    dir: PathBuf,
    digest: String,
    base: String,
}
impl Project {
    fn path(&self, revision: u64) -> PathBuf {
        self.dir.join(format!("revision-{revision:020}.json"))
    }
    fn latest(&self) -> Result<u64> {
        let mut head = 0;
        for entry in fs::read_dir(&self.dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(rest) = name.strip_prefix("revision-") {
                let n = rest
                    .strip_suffix(".json")
                    .and_then(|x| x.parse::<u64>().ok())
                    .ok_or("malformed project revision")?;
                if n == 0
                    || entry.path() != self.path(n)
                    || !entry.file_type().map_err(|e| e.to_string())?.is_file()
                {
                    return Err("invalid project revision".into());
                }
                head = head.max(n);
            }
        }
        Ok(head)
    }
    pub(super) fn require(&self, rev: u64) -> Result<()> {
        if self.latest()? != rev || sha256(&read_capped(&self.path(rev), MAX_BYTES)?) != self.digest
        {
            return Err("stale-project: reopen before editing".into());
        }
        Ok(())
    }
    pub(super) fn save(
        &mut self,
        rev: u64,
        input: &str,
        run: &Run,
        undo: &[AdventureRules],
        redo: &[AdventureRules],
        bookmarks: &BTreeMap<String, usize>,
    ) -> Result<()> {
        let snapshot = Snapshot {
            format: "aero-lab/1".into(),
            input: input.into(),
            base: self.base.clone(),
            revision: rev,
            current: run.rules.clone(),
            final_hash: run.final_hash.clone(),
            undo: undo.to_vec(),
            redo: redo.to_vec(),
            bookmarks: bookmarks.clone(),
        };
        let bytes = serde_json::to_vec(&snapshot).map_err(|e| e.to_string())?;
        let digest = sha256(&bytes);
        let raw = serde_json::to_vec(&json!({"sha256":digest,"project":snapshot}))
            .map_err(|e| e.to_string())?;
        if raw.len() as u64 > MAX_BYTES {
            return Err("project too large".into());
        }
        if rev > 1 {
            self.require(rev - 1)?;
        }
        write_save_new(&self.path(rev), &raw)?;
        self.digest = sha256(&raw);
        Ok(())
    }
    pub(super) fn open(path: &Path, lab: &mut Lab) -> Result<Self> {
        let dir = path
            .canonicalize()
            .map_err(|e| format!("choose an existing project directory: {e}"))?;
        let base = sha256(
            &serde_json::to_vec(&(
                include_str!("../../../../fixtures/gameplay/adventure/rooms.csv"),
                &lab.current.rules,
            ))
            .unwrap(),
        );
        let mut project = Self {
            dir,
            digest: String::new(),
            base,
        };
        let rev = project.latest()?;
        if rev == 0 {
            project.save(1, &lab.input_hash, &lab.current, &[], &[], &lab.bookmarks)?;
            return Ok(project);
        }
        let raw = read_capped(&project.path(rev), MAX_BYTES)?;
        let mut doc: Value = serde_json::from_slice(&raw).map_err(|_| "damaged project")?;
        let snapshot: Snapshot =
            serde_json::from_value(doc["project"].take()).map_err(|_| "invalid project schema")?;
        if doc["sha256"] != sha256(&serde_json::to_vec(&snapshot).unwrap())
            || snapshot.revision != rev
            || snapshot.format != "aero-lab/1"
            || snapshot.undo.len() + snapshot.redo.len() > HISTORY
            || snapshot.bookmarks.len() > 32
        {
            return Err("invalid project revision or checksum".into());
        }
        if snapshot.input != lab.input_hash || snapshot.base != project.base {
            return Err("project needs the same input, room layout and initial rules".into());
        }
        if snapshot
            .bookmarks
            .iter()
            .any(|(name, t)| !valid_name(name) || *t > lab.inputs.len())
        {
            return Err("invalid project bookmark".into());
        }
        for rules in snapshot.undo.iter().chain(&snapshot.redo) {
            rules.check_placement_conflicts()?;
            let mut world = Adventure::new();
            world.commit_rules(world.active_rules().0, rules.clone())?;
        }
        let run = Run::build(&lab.inputs, snapshot.current)?;
        if run.final_hash != snapshot.final_hash {
            return Err("project replay changed: check engine version".into());
        }
        lab.current = run;
        lab.undo = snapshot.undo;
        lab.redo = snapshot.redo;
        lab.revision = rev;
        lab.bookmarks = snapshot.bookmarks;
        project.digest = sha256(&raw);
        Ok(project)
    }
}
pub(super) fn valid_name(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 64 && !s.chars().any(char::is_control)
}
