//! SDL game controllers map to the same ordinary actions as the keyboard.
//! Require a neutral reading after attach or focus restoration.
use super::{WindowInput, P};
use std::collections::{BTreeMap, BTreeSet};

extern "C" {
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_QuitSubSystem(flags: u32);
    fn SDL_NumJoysticks() -> i32;
    fn SDL_IsGameController(index: i32) -> i32;
    fn SDL_GameControllerOpen(index: i32) -> P;
    fn SDL_GameControllerClose(p: P);
    fn SDL_GameControllerGetAttached(p: P) -> i32;
    fn SDL_GameControllerGetButton(p: P, button: i32) -> u8;
    fn SDL_GameControllerGetAxis(p: P, axis: i32) -> i16;
}

const SUBSYSTEM: u32 = 0x2000;
pub const PAD_ACTIONS: [(&str, u8); 12] = [
    ("jump", 0),
    ("dash", 1),
    ("attack", 2),
    ("interact", 3),
    ("swap", 4),
    ("pause", 6),
    ("slide", 7),
    ("tune", 8),
    ("turn_left", 9),
    ("turn_right", 10),
    ("interrupt", 15),
    ("dive", 16),
];

pub fn pad_button_name(id: u8) -> &'static str {
    match id {
        0 => "A",
        1 => "B",
        2 => "X",
        3 => "Y",
        4 => "BACK",
        5 => "GUIDE",
        6 => "START",
        7 => "LSTICK",
        8 => "RSTICK",
        9 => "LB",
        10 => "RB",
        15 => "LT",
        16 => "RT",
        _ => "",
    }
}

pub fn validate_pad_bindings(keys: &BTreeMap<String, u8>) -> Result<[u8; 17], String> {
    let mut map = std::array::from_fn(|i| i as u8);
    let mut seen = BTreeSet::new();
    if keys
        .keys()
        .any(|k| !PAD_ACTIONS.iter().any(|(a, _)| a == k))
    {
        return Err("unknown controller control".into());
    }
    for (name, default_btn) in PAD_ACTIONS {
        let btn = keys.get(name).copied().unwrap_or(default_btn);
        if pad_button_name(btn).is_empty() || !seen.insert(btn) {
            return Err(format!("conflicting or invalid button for {name}"));
        }
        map[default_btn as usize] = btn;
    }
    Ok(map)
}

pub(super) struct Controller {
    device: P,
    state: State,
    next_scan: std::time::Instant,
    dead_zone: i16,
    sensitivity: u8,
    map: [u8; 17],
}
#[derive(Default)]
struct State {
    armed: bool,
    held: u32,
}
impl State {
    fn merge(&mut self, k: &mut WindowInput, map: &[u8; 17], buttons: u32, x: i8, y: i8) {
        if k.focus_reset || k.unfocused {
            self.armed = false;
            self.held = 0;
            return;
        }
        if !self.armed {
            self.armed = buttons == 0 && x == 0 && y == 0;
            return;
        }
        let pulse = buttons & !self.held;
        self.held = buttons;
        if let Some(btn) =
            (0u8..=16).find(|b| (pulse & (1 << b)) != 0 && !pad_button_name(*b).is_empty())
        {
            if k.pressed_pad_button.is_none() {
                k.pressed_pad_button = Some(btn);
            }
        }
        let raw_down = |n: u32| buttons & (1 << n) != 0;
        let raw_on = |n: u32| pulse & (1 << n) != 0;
        let down = |default_btn: usize| buttons & (1 << map[default_btn]) != 0;
        let on = |default_btn: usize| pulse & (1 << map[default_btn]) != 0;
        if k.side == 0 {
            k.side = (x + raw_down(14) as i8 - raw_down(13) as i8).clamp(-1, 1);
        }
        if k.forward == 0 {
            k.forward = (y + raw_down(11) as i8 - raw_down(12) as i8).clamp(-1, 1);
        }
        if k.turn == 0 {
            k.turn = on(10) as i8 - on(9) as i8;
        }
        k.pause |= on(6);
        k.held_jump |= down(0);
        k.jump |= down(0);
        k.tap_side += raw_on(14) as i8 - raw_on(13) as i8;
        k.tap_forward += raw_on(11) as i8 - raw_on(12) as i8;
        k.tap_slide |= on(7);
        k.tap_dive |= on(16);
        k.dash |= on(1);
        k.attack |= on(2);
        k.interact |= on(3);
        k.swap |= on(4);
        k.slide |= down(7);
        k.tune |= on(8);
        k.interrupt |= on(15);
        k.dive |= down(16);
        k.retry |= on(1);
    }
}

fn effective_dead_zone(dead_zone: i16, sensitivity: u8) -> i16 {
    let sens = i32::from(sensitivity.clamp(1, 10));
    (i32::from(dead_zone) * 5 / sens).clamp(1000, 30000) as i16
}

impl Controller {
    pub(super) fn new(
        dead_zone: i16,
        pad_keys: &BTreeMap<String, u8>,
        sensitivity: u8,
    ) -> Option<Self> {
        let map = validate_pad_bindings(pad_keys).ok()?;
        if unsafe { SDL_InitSubSystem(SUBSYSTEM) } != 0 {
            return None;
        }
        Some(Self {
            device: std::ptr::null_mut(),
            state: State::default(),
            next_scan: std::time::Instant::now(),
            dead_zone,
            sensitivity: sensitivity.clamp(1, 10),
            map,
        })
    }
    pub(super) fn merge(&mut self, k: &mut WindowInput) {
        unsafe {
            if !self.device.is_null() && SDL_GameControllerGetAttached(self.device) == 0 {
                SDL_GameControllerClose(self.device);
                self.device = std::ptr::null_mut();
                self.state = State::default();
                k.focus_reset = true;
            }
            if self.device.is_null() {
                let now = std::time::Instant::now();
                if now < self.next_scan {
                    return;
                }
                self.next_scan = now + std::time::Duration::from_secs(1);
                for n in 0..SDL_NumJoysticks() {
                    if SDL_IsGameController(n) != 0 {
                        self.device = SDL_GameControllerOpen(n);
                        if !self.device.is_null() {
                            break;
                        }
                    }
                }
                if self.device.is_null() {
                    return;
                }
            }
            let mut buttons = 0;
            for i in 0..15 {
                if SDL_GameControllerGetButton(self.device, i) != 0 {
                    buttons |= 1 << i;
                }
            }
            let thresh = effective_dead_zone(self.dead_zone, self.sensitivity);
            if SDL_GameControllerGetAxis(self.device, 4) > self.dead_zone {
                buttons |= 1 << 15;
            }
            if SDL_GameControllerGetAxis(self.device, 5) > self.dead_zone {
                buttons |= 1 << 16;
            }
            let axis = |i| {
                let v = SDL_GameControllerGetAxis(self.device, i);
                (v > thresh) as i8 - (v < -thresh) as i8
            };
            self.state.merge(k, &self.map, buttons, axis(0), -axis(1));
        }
    }
}
impl Drop for Controller {
    fn drop(&mut self) {
        unsafe {
            if !self.device.is_null() {
                SDL_GameControllerClose(self.device);
            }
            SDL_QuitSubSystem(SUBSYSTEM);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controller_rearms_only_on_neutral() {
        let map = validate_pad_bindings(&BTreeMap::new()).unwrap();
        let mut s = State::default();
        let mut k = WindowInput::default();
        s.merge(&mut k, &map, 4, 1, 0);
        assert!(!k.attack && k.side == 0);
        s.merge(&mut k, &map, 0, 0, 0);
        s.merge(&mut k, &map, 4, 1, 0);
        assert!(k.attack && k.side == 1 && k.pressed_pad_button == Some(2));
        let mut k = WindowInput::default();
        s.merge(&mut k, &map, 4, 0, 0);
        assert!(!k.attack);
        k.unfocused = true;
        s.merge(&mut k, &map, 0, 0, 0);
        k.unfocused = false;
        s.merge(&mut k, &map, 4, 0, 0);
        assert!(!k.attack);
    }

    #[test]
    fn controller_remapping_conflicts_and_sensitivity_work() {
        let mut custom = BTreeMap::new();
        custom.insert("attack".into(), 0);
        custom.insert("jump".into(), 2);
        let map = validate_pad_bindings(&custom).unwrap();
        let mut s = State::default();
        let mut k = WindowInput::default();
        s.merge(&mut k, &map, 0, 0, 0);
        s.merge(&mut k, &map, 1 << 0, 0, 0);
        assert!(k.attack && !k.jump);

        let mut conflict = BTreeMap::new();
        conflict.insert("attack".into(), 0);
        assert!(validate_pad_bindings(&conflict).is_err());

        let mut unknown = BTreeMap::new();
        unknown.insert("fly".into(), 0);
        assert!(validate_pad_bindings(&unknown).is_err());

        let mut dpad = BTreeMap::new();
        dpad.insert("attack".into(), 11);
        assert!(validate_pad_bindings(&dpad).is_err());

        assert_eq!(effective_dead_zone(12000, 5), 12000);
        assert!(effective_dead_zone(12000, 10) < effective_dead_zone(12000, 5));
        assert!(effective_dead_zone(12000, 1) > effective_dead_zone(12000, 5));
    }
}
