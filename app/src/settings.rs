//! Versioned, strictly typed desktop preferences. Only presentation and input
//! mapping consume these values. Replays store the resulting ordinary actions.
use std::{collections::BTreeMap, path::Path};
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub version: u8,
    pub bindings: BTreeMap<String, usize>,
    pub controller_bindings: BTreeMap<String, u8>,
    pub dead_zone: i16,
    pub stick_sensitivity: u8,
    pub effects: u8,
    pub ambience: u8,
    pub music: u8,
    pub dialogue: u8,
    pub flash_intensity: u8,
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
            controller_bindings: BTreeMap::new(),
            dead_zone: 12000,
            stick_sensitivity: 5,
            effects: 100,
            ambience: 100,
            music: 100,
            dialogue: 100,
            flash_intensity: 100,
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
            || cfg.music > 100
            || cfg.dialogue > 100
            || cfg.flash_intensity > 100
            || !(1..=10).contains(&cfg.stick_sensitivity)
            || cfg.text_scale > 5
            || !(1000..=30000).contains(&cfg.dead_zone)
        {
            return Err(
                "require settings v1, levels 0..100, stick_sensitivity 1..10, text_scale 0..5 and dead_zone 1000..30000"
                    .into(),
            );
        }
        #[cfg(feature = "desktop")]
        aero_presentation::window::Window::validate_controller_bindings(&cfg.controller_bindings)?;
        #[cfg(feature = "desktop")]
        aero_presentation::window::Window::validate_bindings(&cfg.bindings)?;
        Ok(cfg)
    }
}

#[cfg(feature = "desktop")]
pub(crate) mod menu {
    use super::*;
    use aero_presentation::window::{Window, WindowInput, ACTIONS, PAD_ACTIONS};
    use std::{fs, io::Write};

    pub fn key(cfg: &Settings, action: &str) -> String {
        let default = ACTIONS.iter().find(|(name, _)| *name == action).unwrap().1;
        Window::key_name(cfg.bindings.get(action).copied().unwrap_or(default))
    }

    pub fn pad(cfg: &Settings, action: &str) -> String {
        let default = PAD_ACTIONS
            .iter()
            .find(|(name, _)| *name == action)
            .unwrap()
            .1;
        Window::pad_button_name(
            cfg.controller_bindings
                .get(action)
                .copied()
                .unwrap_or(default),
        )
        .to_string()
    }

    // Lock the parent so two game sessions cannot both pass the same comparison
    // while replacing the file. Keep read-only --settings imports untouched.
    pub fn persist(path: &Path, original: &Settings, next: &Settings) -> Result<(), String> {
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = fs::File::open(dir).map_err(|e| e.to_string())?;
        parent.try_lock().map_err(|e| e.to_string())?;
        if path.is_symlink() || Settings::load(path)? != *original {
            return Err("Preferences changed outside this session. Reopen before editing.".into());
        }
        let data = serde_json::to_vec_pretty(next).map_err(|e| e.to_string())?;
        let temp = dir.join(format!(".aero-options-{}", crate::session_identity()));
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        let result = (|| {
            file.write_all(&data)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            drop(file);
            if Settings::load(&temp)? != *next {
                return Err("Preference validation failed".into());
            }
            fs::rename(&temp, path).map_err(|e| e.to_string())?;
            if let Err(e) = parent.sync_all() {
                eprintln!("Preferences saved, directory sync unavailable: {e}");
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }

    pub enum Outcome {
        Editing,
        Apply,
        Cancel,
    }
    pub struct Menu {
        pub draft: Settings,
        index: usize,
        pub capturing: bool,
        pub warning: Option<String>,
    }
    // Keep indices 0..=6 stable and keyboard ACTIONS last (ending in "retry")
    // so existing keyboard navigation and smoke checks remain valid.
    const LABELS: [&str; 11] = [
        "CAPTIONS",
        "HIGH CONTRAST",
        "REDUCED MOTION",
        "TEXT SIZE",
        "EFFECTS",
        "AMBIENCE",
        "DEAD ZONE",
        "MUSIC",
        "DIALOGUE",
        "FLASH LEVEL",
        "STICK SENS",
    ];
    impl Menu {
        pub fn new(cfg: &Settings) -> Self {
            Self {
                draft: cfg.clone(),
                index: 0,
                capturing: false,
                warning: None,
            }
        }
        fn is_pad_row(&self) -> bool {
            self.index >= LABELS.len() && self.index < LABELS.len() + PAD_ACTIONS.len()
        }
        pub fn input(&mut self, k: WindowInput) -> Outcome {
            if k.focus_reset || k.unfocused {
                self.capturing = false;
                return Outcome::Editing;
            }
            if self.capturing {
                if k.pause || k.quit || k.swap {
                    self.capturing = false;
                    self.warning = None;
                } else if self.is_pad_row() {
                    if let Some(btn) = k.pressed_pad_button {
                        let name = PAD_ACTIONS[self.index - LABELS.len()].0;
                        let mut pads = self.draft.controller_bindings.clone();
                        pads.insert(name.into(), btn);
                        if Window::validate_controller_bindings(&pads).is_ok()
                            && !Window::pad_button_name(btn).is_empty()
                        {
                            self.draft.controller_bindings = pads;
                            self.capturing = false;
                            self.warning = None;
                        } else {
                            self.warning = Some("BUTTON IN USE OR INVALID - TRY AGAIN".into());
                        }
                    }
                } else if let Some(code) = k.pressed_key {
                    let name = ACTIONS[self.index - LABELS.len() - PAD_ACTIONS.len()].0;
                    let mut keys = self.draft.bindings.clone();
                    keys.insert(name.into(), code);
                    if Window::validate_bindings(&keys).is_ok()
                        && !Window::key_name(code).is_empty()
                    {
                        self.draft.bindings = keys;
                        self.capturing = false;
                        self.warning = None;
                    } else {
                        self.warning = Some("KEY IN USE OR INVALID - TRY AGAIN".into());
                    }
                }
                return Outcome::Editing;
            }
            if k.pause || k.quit {
                return Outcome::Cancel;
            }
            if k.swap {
                return Outcome::Apply;
            }
            let count = LABELS.len() + PAD_ACTIONS.len() + ACTIONS.len();
            if k.turn != 0 {
                self.index =
                    (self.index as isize + k.turn as isize).rem_euclid(count as isize) as usize;
                self.warning = None;
            } else if k.interact || k.attack {
                self.warning = None;
                let up = k.interact;
                let cfg = &mut self.draft;
                let volume = |v: u8| {
                    if up {
                        v.saturating_add(10).min(100)
                    } else {
                        v.saturating_sub(10)
                    }
                };
                match self.index {
                    0 => cfg.captions = !cfg.captions,
                    1 => cfg.high_contrast = !cfg.high_contrast,
                    2 => cfg.reduced_motion = !cfg.reduced_motion,
                    3 => cfg.text_scale = (cfg.text_scale + if up { 1 } else { 5 }) % 6,
                    4 => cfg.effects = volume(cfg.effects),
                    5 => cfg.ambience = volume(cfg.ambience),
                    6 => {
                        cfg.dead_zone =
                            (cfg.dead_zone + if up { 1000 } else { -1000 }).clamp(1000, 30000)
                    }
                    7 => cfg.music = volume(cfg.music),
                    8 => cfg.dialogue = volume(cfg.dialogue),
                    9 => cfg.flash_intensity = volume(cfg.flash_intensity),
                    10 => {
                        cfg.stick_sensitivity = (cfg.stick_sensitivity as i16
                            + if up { 1 } else { -1 })
                        .clamp(1, 10) as u8
                    }
                    i if i < LABELS.len() + PAD_ACTIONS.len() => {
                        if up {
                            self.capturing = true;
                        } else {
                            cfg.controller_bindings.clear();
                            self.warning = Some("ALL PAD BUTTONS RESET - APPLY OR CANCEL".into());
                        }
                    }
                    _ => {
                        if up {
                            self.capturing = true;
                        } else {
                            cfg.bindings.clear();
                            self.warning = Some("ALL KEYS RESET - APPLY OR CANCEL".into());
                        }
                    }
                }
            }
            Outcome::Editing
        }
        pub fn prompt(&self, active: &Settings) -> String {
            let cfg = &self.draft;
            let yes = |v| if v { "ON" } else { "OFF" };
            let name = |a| key(active, a);
            let opt = if self.index < LABELS.len() {
                let value = match self.index {
                    0 => yes(cfg.captions).into(),
                    1 => yes(cfg.high_contrast).into(),
                    2 => yes(cfg.reduced_motion).into(),
                    3 if cfg.text_scale == 0 => "AUTO".into(),
                    3 => cfg.text_scale.to_string(),
                    4 => cfg.effects.to_string(),
                    5 => cfg.ambience.to_string(),
                    6 => cfg.dead_zone.to_string(),
                    7 => cfg.music.to_string(),
                    8 => cfg.dialogue.to_string(),
                    9 => cfg.flash_intensity.to_string(),
                    _ => cfg.stick_sensitivity.to_string(),
                };
                format!("{}: {value}", LABELS[self.index])
            } else if self.is_pad_row() {
                let action = PAD_ACTIONS[self.index - LABELS.len()].0;
                format!("PAD {}: {}", action.replace('_', " "), pad(cfg, action))
            } else {
                let action = ACTIONS[self.index - LABELS.len() - PAD_ACTIONS.len()].0;
                format!("KEY {}: {}", action.replace('_', " "), key(cfg, action))
            };
            let title = format!(
                "OPTIONS    {:02} / {:02}",
                self.index + 1,
                LABELS.len() + PAD_ACTIONS.len() + ACTIONS.len()
            );
            let mut lines = vec![title, opt];
            if let Some(msg) = &self.warning {
                lines.push(msg.clone());
            }
            if self.capturing {
                lines.push(
                    if self.is_pad_row() {
                        "PRESS A PAD BUTTON"
                    } else {
                        "PRESS A NEW KEY"
                    }
                    .into(),
                );
                lines.push(format!("{} / START    CANCEL", name("pause")));
            } else {
                lines.push(format!(
                    "{} {} / LB RB    SELECT",
                    name("turn_left"),
                    name("turn_right")
                ));
                let (up, down) = if self.index <= 2 {
                    ("TOGGLE", "TOGGLE")
                } else if self.index < LABELS.len() {
                    ("INCREASE", "DECREASE")
                } else if self.is_pad_row() {
                    ("BIND PAD", "RESET ALL PAD")
                } else {
                    ("BIND KEY", "RESET ALL KEYS")
                };
                lines.push(format!("{} / Y    {up}", name("interact")));
                lines.push(format!("{} / X    {down}", name("attack")));
                lines.push(format!("{} / BACK    APPLY", name("swap")));
                lines.push(format!("{} / START    CANCEL", name("pause")));
            }
            lines.join("\n")
        }
    }

    #[test]
    fn draft_is_reversible_and_stale_preferences_cannot_overwrite_newer_choices() {
        let cfg = Settings::default();
        let mut m = Menu::new(&cfg);
        m.input(WindowInput {
            interact: true,
            ..Default::default()
        });
        assert!(m.draft.captions && !cfg.captions);
        assert!(matches!(
            m.input(WindowInput {
                pause: true,
                ..Default::default()
            }),
            Outcome::Cancel
        ));
        let dir = std::env::temp_dir().join(format!("aero-settings-{}", crate::session_identity()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, b"{}").unwrap();
        persist(&path, &cfg, &m.draft).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), m.draft);
        assert!(persist(&path, &cfg, &cfg).is_err());
        let mut invalid = m.draft.clone();
        invalid.effects = 101;
        assert!(persist(&path, &m.draft, &invalid).is_err());
        invalid.effects = 100;
        invalid.music = 101;
        assert!(persist(&path, &m.draft, &invalid).is_err());
        assert_eq!(Settings::load(&path).unwrap(), m.draft);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn accessibility_buses_controller_menu_and_legacy_v1_load() {
        let dir = std::env::temp_dir().join(format!("aero-access-{}", crate::session_identity()));
        fs::create_dir(&dir).unwrap();
        let legacy = dir.join("legacy.json");
        fs::write(
            &legacy,
            br#"{"version":1,"effects":80,"ambience":50,"captions":true}"#,
        )
        .unwrap();
        let loaded = Settings::load(&legacy).unwrap();
        assert_eq!(loaded.music, 100);
        assert_eq!(loaded.dialogue, 100);
        assert_eq!(loaded.flash_intensity, 100);
        assert_eq!(loaded.stick_sensitivity, 5);
        assert!(loaded.controller_bindings.is_empty());

        let mut m = Menu::new(&loaded);
        for _ in 0..7 {
            m.input(WindowInput {
                turn: 1,
                ..Default::default()
            });
        }
        m.input(WindowInput {
            attack: true,
            ..Default::default()
        });
        assert_eq!(m.draft.music, 90);
        m.input(WindowInput {
            turn: 1,
            ..Default::default()
        });
        m.input(WindowInput {
            attack: true,
            ..Default::default()
        });
        assert_eq!(m.draft.dialogue, 90);
        m.input(WindowInput {
            turn: 1,
            ..Default::default()
        });
        m.input(WindowInput {
            attack: true,
            ..Default::default()
        });
        assert_eq!(m.draft.flash_intensity, 90);
        m.input(WindowInput {
            turn: 1,
            ..Default::default()
        });
        m.input(WindowInput {
            interact: true,
            ..Default::default()
        });
        assert_eq!(m.draft.stick_sensitivity, 6);
        m.input(WindowInput {
            turn: 1,
            ..Default::default()
        });
        m.input(WindowInput {
            interact: true,
            ..Default::default()
        });
        assert!(m.capturing);
        m.input(WindowInput {
            pressed_pad_button: Some(2),
            ..Default::default()
        });
        assert!(m.capturing && m.warning.is_some());
        m.input(WindowInput {
            pressed_pad_button: Some(5),
            ..Default::default()
        });
        assert!(!m.capturing && m.draft.controller_bindings.get("jump") == Some(&5));
        assert!(matches!(
            m.input(WindowInput {
                swap: true,
                ..Default::default()
            }),
            Outcome::Apply
        ));
        fs::remove_dir_all(dir).unwrap();
    }
}
