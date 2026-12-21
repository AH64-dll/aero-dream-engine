use std::{env, process};
fn main() {
    let a: Vec<_> = env::args().skip(1).collect();
    if a.first().is_some_and(|v| v == "gate") {
        let cwd = env!("CARGO_MANIFEST_DIR");
        let runner = std::path::Path::new(cwd).join("../gates/check.py");
        let rc = process::Command::new("python3")
            .arg(runner)
            .args(&a[1..])
            .status()
            .unwrap_or_else(|e| {
                eprintln!("gate driver: {e}");
                process::exit(2)
            });
        process::exit(rc.code().unwrap_or(2));
    }
    if a.as_slice() != ["probe", "G0"] {
        eprintln!(
            "usage: cargo xtask probe G0   # executable contract probes; not a gate signature"
        );
        process::exit(2)
    }
    type Probe = fn() -> Result<(), String>;
    let checks: [(&str, Probe); 6] = [
        ("A:K1", aero_kernel::g0_probe),
        ("B:K2", aero_content::g0_probe),
        ("C:K4", aero_presentation::g0_probe),
        ("D:K3", aero_simulation::g0_probe),
        ("E:K5", aero_dev::g0_probe),
        ("F:K6", aero_verification::g0_probe),
    ];
    let mut ok = true;
    for (k, f) in checks {
        match f() {
            Ok(()) => println!("{k} PASS"),
            Err(e) => {
                ok = false;
                eprintln!("{k} FAIL {e}")
            }
        }
    }
    if !ok {
        process::exit(1)
    }
}
