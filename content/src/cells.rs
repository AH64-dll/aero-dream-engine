//! Bounded local residency for original scene-art cells. A generation lease cannot be evicted.
//! byte counters describe owned payloads, not RSS, GPU allocations or decode/upload work.
use crate::art::ArtPack;
use crate::k2::sha256;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};
#[derive(Debug, Clone, Default)]
pub struct Telemetry {
    pub loaded: u64,
    pub hits: u64,
    pub evicted: u64,
    pub reclaimed_bytes: u64,
    pub storage_bytes: u64,
    pub resident_bytes: usize,
    pub max_resident_bytes: usize,
    pub max_old_plus_staged_bytes: usize,
    pub storage_read_ns: u128,
    pub hash_check_ns: u128,
}
#[derive(Debug, Clone)]
pub struct CellData {
    pub id: String,
    pub generation: u64,
    pub files: BTreeMap<String, Vec<u8>>,
    pub bytes: usize,
}
struct Resident {
    data: Arc<CellData>,
    priority: i32,
    retiring: bool,
    last: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unload {
    Absent,
    Removed,
    Deferred(usize),
}
pub struct CellCache {
    root: PathBuf,
    sources: BTreeMap<String, String>,
    spec: BTreeMap<String, (i32, Vec<String>)>,
    limit: usize,
    counter: u64,
    lru: u64,
    active: BTreeMap<String, Resident>,
    stats: Telemetry,
}
impl CellCache {
    pub fn from_art(root: &Path, a: &ArtPack, max_bytes: usize) -> Result<Self, String> {
        let mut spec = BTreeMap::new();
        for c in &a.valley.cells {
            if c.files.is_empty()
                || c.files.iter().any(|p| {
                    !a.sources.contains_key(p)
                        || p.is_empty()
                        || !p
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
                        || p == "."
                        || p == ".."
                })
            {
                return Err("cell has unresolved file".into());
            }
            if spec
                .insert(c.id.clone(), (c.priority, c.files.clone()))
                .is_some()
            {
                return Err("duplicate cell".into());
            }
        }
        Ok(Self {
            root: root.to_path_buf(),
            sources: a.sources.clone(),
            spec,
            limit: max_bytes,
            counter: 0,
            lru: 0,
            active: BTreeMap::new(),
            stats: Telemetry::default(),
        })
    }
    pub fn telemetry(&self) -> &Telemetry {
        &self.stats
    }
    pub fn acquire(&mut self, id: &str) -> Result<Arc<CellData>, String> {
        self.lru = self.lru.checked_add(1).ok_or("lru exhausted")?;
        if let Some(cell) = self.active.get_mut(id) {
            if cell.retiring {
                return Err("cell pending retirement".into());
            }
            self.stats.hits += 1;
            cell.last = self.lru;
            return Ok(Arc::clone(&cell.data));
        }
        let (priority, files) = self.spec.get(id).ok_or("unknown cell")?.clone();
        let mut staging = BTreeMap::new();
        let mut footprint = 0usize;
        for file in files {
            let p = self.root.join(&file);
            let meta =
                fs::symlink_metadata(&p).map_err(|_| format!("missing cell file: {file}"))?;
            if !meta.is_file() || meta.len() > 1024 * 1024 {
                return Err("invalid cell file or size".into());
            }
            let n = meta.len() as usize;
            footprint = footprint.checked_add(n).ok_or("cell size overflow")?;
            if footprint > self.limit {
                return Err("cell larger than residency budget".into());
            }
            let start = std::time::Instant::now();
            let mut b = Vec::new();
            fs::File::open(&p)
                .map_err(|e| e.to_string())?
                .take(n as u64 + 1)
                .read_to_end(&mut b)
                .map_err(|e| e.to_string())?;
            self.stats.storage_read_ns += start.elapsed().as_nanos();
            self.stats.storage_bytes += b.len() as u64;
            self.stats.max_old_plus_staged_bytes = self
                .stats
                .max_old_plus_staged_bytes
                .max(self.stats.resident_bytes + footprint);
            let start = std::time::Instant::now();
            let ok = b.len() == n && sha256(&b) == self.sources[&file];
            self.stats.hash_check_ns += start.elapsed().as_nanos();
            if !ok {
                return Err(format!("source hash mismatch: {file}"));
            }
            if staging.insert(file, b).is_some() {
                return Err("duplicate file in cell".into());
            }
        }
        let mut reclaim: Vec<_> = self
            .active
            .iter()
            .filter(|(_, r)| {
                Arc::strong_count(&r.data) == 1 && (r.priority <= priority || r.retiring)
            })
            .map(|(id, r)| (r.priority, r.last, id.clone(), r.data.bytes))
            .collect();
        reclaim.sort();
        let mut pending = Vec::new();
        let mut used = self.stats.resident_bytes;
        for (_, _, id, n) in reclaim {
            if used + footprint <= self.limit {
                break;
            }
            used -= n;
            pending.push(id);
        }
        if used + footprint > self.limit {
            return Err("residency budget pinned or higher priority".into());
        }
        let gen = self
            .counter
            .checked_add(1)
            .ok_or("cell generation exhausted")?;
        for victim in pending {
            self.remove(&victim)
        }
        self.counter = gen;
        let cell = Arc::new(CellData {
            id: id.into(),
            generation: gen,
            files: staging,
            bytes: footprint,
        });
        self.active.insert(
            id.into(),
            Resident {
                data: Arc::clone(&cell),
                priority,
                retiring: false,
                last: self.lru,
            },
        );
        self.stats.resident_bytes += footprint;
        self.stats.max_resident_bytes =
            self.stats.max_resident_bytes.max(self.stats.resident_bytes);
        self.stats.loaded += 1;
        Ok(cell)
    }
    fn remove(&mut self, id: &str) {
        if let Some(old) = self.active.remove(id) {
            self.stats.resident_bytes -= old.data.bytes;
            self.stats.reclaimed_bytes += old.data.bytes as u64;
            self.stats.evicted += 1
        }
    }
    pub fn unload(&mut self, id: &str) -> Unload {
        if let Some(r) = self.active.get_mut(id) {
            let n = Arc::strong_count(&r.data) - 1;
            if n > 0 {
                r.retiring = true;
                return Unload::Deferred(n);
            }
            self.remove(id);
            Unload::Removed
        } else {
            Unload::Absent
        }
    }
    pub fn collect(&mut self) {
        let ids: Vec<_> = self
            .active
            .iter()
            .filter(|(_, r)| r.retiring && Arc::strong_count(&r.data) == 1)
            .map(|(k, _)| k.clone())
            .collect();
        for k in ids {
            self.remove(&k);
        }
    }
}
