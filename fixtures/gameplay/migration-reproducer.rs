//! Run this as an external consumer built against pinned schema-2 cda9dd5, not HEAD.
use aero_simulation::adventure::{parse_adventure_input,Adventure};
use std::{path::PathBuf,fs};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let dest=PathBuf::from(&args[2]);fs::create_dir_all(&dest).unwrap();
    let inputs=parse_adventure_input(&fs::read_to_string(&args[1]).unwrap()).unwrap();
    let mut a=Adventure::new();let mut ev=Vec::new();let cuts=[0,170,660,1250,1331];
    for cut in 0..=inputs.len() {
        if cuts.contains(&cut) {fs::write(dest.join(format!("{cut}.json")),a.checkpoint()).unwrap();}
        if let Some(i)=inputs.get(cut) {ev.extend(a.step(*i).unwrap());}
    }
    fs::write(dest.join("events.ndjson"),ev.iter().map(|e|serde_json::to_string(e).unwrap()+"\n").collect::<String>()).unwrap();
}
