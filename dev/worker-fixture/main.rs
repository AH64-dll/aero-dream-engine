//! Private worker side of K3. Only a fixed first-party library in its own
//! executable directory is supported; stdin can supply data, not code or paths.
use std::io::{self, Read, Write};
#[repr(C)]
struct Row {
    mask: u32,
    tick: u32,
    close: u32,
    hp: u32,
    damage: u32,
}
#[cfg(not(abi))]
fn run(rev: u32, rows: &[Row], out: &mut [u32]) -> bool {
    let vals = rows
        .iter()
        .map(|r| aero_simulation::RuleInput {
            mask: r.mask,
            tick: r.tick,
            closing: r.close,
            hp: r.hp,
            damage: r.damage,
        })
        .collect::<Vec<_>>();
    aero_simulation::apply_batch(rev, &vals, out).is_ok()
}
#[cfg(abi)]
mod isolated {
    use super::Row;
    use std::{
        ffi::{c_char, c_int, c_void, CString},
        os::unix::ffi::OsStrExt,
        sync::OnceLock,
    };
    #[link(name = "dl")]
    extern "C" {
        fn dlopen(p: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    }
    type Batch = unsafe extern "C" fn(u32, *const Row, *mut u32, usize) -> i32;
    static BATCH: OnceLock<Option<Batch>> = OnceLock::new();
    fn load() -> Option<Batch> {
        let dir = std::env::current_exe()
            .ok()?
            .parent()?
            .join("libaero_rules.so");
        let name = CString::new(dir.as_os_str().as_bytes()).ok()?;
        // Only locally compiled, digest-pinned test products; native third-party code is explicitly unsupported.
        unsafe {
            let h = dlopen(name.as_ptr(), 2);
            if h.is_null() {
                return None;
            }
            let desc = dlsym(h, c"aero_k3_descriptor_v1".as_ptr());
            let batch = dlsym(h, c"aero_k3_batch_v1".as_ptr());
            if desc.is_null() || batch.is_null() {
                return None;
            }
            let meta: unsafe extern "C" fn() -> u64 = std::mem::transmute(desc);
            if meta()
                != ((1u64 << 48) | (1u64 << 32) | ((std::mem::size_of::<Row>() as u64) << 16) | 1)
            {
                return None;
            }
            Some(std::mem::transmute::<*mut c_void, Batch>(batch))
        }
    }
    pub fn run(rev: u32, rows: &[Row], out: &mut [u32]) -> bool {
        match *BATCH.get_or_init(load) {
            Some(f) => unsafe { f(rev, rows.as_ptr(), out.as_mut_ptr(), rows.len()) == 0 },
            None => false,
        }
    }
}
#[cfg(abi)]
use isolated::run;
fn main() -> io::Result<()> {
    #[cfg(restore_trial)]
    {
        let p = std::env::current_exe()?
            .parent()
            .ok_or_else(|| io::Error::other("candidate directory missing"))?
            .join("world.checkpoint");
        let bytes = std::fs::read(p)?;
        if bytes.len() > 128 * 1024
            || aero_simulation::World::restore(&bytes)
                .map(|w| w.checkpoint() != bytes)
                .unwrap_or(true)
        {
            return Err(io::Error::other("checkpoint restore mismatch"));
        }
    }

    let mut i = io::stdin().lock();
    let mut o = io::stdout().lock();
    o.write_all(b"AEROK3\x01\x14")?;
    o.flush()?;
    loop {
        let mut h = [0u8; 20];
        match i.read_exact(&mut h) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(e) => return Err(e),
        }
        let u = |at: usize| u32::from_le_bytes(h[at..at + 4].try_into().unwrap());
        let (version, gen, rev, seq, n) = (u(0), u(4), u(8), u(12), u(16));
        if (cfg!(behavior_one) && rev != 1) || (cfg!(behavior_two) && rev != 2) {
            return Err(io::Error::other("native behavior revision mismatch"));
        }
        if version != 1
            || gen == 0
            || !(1..=2).contains(&rev)
            || seq == 0
            || !(1..=512).contains(&n)
        {
            return Err(io::Error::other("invalid envelope"));
        }
        let mut raw = vec![0u8; 20 * n as usize];
        i.read_exact(&mut raw)?;
        let mut rows = Vec::with_capacity(n as usize);
        for r in raw.chunks_exact(20) {
            let at = |a: usize| u32::from_le_bytes(r[a..a + 4].try_into().unwrap());
            rows.push(Row {
                mask: at(0),
                tick: at(4),
                close: at(8),
                hp: at(12),
                damage: at(16),
            })
        }
        let mut out = vec![0u32; n as usize];
        if !run(rev, &rows, &mut out) {
            return Err(io::Error::other("rule or descriptor rejected"));
        }
        o.write_all(&h)?;
        for x in out {
            o.write_all(&x.to_le_bytes())?
        }
        o.flush()?;
    }
}
