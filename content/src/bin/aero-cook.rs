use aero_content::{cooker, k2::sha256, Manifest, MAX_BYTES};
use std::{collections::BTreeMap, fs, path::Path};

fn read(path: &str) -> Result<Manifest, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_BYTES as u64 {
        return Err("source too large".into());
    }
    Manifest::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

fn json_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn audit(path: &str) -> Result<String, String> {
    let m = read(path)?;
    let mut licenses: BTreeMap<String, usize> = BTreeMap::new();
    let mut records_json = Vec::new();
    for r in m.records() {
        if r.credit.trim().is_empty()
            || r.credit.chars().any(char::is_control)
            || r.source.trim().is_empty()
            || r.source.chars().any(char::is_control)
        {
            return Err(format!(
                "invalid metadata on record '{}' (line {}): credit and source must be non-empty printable text",
                r.id, r.line
            ));
        }
        *licenses.entry(r.license.clone()).or_default() += 1;
        let deps = r
            .deps
            .iter()
            .map(|d| json_esc(d))
            .collect::<Vec<_>>()
            .join(",");
        records_json.push(format!(
            "{{\"id\":{},\"kind\":{},\"license\":{},\"credit\":{},\"source\":{},\"line\":{},\"reload\":{},\"deps\":[{}]}}",
            json_esc(&r.id),
            json_esc(r.kind.name()),
            json_esc(&r.license),
            json_esc(&r.credit),
            json_esc(&r.source),
            r.line,
            json_esc(r.kind.reload_class()),
            deps
        ));
    }
    let digest = sha256(m.encode().as_bytes());
    let lic_json = licenses
        .iter()
        .map(|(k, v)| format!("{}:{}", json_esc(k), v))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "{{\"status\":\"ok\",\"manifest_digest\":{},\"total_records\":{},\"license_counts\":{{{}}},\"records\":[{}]}}",
        json_esc(&digest),
        records_json.len(),
        lic_json,
        records_json.join(",")
    ))
}

fn run() -> Result<(), String> {
    let a = std::env::args().skip(1).collect::<Vec<_>>();
    match a.as_slice() {
        [cmd, src] if cmd == "audit" => {
            println!("{}", audit(src)?);
            Ok(())
        }
        [cmd, src, cache] if cmd == "cook" => {
            let p = cooker::cook(&read(src)?, Path::new(cache), |_| false)
                .map_err(|e| e.to_string())?;
            println!(
                "digest={} hits={} written={} repaired={} payload_write_bytes={} existing_checked_bytes={}",
                p.digest,
                p.hits,
                p.written.len(),
                p.repaired.len(),
                p.bytes_written,
                p.bytes_read
            );
            for id in &p.written {
                println!("wrote\t{id}");
            }
            Ok(())
        }
        [cmd, cache, h] if cmd == "verify" => {
            let (m, r) =
                cooker::load_with_stats(Path::new(cache), h).map_err(|e| e.to_string())?;
            println!(
                "verified={h} records={} objects={} index_bytes={} object_bytes={}",
                m.records().count(),
                r.objects,
                r.index_bytes,
                r.object_bytes
            );
            Ok(())
        }
        [cmd, cache, dest, keys @ ..] if cmd == "export" && !keys.is_empty() => {
            cooker::export(Path::new(cache), keys, Path::new(dest)).map_err(|e| e.to_string())?;
            println!("exported_indexes={} destination={dest}", keys.len());
            Ok(())
        }
        [cmd, src, id] if cmd == "inspect" => {
            let m = read(src)?;
            let r = m.get(id).ok_or_else(|| format!("unknown ID: {id}"))?;
            println!(
                "id={} kind={} source={}:{} license={} reload={}",
                r.id,
                r.kind.name(),
                r.source,
                r.line,
                r.license,
                r.kind.reload_class()
            );
            for (k, v) in &r.fields {
                println!("{k}={v}")
            }
            Ok(())
        }
        _ => Err(
            "Usage: aero-cook audit SOURCE | cook SOURCE CACHE | verify CACHE FULL_SHA256 | inspect SOURCE ID | export CACHE NEW_DEST DIGEST [DIGEST...]"
                .into(),
        ),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("aero-cook: {e}");
        std::process::exit(2)
    }
}
