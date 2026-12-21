//! Product composition. The shared game is driven by the same fixed input path in headless + presentation.
use aero_content::{Manifest, LOBBY};
use aero_kernel::state::Runtime;
use sha2::{Digest, Sha256};
pub const DEMO: &str = include_str!("../../scenarios/lobby-normal.tsv");
pub fn startup() -> Result<(Manifest, Runtime), String> {
    let m = match (
        std::env::var_os("AERO_CONTENT_CACHE"),
        std::env::var_os("AERO_CONTENT_DIGEST"),
        std::env::var_os("AERO_CONTENT_SOURCE"),
    ) {
        (Some(cache), Some(d), None) => {
            let digest = d
                .to_str()
                .ok_or("content digest must be hexadecimal UTF-8")?;
            aero_content::cooker::load(std::path::Path::new(&cache), digest)
                .map_err(|e| e.to_string())?
        }
        (None, None, Some(file)) => {
            let bytes = persistence::read_capped(std::path::Path::new(&file), 4 * 1024 * 1024)?;
            Manifest::parse(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?
        }
        (None, None, None) => Manifest::parse(LOBBY).map_err(|e| e.to_string())?,
        _ => return Err("use one source manifest OR cache+digest together".into()),
    };
    startup_manifest(m)
}
pub fn startup_manifest(m: Manifest) -> Result<(Manifest, Runtime), String> {
    let normalized = m.encode();
    let identity = format!("{:x}", Sha256::digest(normalized.as_bytes()));
    aero_kernel::modules::resolve(&aero_kernel::modules::profile(cfg!(feature = "pbr")))
        .map_err(|e| e.to_string())?;
    let mut runtime = Runtime::new(AUTHORITY, &identity);
    runtime.world = aero_simulation::World::from_manifest(&m).map_err(|e| format!("{e:?}"))?;
    Ok((m, runtime))
}
#[cfg(feature = "pbr")]
pub mod graphics;
/// Build source/lock digest deliberately independent of headless-vs-rendered composition. Actual binary identity is a separate capture field.
pub const AUTHORITY: &str = env!("AERO_AUTHORITY");
pub fn binary_identity() -> &'static str {
    use std::io::Read;
    static H: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    H.get_or_init(|| {
        // Linux's process link opens the actual mapped native image even if a
        // newer download replaces the original pathname during a session.
        #[cfg(target_os = "linux")]
        let path = std::path::PathBuf::from("/proc/self/exe");
        #[cfg(not(target_os = "linux"))]
        let path = std::env::current_exe().expect("own image path");
        let mut f = std::fs::File::open(path).expect("read running executable");
        let mut h = Sha256::new();
        let mut b = [0; 65536];
        loop {
            let n = f.read(&mut b).expect("read running executable");
            if n == 0 {
                break;
            }
            h.update(&b[..n]);
        }
        format!("{:x}", h.finalize())
    })
}
pub fn session_identity() -> &'static str {
    use std::io::Read;
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let mut bytes = [0u8; 16];
        if std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .is_ok()
        {
            format!("{:x}", Sha256::digest(bytes))
        } else {
            format!("{}-{:?}", std::process::id(), std::time::SystemTime::now())
        }
    })
}

pub mod adventure;
pub mod camera;
pub mod persistence;

/// Identity of the exact authored action and clip records, plus their active revision.
pub fn rules_identity(m: &aero_content::Manifest, revision: u32) -> String {
    let records = m
        .records()
        .filter(|r| {
            matches!(
                r.kind,
                aero_content::Kind::Clip | aero_content::Kind::Attack
            )
        })
        .map(|r| (&r.id, &r.fields, &r.deps))
        .collect::<Vec<_>>();
    aero_content::k2::sha256(
        &serde_json::to_vec(&(revision, records)).expect("typed rule identity"),
    )
}
pub mod settings;
pub mod slots;
