//! Local opt-in stdio development tool; never a background service or shipping listener.
use aero_app::startup;
use aero_content::Manifest;
use aero_dev::live::{Access, GameIo, Photo, PlayInput, Transport};
use aero_kernel::state::Runtime;
use aero_simulation::Input;
use serde_json::{json, Value};
struct Host {
    map: Manifest,
    ws: aero_content::overlay::Workspace,
    pending: std::collections::BTreeMap<u64, aero_content::overlay::Prepared>,
    next_tx: u64,
    active_tx: Option<u64>,
    witness: Option<(u64, u64)>,
    paired_window_ok: bool,
    proof: (bool, bool),
    need: (bool, bool),
    published: Option<std::path::PathBuf>,
    source_base: String,
    disk_source: Option<(std::path::PathBuf, String)>,

    run: Runtime,
    initial: Runtime,
    #[cfg(feature = "pbr")]
    gpu: aero_presentation::pbr::OfflineRenderer,
    #[cfg(feature = "pbr")]
    completed: Option<aero_presentation::Capture>,
    metrics: bool,
}
impl Host {
    fn step_world(rt: &mut Runtime, i: PlayInput) -> Result<(), String> {
        rt.world
            .step(Input {
                side: i.side,
                forward: i.forward,
                turn: i.turn,
                interact: i.interact,
                attack: i.attack,
                interrupt: i.interrupt,
                dash: i.dash,
                unfocused: false,
            })
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
    }
}
fn read_source(p: &std::path::Path) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(p)
        .and_then(|f| f.take(4 * 1024 * 1024 + 1).read_to_end(&mut bytes))
        .map_err(|_| "source-conflict")?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err("source-conflict".into());
    }
    Ok(bytes)
}
impl Host {
    fn source_current(&self) -> Result<(), String> {
        if let Some((p, h)) = &self.disk_source {
            if aero_content::k2::sha256(&read_source(p)?) != *h {
                return Err("source-conflict".into());
            }
        }
        Ok(())
    }
    fn edit_phases(&self, stage: &str, phases: serde_json::Value) {
        if self.metrics {
            eprintln!(
                "{}",
                json!({"kind":"aero-author-phase/v1","operation":stage,"tick":self.tick(),"timings_us":phases})
            );
        }
    }
    fn active_shader(&self) -> String {
        #[cfg(feature = "pbr")]
        if let Some(a) = self.gpu.active_overlay() {
            return a.shader_sha256.clone();
        }
        env!("AERO_PRESENTATION").into()
    }
}
#[cfg(feature = "pbr")]
impl Host {
    fn capture(&mut self) -> Result<(&aero_presentation::Capture, bool), String> {
        let mut v = aero_app::graphics::view(
            &self.map,
            &self.run.world.view(),
            self.tick(),
            &aero_content::k2::sha256(self.map.encode().as_bytes()),
        )?;
        v.tag.shader = self.active_shader();

        let reuse = self
            .completed
            .as_ref()
            .is_some_and(|c| c.require(&v.tag).is_ok());
        if !reuse {
            self.completed = Some(self.gpu.render(&v)?);
        }
        let c = self.completed.as_ref().ok_or("missing completed frame")?;
        c.require(&v.tag)?;

        Ok((c, reuse))
    }
}
impl GameIo for Host {
    fn frame_context(&self) -> Option<aero_dev::live::FrameContext> {
        let v = self.run.world.view();
        Some(aero_dev::live::FrameContext {
            session: aero_app::session_identity().into(),
            build: aero_app::binary_identity().into(),
            content: aero_content::k2::sha256(self.map.encode().as_bytes()),
            rule: aero_app::rules_identity(&self.map, v.revision),
            shader: self.active_shader(),
            generation: v.revision as u64,
        })
    }
    fn tick(&self) -> u64 {
        self.run.world.view().tick
    }
    fn step(&mut self, i: PlayInput) -> Result<(), String> {
        let events = self
            .run
            .world
            .step(Input {
                side: i.side,
                forward: i.forward,
                turn: i.turn,
                interact: i.interact,
                attack: i.attack,
                interrupt: i.interrupt,
                dash: i.dash,
                unfocused: false,
            })
            .map_err(|e| format!("{e:?}"))?;
        for ev in events {
            match ev {
                aero_simulation::Event::Stage {
                    index: 0,
                    swing,
                    revision,
                } if u64::from(revision) == self.ws.revision() => {
                    self.witness = Some((swing, self.tick()))
                }
                aero_simulation::Event::Hit {
                    index: 0,
                    swing,
                    revision,
                    ..
                } if u64::from(revision) == self.ws.revision()
                    && self.witness.is_some_and(|(id, _)| id == swing) =>
                {
                    let expected = self
                        .map
                        .get("ren.combo.a")
                        .ok_or("no attack record")?
                        .ticks("start")
                        .map_err(|e| e.to_string())? as u64;
                    self.proof.1 =
                        self.paired_window_ok && self.tick() - self.witness.unwrap().1 == expected;
                    self.witness = None;
                }
                aero_simulation::Event::Interrupted => self.witness = None,
                _ => {}
            }
        }

        Ok(())
    }
    fn edit(&mut self, c: &aero_dev::live::Edit) -> Result<Value, String> {
        edit_host(self, c)
    }

    fn replay(&mut self, i: &[PlayInput]) -> Result<bool, String> {
        let mut fresh = self.initial.clone();
        for v in i {
            Self::step_world(&mut fresh, *v)?
        }
        Ok(fresh.hash() == self.run.hash())
    }
    fn inspect(&self, key: &str) -> Result<Value, String> {
        if key == "lobby.valve" {
            let record = self.map.get(key).ok_or("unknown-key")?;
            // Source provenance is a declared author lookup, not a field dump.
            return Ok(json!({"id":record.id,"source":record.source,"line":record.line}));
        }
        let (id, field) = key.split_once('/').ok_or("field-key")?;
        let r = self.map.get(id).ok_or("unknown-key")?;
        Ok(
            json!({"id":r.id,"source":r.source,"field":field,"value":r.field(field).map_err(|e|e.to_string())?}),
        )
    }
    #[cfg(feature = "pbr")]
    fn pixel_digest(&mut self) -> Result<String, String> {
        let (c, _) = self.capture()?;
        let mut rgb = Vec::with_capacity(c.pixels.len() * 3);
        for pixel in &c.pixels {
            rgb.extend_from_slice(&pixel[..3]);
        }
        Ok(aero_content::k2::sha256(&rgb))
    }
    fn frame(&mut self) -> Result<Photo, String> {
        #[cfg(not(feature = "pbr"))]
        {
            Err("no-render".into())
        }
        #[cfg(feature = "pbr")]
        {
            let now = std::time::Instant::now();
            let (c, reuse) = self.capture()?;
            let readback_done = now.elapsed().as_micros();
            let png = png(c.width, c.height, &c.pixels)?;
            let photo = Photo {
                tick: c.tag.tick,
                generation: c.tag.generation,
                camera: c.tag.camera.clone(),
                origin: "offscreen".into(),
                png,
            };
            self.edit_phases("observe", json!({"capture_or_reuse":readback_done,"total":now.elapsed().as_micros(),"same_immutable_frame":reuse}));
            Ok(photo)
        }
    }
}
fn edit_host(h: &mut Host, cmd: &aero_dev::live::Edit) -> Result<Value, String> {
    use aero_content::overlay::Edit;
    use aero_dev::live::Edit as Op;
    let problem = |p: aero_content::Problem| format!("{}:{}", p.code, p.field);
    match cmd {
        Op::Stage {
            base,
            fog_milli,
            sword_start,
        } => {
            if h.pending.len() >= 128 {
                return Err("transaction-budget".into());
            }
            let mut edits = vec![];
            if let Some(v) = fog_milli {
                edits.push(Edit::fog_milli((*v).into()))
            }
            if let Some(v) = sword_start {
                edits.push(Edit::start_ticks((*v).into()))
            }
            let timer = std::time::Instant::now();
            let x = h.ws.stage(*base, h.ws.digest(), &edits).map_err(problem)?;
            let author_check = timer.elapsed().as_micros();
            let mut future = h.run.world.clone();
            future
                .update_rules_from_manifest(future.view().revision, x.manifest())
                .map_err(|e| format!("{e:?}"))?;
            let id = h.next_tx;
            h.next_tx += 1;
            let v = json!({"transaction":id,"base":base,"digest":x.digest(),"affected":x.affected(),"changed":x.diff().len(),"status":"prepared"});
            h.pending.insert(id, x);
            h.edit_phases("stage", json!({"validate_authored_change":author_check,"total":timer.elapsed().as_micros()}));
            Ok(v)
        }
        Op::Apply { base, transaction } => {
            let p = h.pending.get(transaction).ok_or("unknown-transaction")?;
            if h.ws.revision() != *base {
                return Err("stale-base".into());
            }
            let n = (
                p.diff().iter().any(|v| v.id == "lobby.fog"),
                p.diff().iter().any(|v| v.id == "ren.combo.a"),
            );
            let mut ws = h.ws.clone();
            ws.apply(p).map_err(problem)?;
            commit(h, ws, n)?;
            h.active_tx = Some(*transaction);
            Ok(
                json!({"generation":h.ws.revision(),"transaction":transaction,"tick":h.tick(),"status":"committed-not-accepted","pixel_effect":h.proof.0,"new_hit":h.proof.1}),
            )
        }
        Op::Compare { transaction } => {
            let p = h.pending.get(transaction).ok_or("unknown-transaction")?;
            let active = h.active_tx == Some(*transaction);
            // Proof is acquired for the current live transaction. Never copy
            // evidence into a receipt for a merely staged or replaced revision.
            Ok(
                json!({"active":active,"source":h.ws.authored_digest(),"candidate":p.digest(),"generation":h.ws.revision(),"pixel_effect":active && h.proof.0,"new_hit":active && h.proof.1,"changes":p.diff().iter().map(|d|json!({"id":d.id,"field":d.field,"old":d.before,"new":d.after})).collect::<Vec<_>>()}),
            )
        }
        Op::Revert { base, transaction } => {
            if h.active_tx != Some(*transaction) {
                return Err("not-active".into());
            }
            let mut ws = h.ws.clone();
            ws.rollback(*base).map_err(problem)?;
            commit(h, ws, (false, false))?;
            h.active_tx = None;
            Ok(json!({"status":"reverted","generation":h.ws.revision(),"tick":h.tick()}))
        }
        Op::Promote { base, transaction } => {
            if h.active_tx != Some(*transaction) || *base != h.ws.revision() {
                return Err("stale-base".into());
            }
            if (h.need.0 && !h.proof.0) || (h.need.1 && !h.proof.1) {
                return Err("proof-required".into());
            }
            h.source_current()?;
            let dest = h
                .published
                .as_ref()
                .ok_or("promotion-destination-not-configured")?;
            if !dest.is_dir() {
                return Err("promotion-directory-absent".into());
            }
            let mut ws = h.ws.clone();
            let data = ws.promote(*base, &h.source_base).map_err(problem)?;
            let normalized = Manifest::parse(&data).map_err(problem)?.encode();
            if normalized != h.map.encode() {
                return Err("clean-rebuild-mismatch".into());
            }
            let id = ws.digest().to_owned();
            let file = dest.join(format!("lobby-{id}.aero"));
            use std::io::Write;
            let scratch = dest.join(format!(
                ".aero-pending-{}-{}",
                std::process::id(),
                transaction
            ));
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&scratch)
                .map_err(|e| format!("destination-conflict:{e}"))?;
            let finish = (|| {
                f.write_all(data.as_bytes())
                    .and_then(|()| f.sync_all())
                    .map_err(|e| e.to_string())?;
                h.source_current()?;
                std::fs::hard_link(&scratch, &file).map_err(|e| format!("destination-conflict:{e}"))
            })();
            drop(f);
            let _ = std::fs::remove_file(&scratch);
            finish?;
            h.source_base = ws.authored_digest().into();
            h.ws = ws;
            Ok(
                json!({"status":"exported-new-source","digest":id,"file":file.file_name().unwrap().to_string_lossy()}),
            )
        }
    }
}
// Two independent ordinary-input runs per content version: one aligned reader and a known miss.
// Poll every tick including the interval before activation; seeing "some" hit is insufficient.
fn witness_window(m: &Manifest) -> Result<u64, String> {
    use aero_kernel::state::{parse_actions, Runtime};
    let id = aero_content::k2::sha256(m.encode().as_bytes());
    let expected = m
        .get("ren.combo.a")
        .ok_or("missing rule")?
        .ticks("start")
        .map_err(|e| e.to_string())? as u64;
    for contact in [true, false] {
        let mut r = Runtime::new(aero_app::AUTHORITY, &id);
        r.world = aero_simulation::World::from_manifest(m).map_err(|e| format!("{e:?}"))?;
        let trace = if contact {
            aero_app::DEMO
        } else {
            "1 attack down\n2 attack up"
        };
        for edge in parse_actions(trace).map_err(|e| e.to_string())? {
            r.schedule(edge).map_err(|e| e.to_string())?
        }
        let mut starts = std::collections::BTreeMap::new();
        let mut hits = Vec::new();
        for _ in 0..95 {
            let s = r.tick().map_err(|e| e.to_string())?;
            for e in s.events {
                match e.event {
                    aero_simulation::Event::Stage {
                        index: 0, swing, ..
                    } => {
                        starts.insert(swing, e.tick);
                    }
                    aero_simulation::Event::Hit {
                        index: 0, swing, ..
                    } => {
                        let t = starts.get(&swing).ok_or("unmatched stage")?;
                        hits.push(e.tick - t);
                    }
                    _ => {}
                }
            }
        }
        if contact && hits != [expected] || !contact && !hits.is_empty() {
            return Err("paired-hit-window-failed".into());
        }
    }
    Ok(expected)
}
fn commit(
    h: &mut Host,
    ws: aero_content::overlay::Workspace,
    need: (bool, bool),
) -> Result<(), String> {
    let t = std::time::Instant::now();
    let good_window = if need.1 {
        witness_window(&h.map)? != witness_window(ws.active())?
    } else {
        false
    };
    let witness_done = t.elapsed().as_micros();
    let mut next = h.run.clone();
    next.world
        .update_rules_from_manifest(next.world.view().revision, ws.active())
        .map_err(|e| format!("{e:?}"))?;
    next.rebind_content(&aero_content::k2::sha256(ws.active().encode().as_bytes()))
        .map_err(|e| e.to_string())?;
    #[cfg(not(feature = "pbr"))]
    if need.0 {
        return Err("no-render:cannot-prepare-dependent-visual".into());
    }
    let world_done = t.elapsed().as_micros();
    #[cfg(feature = "pbr")]
    let visual = {
        let mut v = aero_app::graphics::view(
            ws.active(),
            &next.world.view(),
            h.tick(),
            &aero_content::k2::sha256(ws.active().encode().as_bytes()),
        )?;
        // Only visual transactions need a baseline raster. Exactly matching cached pixels
        // were read from the actual renderer before preparation; a stale tick or edit cannot qualify.
        if need.0 {
            let mut old = aero_app::graphics::view(
                &h.map,
                &h.run.world.view(),
                h.tick(),
                &aero_content::k2::sha256(h.map.encode().as_bytes()),
            )?;
            old.tag.shader = h.active_shader();
            if h.completed
                .as_ref()
                .is_none_or(|c| c.require(&old.tag).is_err())
            {
                h.completed = Some(h.gpu.render(&old)?);
            }
            h.completed
                .as_ref()
                .ok_or("missing visual baseline")?
                .require(&old.tag)?;
        }
        let baseline_done = t.elapsed().as_micros();
        let density = ws
            .active()
            .get("lobby.fog")
            .ok_or("missing-fog")?
            .float("density")
            .map_err(|e| e.to_string())?;
        // The active program and authoritative map stay live while actual candidate pixels
        // are read on this thread. Any failure explicitly retires only the uncommitted candidate.
        let test = (|| {
            let stamp = h.gpu.prepare_overlay(ws.revision(), density, None)?;
            v.tag.shader = stamp.shader_sha256;
            let prepare_done = t.elapsed().as_micros();
            let cap = h.gpu.preview_overlay(&v)?;
            cap.require(&v.tag)?;
            let readback_done = t.elapsed().as_micros();
            let changed = need.0
                && h.completed.as_ref().is_some_and(|old| {
                    cap.width == old.width && cap.height == old.height && cap.pixels != old.pixels
                });
            h.gpu.commit_overlay().ok_or("no-staged-overlay")?;
            h.completed = Some(cap);
            h.edit_phases("commit-render", json!({"build_tentative_snapshot":baseline_done-world_done,"prepare_shader":prepare_done-baseline_done,"preview_readback":readback_done-prepare_done,"publish_render":t.elapsed().as_micros()-readback_done}));
            Ok::<bool, String>(changed)
        })();
        if test.is_err() {
            h.gpu.abort_overlay();
        }
        test?
    };
    #[cfg(not(feature = "pbr"))]
    let visual = false;
    h.run = next;
    h.map = ws.active().clone();
    h.ws = ws;
    h.need = need;
    h.witness = None;
    h.paired_window_ok = good_window;
    h.proof = (need.0 && visual, false);
    h.edit_phases("commit", json!({"witness_controls":witness_done,"build_tentative_world":world_done-witness_done,"total":t.elapsed().as_micros()}));
    Ok(())
}
#[cfg(feature = "pbr")]
fn png(w: u32, h: u32, pixels: &[[u8; 4]]) -> Result<Vec<u8>, String> {
    use std::ffi::{c_int, c_ulong};
    #[link(name = "libz.so.1", kind = "dylib", modifiers = "+verbatim")]
    extern "C" {
        fn compressBound(len: c_ulong) -> c_ulong;
        fn compress2(
            dst: *mut u8,
            written: *mut c_ulong,
            src: *const u8,
            len: c_ulong,
            level: c_int,
        ) -> c_int;
        fn crc32(crc: c_ulong, src: *const u8, len: u32) -> c_ulong;
    }
    fn chunk(o: &mut Vec<u8>, tag: &[u8; 4], bytes: &[u8]) {
        o.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        let start = o.len();
        o.extend_from_slice(tag);
        o.extend_from_slice(bytes);
        let data = &o[start..];
        // SAFETY: fixed-size author frame and tag fit u32, contiguous data lives through the call.
        let crc = unsafe { crc32(0, data.as_ptr(), data.len() as u32) } as u32;
        o.extend_from_slice(&crc.to_be_bytes());
    }
    let mut out = vec![137, 80, 78, 71, 13, 10, 26, 10];
    let mut head = Vec::new();
    head.extend_from_slice(&w.to_be_bytes());
    head.extend_from_slice(&h.to_be_bytes());
    head.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    let mut raw = Vec::new();
    for row in pixels.chunks(w as usize) {
        raw.push(0);
        for p in row {
            raw.extend_from_slice(&p[..3]);
        }
    }
    // SAFETY: separate initialized slices, destination sized by zlib's own upper bound.
    let mut size = unsafe { compressBound(raw.len() as c_ulong) };
    let mut z = vec![0u8; size as usize];
    if unsafe {
        compress2(
            z.as_mut_ptr(),
            &mut size,
            raw.as_ptr(),
            raw.len() as c_ulong,
            1,
        )
    } != 0
    {
        return Err("png compression failed".into());
    }
    z.truncate(size as usize);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    Ok(out)
}
fn main() {
    if let Err(e) = run() {
        eprintln!("aero-author: {e}");
        std::process::exit(2)
    }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [role, transport] = &args[..] else {
        return Err("usage: aero-author {player|author} {cli|mcp}".into());
    };
    let access = match role.as_str() {
        "player" => Access::Player,
        "author" => Access::Author,
        _ => return Err("invalid role".into()),
    };
    let transport = match transport.as_str() {
        "cli" => Transport::Cli,
        "mcp" => Transport::Mcp,
        _ => return Err("invalid transport".into()),
    };
    let (map, run, disk_source) = if let Some(file) = std::env::var_os("AERO_CONTENT_SOURCE") {
        if std::env::var_os("AERO_CONTENT_CACHE").is_some()
            || std::env::var_os("AERO_CONTENT_DIGEST").is_some()
        {
            return Err("use one source manifest OR cache+digest together".into());
        }
        let p = std::path::PathBuf::from(file);
        let bytes = read_source(&p)?;
        let digest = aero_content::k2::sha256(&bytes);
        let m = Manifest::parse(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)
            .map_err(|p| p.to_string())?;
        let (m, r) = aero_app::startup_manifest(m)?;
        (m, r, Some((p, digest)))
    } else {
        let (m, r) = startup()?;
        (m, r, None)
    };
    let ws = aero_content::overlay::Workspace::new(map.clone()).map_err(|e| e.to_string())?;
    let source_base = ws.authored_digest().to_string();
    #[cfg(feature = "pbr")]
    let gpu = {
        let mut g = aero_presentation::pbr::OfflineRenderer::new(240, 136)?;
        g.prepare_overlay(
            1,
            map.get("lobby.fog")
                .ok_or("missing-fog")?
                .float("density")
                .map_err(|p| p.to_string())?,
            None,
        )?;
        g.commit_overlay().ok_or("no initial shader")?;
        g
    };
    let mut game = Host {
        ws,
        pending: Default::default(),
        next_tx: 1,
        active_tx: None,
        witness: None,
        paired_window_ok: false,
        proof: (false, false),
        need: (false, false),
        published: std::env::var_os("AERO_PROMOTION_DIR").map(std::path::PathBuf::from),
        source_base,
        disk_source,
        map,
        initial: run.clone(),
        run,
        #[cfg(feature = "pbr")]
        gpu,
        #[cfg(feature = "pbr")]
        completed: None,
        metrics: std::env::var_os("AERO_EDIT_PHASES").is_some_and(|v| v == "1"),
    };
    aero_dev::live::start_stdio(&mut game, access, transport).map_err(|e| e.to_string())
}
