//! Observer of the normal-input kernel; never provides a new input capability or answer key.
use aero_simulation::adventure::{parse_adventure_input, Adventure, AdventureRules};
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeMap, env, fs};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    before_tick: u64,
    expected_revision: u32,
    rules: AdventureRules,
}
fn main() -> Result<(), String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if !(1..=2).contains(&args.len()) {
        return Err("pose_trace INPUT.csv [AUTHORIZED_RULES.json]".into());
    }
    let txt = fs::read_to_string(&args[0]).map_err(|e| e.to_string())?;
    let keys = parse_adventure_input(&txt)?;
    let schedule: Vec<Change> = match args.get(1) {
        Some(p) => serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?,
        None => vec![],
    };
    let mut schedule = schedule
        .into_iter()
        .map(|s| (s.before_tick, (s.expected_revision, s.rules)))
        .collect::<BTreeMap<_, _>>();
    let mut world = Adventure::new();
    for i in keys {
        if let Some((rev, r)) = schedule.remove(&(world.view().tick + 1)) {
            world.commit_rules(rev, r)?;
        }
        world.step(i)?;
        let v = world.view();
        println!(
            "{}",
            json!({"tick":v.tick,"area":v.area,"x_mm":v.x_mm,"y_mm":v.y_mm,"z_mm":v.z_mm,"facing":v.facing,"grounded":v.grounded,"desk_solid":v.area=="dream-lab"&&world.objects().iter().any(|o|o.id=="desk"&&o.solid),"upside_down":v.upside_down,"hp":v.hp,"boss_hp":v.boss_hp,"toy_mask":v.toy_mask,"open":v.open,"stamps":v.stamps,"seated":v.seated,"drain_completed":v.drain_completed,"scatter_age_ticks":v.scatter_age_ticks,"scatter_duration_ticks":v.scatter_duration_ticks,"scatter_seed":v.scatter_seed})
        );
    }
    if !schedule.is_empty() {
        return Err("rule schedule had out-of-range activation".into());
    }
    Ok(())
}
