use aero_content::{cooker, Manifest, MAX_BYTES};
use std::{fs, path::Path};
fn read(path: &str) -> Result<Manifest, String> {
    if fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_BYTES as u64 {
        return Err("source too large".into());
    }
    Manifest::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
fn run() -> Result<(), String> {
    let a = std::env::args().skip(1).collect::<Vec<_>>();
    match a.as_slice() {
        [cmd, src, cache] if cmd == "cook" => {
            let p = cooker::cook(&read(src)?, Path::new(cache), |_| false)
                .map_err(|e| e.to_string())?;
            println!("digest={} hits={} written={} repaired={} payload_write_bytes={} existing_checked_bytes={}",p.digest,p.hits,p.written.len(),p.repaired.len(),p.bytes_written,p.bytes_read);
            for id in &p.written {
                println!("wrote\t{id}");
            }
            Ok(())
        }
        [cmd,cache,h] if cmd=="verify"=>{let (m,r)=cooker::load_with_stats(Path::new(cache),h).map_err(|e|e.to_string())?;println!("verified={h} records={} objects={} index_bytes={} object_bytes={}",m.records().count(),r.objects,r.index_bytes,r.object_bytes);Ok(())},
        [cmd,cache,dest,keys @ ..] if cmd=="export" && !keys.is_empty()=>{cooker::export(Path::new(cache),keys,Path::new(dest)).map_err(|e|e.to_string())?;println!("exported_indexes={} destination={dest}",keys.len());Ok(())},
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
            "Usage: aero-cook cook SOURCE CACHE | verify CACHE FULL_SHA256 | inspect SOURCE ID | export CACHE NEW_DEST DIGEST [DIGEST...]"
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
