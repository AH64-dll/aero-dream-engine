use aero_app::persistence::{preflight_distinct, read_capped};
use aero_app::{startup, DEMO};
use aero_kernel::state::parse_actions;
#[cfg(feature = "desktop")]
use aero_kernel::state::{Edge, Runtime};
use serde_json::json;
use std::{env, fs, path::Path};
fn err<T: std::fmt::Display>(e: T) -> String {
    e.to_string()
}
fn main() {
    if let Err(e) = run() {
        eprintln!("aero-app: {e}");
        std::process::exit(2)
    }
}
fn run() -> Result<(), String> {
    let a = env::args_os()
        .skip(1)
        .map(|v| {
            v.into_string()
                .map_err(|_| "command arguments must be UTF-8")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mode = a
        .first()
        .map(String::as_str)
        .unwrap_or(if cfg!(feature = "desktop") {
            "adventure"
        } else {
            "demo"
        });
    if matches!(mode, "--help" | "help" | "-h") {
        println!("Aero Dream | standalone test game\n  aero-dream slot-history DIR\n  aero-dream adventure [--settings JSON | --preferences JSON] [--slot DIR [--recover N]] [--size WIDTHxHEIGHT] [--present auto|direct|copy] [--vsync] [--uncapped] [--trace NEW.csv] [--save NEW] [--load FILE] [--record NEW.csv] [--replay CSV --stop TICK] [--reduced-motion]\n  aero-dream adventure-demo [--input CSV] [--render --out NEWDIR] [--reduced-motion] [--load FILE] [--until TICK] [--save NEW]\n  aero-dream play [--record NEW.tsv | --replay TSV] [--stop TICK]  (calibration lobby, graphical build)\n  aero-dream demo [--input TSV] [--ticks N] [--save NEW] [--load FILE] [--trace NEW] [--capture NEW.ppm --at TICK]\n  aero-dream inspect  (startup graph and content count)\n  aero-dream import-standalone-v2 OLD_RAW.json NEW_SAVE.json  (supported standalone v2 saves only)");
        return Ok(());
    }
    if mode == "slot-history" {
        if a.len() != 2 {
            return Err("usage: slot-history DIR".into());
        }
        println!("{}", json!(aero_app::slots::history(Path::new(&a[1]))?));
        return Ok(());
    }
    if mode == "import-standalone-v2" {
        return aero_app::adventure::import_v2(&a[1..]);
    }
    if mode == "adventure-demo" {
        return aero_app::adventure::rehearse(a.get(1..).unwrap_or(&[]));
    }
    if mode == "adventure" {
        #[cfg(feature = "desktop")]
        {
            return aero_app::adventure::play(a.get(1..).unwrap_or(&[]));
        }
        #[cfg(not(feature = "desktop"))]
        {
            return Err("build --features desktop for interactive game; use adventure-demo for ordinary recorded route".into());
        }
    }
    let (m, mut r) = startup()?;
    if mode == "inspect" {
        println!(
            "{} content records; startup={:?}",
            m.records().count(),
            aero_kernel::modules::resolve(&aero_kernel::modules::profile(cfg!(feature = "pbr")))
        );
        return Ok(());
    }
    if mode == "play" {
        #[cfg(feature = "desktop")]
        {
            return play(&m, &mut r, a.get(1..).unwrap_or(&[]));
        }
        #[cfg(not(feature = "desktop"))]
        {
            return Err("desktop renderer not compiled; build with --features desktop".into());
        }
    }
    if mode != "demo" {
        return Err(format!("unknown player command {mode}"));
    }
    let mut ticks = 95u64;
    let mut script = None;
    let mut save = None;
    let mut load = None;
    let mut trace = None;
    let mut capture = None;
    let mut cap_at = None;
    let mut seen = std::collections::BTreeSet::new();
    for x in a.get(1..).unwrap_or(&[]).chunks(2) {
        if x.len() != 2 {
            return Err(format!("missing value: {}", x[0]));
        }
        if !seen.insert(&x[0]) {
            return Err(format!("duplicate option {}", x[0]));
        }
        match x[0].as_str() {
            "--input" => script = Some(&x[1]),
            "--save" => save = Some(&x[1]),
            "--load" => load = Some(&x[1]),
            "--trace" => trace = Some(&x[1]),
            "--capture" => capture = Some(&x[1]),
            "--ticks" => ticks = x[1].parse().map_err(err)?,
            "--at" => cap_at = Some(x[1].parse::<u64>().map_err(err)?),
            s => return Err(format!("unknown option {s}")),
        }
    }
    if ticks == 0 || ticks > 100_000 {
        return Err("ticks must be 1..100000".into());
    }
    if cap_at.is_some() && capture.is_none() {
        return Err("--at requires --capture".into());
    }
    preflight_distinct([save, trace, capture].into_iter().flatten().map(Path::new))?;
    if let Some(f) = load {
        r.restore(&read_capped(Path::new(f), 2_000_000)?)
            .map_err(err)?;
    }
    if script.is_some() || load.is_none() {
        let text = match script {
            Some(f) => String::from_utf8(read_capped(Path::new(f), 1_000_000)?).map_err(err)?,
            None => DEMO.to_string(),
        };
        for e in parse_actions(&text).map_err(err)? {
            r.schedule(e).map_err(err)?;
        }
    }
    let initial = r.world.view().tick;
    let last = initial
        .checked_add(ticks)
        .filter(|t| *t < u64::MAX - 1)
        .ok_or("simulation tick range exhausted")?;
    let at = cap_at.unwrap_or(last);
    if capture.is_some() && (at <= initial || at > last) {
        return Err("capture tick outside run".into());
    }
    #[cfg(not(feature = "pbr"))]
    if capture.is_some() {
        return Err(
            "headless build cannot produce visual evidence; build with --features pbr".into(),
        );
    }
    #[cfg(feature = "pbr")]
    let mut render = if capture.is_some() {
        Some(aero_presentation::pbr::OfflineRenderer::new(640, 360)?)
    } else {
        None
    };
    #[cfg(feature = "pbr")]
    let asset_hash = aero_content::k2::sha256(m.encode().as_bytes());
    let mut log = trace.map(create).transpose()?;
    use std::io::Write;
    let mut count = 0;
    for _ in 0..ticks {
        let s = r.tick().map_err(err)?;
        count += s.events.len();
        if let Some(w) = &mut log {
            writeln!(w,"{}",json!({"tick":s.state.tick,"x_mm":s.state.x_mm,"z_mm":s.state.z_mm,"facing":s.state.facing,"valve":s.state.valve,"hp":s.state.target_hp,"stage":s.state.stage,"hash":s.hash,"events":s.events.iter().map(|e|json!({"ord":e.ordinal,"kind":format!("{:?}",e.event)})).collect::<Vec<_>>()})).map_err(err)?;
        }
        #[cfg(feature = "pbr")]
        if let (Some(path), Some(renderer)) = (capture, render.as_mut()) {
            if s.state.tick == at {
                let v = aero_app::graphics::view(&m, &s.state, s.state.tick, &asset_hash)?;
                let c = renderer.render(&v)?;
                c.require(&v.tag)?;
                create(path)?.write_all(&c.ppm()).map_err(err)?;
                println!(
                    "offscreen readback: {} {}x{} at tick {}",
                    c.renderer, c.width, c.height, c.tag.tick
                );
            }
        }
    }
    if let Some(f) = save {
        aero_app::persistence::write_save_new(Path::new(f), &r.checkpoint())?
    }
    let v = r.world.view();
    println!(
        "{}",
        json!({"mode":"ordinary scripted input (not independent discovery)","tick":v.tick,"x_mm":v.x_mm,"z_mm":v.z_mm,"hp":v.target_hp,"valve":v.valve,"event_count":count,"hash":r.hash()})
    );
    Ok(())
}
fn create(path: impl AsRef<Path>) -> Result<fs::File, String> {
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(err)
}
#[cfg(feature = "desktop")]
fn play(m: &aero_content::Manifest, r: &mut Runtime, args: &[String]) -> Result<(), String> {
    use std::io::Write;
    let mut record_path = None;
    let mut playback_input = None;
    let mut stop = None;
    let mut seen = std::collections::BTreeSet::new();
    for p in args.chunks(2) {
        let [k, v] = p else {
            return Err("play expects options with a value".into());
        };
        if !seen.insert(k) {
            return Err(format!("duplicate option {k}"));
        }
        match k.as_str() {
            "--record" => record_path = Some(v),
            "--replay" => playback_input = Some(v),
            "--stop" => stop = Some(v.parse::<u64>().map_err(err)?),
            s => return Err(format!("unknown play option {s}")),
        }
    }
    if record_path.is_some() && playback_input.is_some() {
        return Err("interactive recording and prerecorded input must be separate runs".into());
    }
    if stop.is_some_and(|v| v == 0 || v > 100_000) {
        return Err("stop tick must be 1..100000".into());
    }
    preflight_distinct(record_path.into_iter().map(Path::new))?;
    if let Some(v) = playback_input {
        let text = String::from_utf8(read_capped(Path::new(v), 1_000_000)?).map_err(err)?;
        for e in parse_actions(&text).map_err(err)? {
            r.schedule(e).map_err(err)?;
        }
    }
    use aero_kernel::state::Button as B;
    use aero_presentation::{pbr::OfflineRenderer, window::Window};
    use aero_presentation::{
        sound::{LiveMix, Timbre},
        window::Playback,
    };
    use std::time::{Duration, Instant};
    let mut mix = LiveMix::new();
    let mut playback = match Playback::new() {
        Ok(p) => {
            eprintln!("SDL audio driver: {}", p.driver);
            Some(p)
        }
        Err(e) => {
            eprintln!("Audio disabled (no device): {e}");
            None
        }
    };
    let mut window = Window::new(800, 450)?;
    let mut renderer = OfflineRenderer::new(800, 450)?;
    let mut record = record_path.map(create).transpose()?;
    if let Some(w) = &mut record {
        writeln!(
            w,
            "# recorded ordinary desktop inputs, source=0. Tick action down|up."
        )
        .map_err(err)?;
    }
    let mut prev = [false; 11];
    prev[10] = true;
    let mut seq = 0;
    let mut frame = 0;
    let start = Instant::now();
    let asset_hash = aero_content::k2::sha256(m.encode().as_bytes());
    loop {
        let input = window.poll();
        if input.quit {
            break;
        }
        let now = [
            input.forward > 0,
            input.forward < 0,
            input.side < 0,
            input.side > 0,
            input.turn < 0,
            input.turn > 0,
            input.interact,
            input.attack,
            input.dash,
            input.interrupt,
            !input.unfocused,
        ];
        let mut next = r.world.view().tick + 1;
        if playback_input.is_none() {
            let mut deliver = |btn: B, down: bool| -> Result<(), String> {
                seq += 1;
                if let Some(w) = &mut record {
                    let name = serde_json::to_value(btn).map_err(err)?;
                    writeln!(
                        w,
                        "{}\t{}\t{}",
                        next,
                        name.as_str().ok_or("button label")?,
                        if down { "down" } else { "up" }
                    )
                    .map_err(err)?;
                }
                r.schedule(Edge {
                    tick: next,
                    source: 0,
                    seq,
                    btn,
                    down,
                })
                .map_err(err)
            };
            if input.focus_reset {
                // Even a loss and regain in one SDL batch must drop the old
                // held state. Preserve the exact ordered edges in recordings.
                deliver(B::Focus, false)?;
                prev = [false; 11];
                if !input.unfocused {
                    deliver(B::Focus, true)?;
                    prev[10] = true;
                }
            }
            for (i, btn) in [
                B::Forward,
                B::Back,
                B::Left,
                B::Right,
                B::TurnLeft,
                B::TurnRight,
                B::Interact,
                B::Attack,
                B::Dash,
                B::Interrupt,
                B::Focus,
            ]
            .into_iter()
            .enumerate()
            {
                if now[i] != prev[i] {
                    deliver(btn, now[i])?;
                }
            }
        }
        prev = now;
        let target = (start.elapsed().as_nanos() * 60 / 1_000_000_000) as u64;
        let budget = target
            .min(next.saturating_add(7))
            .min(stop.unwrap_or(u64::MAX));
        while next <= budget {
            let snap = r.tick().map_err(err)?;
            for event in &snap.events {
                if let aero_simulation::Event::Cue(k) = event.event {
                    let (tone, gain, dur) = match k {
                        "ren.sword.contact" => (Timbre::Impact, 0.28, 8),
                        "lobby.valve.turn" => (Timbre::Chime, 0.2, 18),
                        _ => (Timbre::Hum, 0.08, 3),
                    };
                    mix.emit(
                        &format!("{}.{}", snap.state.tick, event.ordinal),
                        snap.state.tick,
                        tone,
                        gain,
                        dur,
                    )?;
                }
            }
            let pcm = mix.block(snap.state.tick, 1)?;
            if let Some(sink) = &playback {
                if let Err(e) = sink.queue(&pcm) {
                    eprintln!("Audio disabled after queue error: {e}");
                    playback = None;
                }
            }

            next += 1;
            if next > target {
                break;
            }
        }
        frame += 1;
        let s = aero_app::graphics::view(m, &r.world.view(), frame, &asset_hash)?;
        let c = renderer.render(&s)?;
        window.show(&c)?;
        if stop.is_some_and(|t| r.world.view().tick >= t) {
            println!(
                "{}",
                json!({"tick":r.world.view().tick,"valve":r.world.view().valve,"hp":r.world.view().target_hp,"scope":"SDL present submitted, not proof of physical display","driver":window.driver,"hash":r.hash()})
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}
