use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
fn paths(p: &Path, v: &mut Vec<PathBuf>) {
    if p.is_dir() {
        for a in fs::read_dir(p).unwrap() {
            paths(&a.unwrap().path(), v)
        }
    } else {
        v.push(p.to_owned())
    }
}
fn fingerprint(roots: &[&str]) -> String {
    let mut v = vec![];
    for r in roots {
        println!("cargo:rerun-if-changed={r}");
        paths(Path::new(r), &mut v)
    }
    v.sort();
    let mut h = Sha256::new();
    for p in v {
        let bytes = fs::read(&p).unwrap();
        h.update((p.as_os_str().len() as u64).to_be_bytes());
        h.update(p.to_string_lossy().as_bytes());
        h.update((bytes.len() as u64).to_be_bytes());
        h.update(bytes);
    }
    format!("{:x}", h.finalize())
}
fn main() {
    let rev = fingerprint(&[
        "../contracts/src",
        "../kernel/src",
        "../simulation/src",
        "../content/src",
        "../rules",
        "../fixtures/gameplay/adventure/rooms.csv",
        "../fixtures/content/src",
        "../Cargo.lock",
        "../app/src",
        "../app/build.rs",
    ]);
    let shaders = fingerprint(&[
        "../shaders",
        "../presentation/src",
        "../fixtures/content/cooked",
        "../Cargo.lock",
    ]);
    println!("cargo:rustc-env=AERO_AUTHORITY={rev}");
    println!("cargo:rustc-env=AERO_PRESENTATION={shaders}");
    println!("cargo:rerun-if-env-changed=TARGET");
    let _ = env::var("TARGET");
}
