//! Deliberate import of *our own* prior format. The normal strict restore never guesses.
use crate::adventure::Adventure;
use serde_json::{json, Value};
const OLD: &[&str] = &[
    "schema",
    "rules",
    "rev",
    "swing_clock",
    "slam_clock",
    "tick",
    "area",
    "x",
    "y",
    "z",
    "vy",
    "facing",
    "flipped",
    "ever_flipped",
    "desk_due",
    "desk_opened",
    "desk_remade",
    "valves",
    "memories",
    "tuner",
    "ren",
    "hp",
    "boss",
    "verse",
    "mask",
    "gather_until",
    "open_until",
    "progress",
    "light_until",
    "stamp",
    "action_start",
    "action_landed",
    "last_slam",
    "dash_until",
    "dead",
];
const OLD_RULES: &[&str] = &[
    "use_radius_mm",
    "desk_delay_ticks",
    "gravity_per_tick",
    "gather_ticks",
    "open_ticks",
    "slam_warn_tick",
    "slam_impact_tick",
    "hit_begin",
    "hit_end",
    "recovery",
];
/// Opt-in schema 2→3 for original standalone saves. New effect RNG absent in
/// schema 2 cannot reconstruct a prior Dream Lab desk; refuse instead of replaying
/// a fictional particle arrangement. In later one-way rooms it is no longer visible.
pub fn import_standalone_v2(raw: &[u8]) -> Result<Adventure, &'static str> {
    if raw.len() > 8192 {
        return Err("size");
    }
    let mut data: Value = serde_json::from_slice(raw).map_err(|_| "schema")?;
    let o = data.as_object_mut().ok_or("schema")?;
    let keys_match = |m: &serde_json::Map<String, Value>, keys: &[&str]| {
        m.len() == keys.len() && keys.iter().all(|k| m.contains_key(*k))
    };
    if !keys_match(o, OLD) || o["schema"] != 2 {
        return Err("unsupported-old-schema");
    }
    let area = o["area"].as_u64().ok_or("schema")?;
    if area == 1 && o["desk_opened"] != false {
        return Err("legacy-effect-unrecorded");
    }
    let r = o
        .get_mut("rules")
        .and_then(Value::as_object_mut)
        .ok_or("rules")?;
    if !keys_match(r, OLD_RULES) {
        return Err("unsupported-old-rules");
    }
    // Frozen policy, not whichever values a future default authoring profile chooses.
    let added = [
        ("exit_fade_ticks", 0),
        ("flip_delay_ticks", 0),
        ("effect_seed", 5158),
        ("scatter_ticks", 50),
        ("retry_delay_ticks", 0),
        ("first_memory_x_offset_mm", 0),
        ("seat_camera_lift_mm", 0),
        ("tv_hum_millidb", -12000),
    ];
    for (k, v) in added {
        r.insert(k.into(), json!(v));
    }
    for (k, v) in [
        ("schema", json!(3)),
        ("seated", json!(false)),
        ("fade_due", Value::Null),
        ("flip_due", Value::Null),
        ("retry_due", Value::Null),
        ("drain_completed", json!(area > 0)),
        ("drain_target", json!("drain")),
        ("effect_born", Value::Null),
        ("effect_ticks", json!(0)),
        ("effect_seed", json!(0)),
        ("effect_counter", json!(0)),
    ] {
        o.insert(k.into(), v);
    }
    let fresh = serde_json::to_vec(&data).map_err(|_| "schema")?;
    Adventure::restore(&fresh)
}
