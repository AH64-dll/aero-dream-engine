//! Versioned, strictly typed desktop preferences. Only presentation and input
//! mapping consume these values. Replays store the resulting ordinary actions.
use std::{collections::BTreeMap, path::Path};
#[derive(serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub version: u8,
    pub bindings: BTreeMap<String, usize>,
    pub dead_zone: i16,
    pub effects: u8,
    pub ambience: u8,
    pub reduced_motion: bool,
    pub captions: bool,
    pub text_scale: u32,
    pub high_contrast: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            bindings: BTreeMap::new(),
            dead_zone: 12000,
            effects: 100,
            ambience: 100,
            reduced_motion: false,
            captions: false,
            text_scale: 0,
            high_contrast: false,
        }
    }
}
impl Settings {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = crate::persistence::read_capped(path, 8192)?;
        let cfg: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("invalid settings: {e}"))?;
        if cfg.version != 1
            || cfg.effects > 100
            || cfg.ambience > 100
            || cfg.text_scale > 5
            || !(1000..=30000).contains(&cfg.dead_zone)
        {
            return Err(
                "require settings v1, levels 0..100, text_scale 0..5 and dead_zone 1000..30000"
                    .into(),
            );
        }
        Ok(cfg)
    }
}
