//! SDL game controllers map to the same ordinary actions as the keyboard.
//! Require a neutral reading after attach or focus restoration.
use super::{WindowInput, P};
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
pub(super) struct Controller {
    device: P,
    state: State,
    next_scan: std::time::Instant,
    dead_zone: i16,
}
#[derive(Default)]
struct State {
    armed: bool,
    held: u32,
}
impl State {
    fn merge(&mut self, k: &mut WindowInput, buttons: u32, x: i8, y: i8) {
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
        let down = |n: u32| buttons & (1 << n) != 0;
        let on = |n: u32| pulse & (1 << n) != 0;
        if k.side == 0 {
            k.side = (x + down(14) as i8 - down(13) as i8).clamp(-1, 1);
        }
        if k.forward == 0 {
            k.forward = (y + down(11) as i8 - down(12) as i8).clamp(-1, 1);
        }
        if k.turn == 0 {
            k.turn = on(10) as i8 - on(9) as i8;
        }
        k.pause |= on(6);
        k.held_jump |= down(0);
        k.jump |= down(0);
        k.tap_side += on(14) as i8 - on(13) as i8;
        k.tap_forward += on(11) as i8 - on(12) as i8;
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
        k.retry |= on(1); // B retries while down. The simulation ignores retry while alive.
    }
}
impl Controller {
    pub(super) fn new(dead_zone: i16) -> Option<Self> {
        if unsafe { SDL_InitSubSystem(SUBSYSTEM) } != 0 {
            return None;
        }
        Some(Self {
            device: std::ptr::null_mut(),
            state: State::default(),
            next_scan: std::time::Instant::now(),
            dead_zone,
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
            if SDL_GameControllerGetAxis(self.device, 4) > self.dead_zone {
                buttons |= 1 << 15;
            }
            if SDL_GameControllerGetAxis(self.device, 5) > self.dead_zone {
                buttons |= 1 << 16;
            }
            let axis = |i| {
                let v = SDL_GameControllerGetAxis(self.device, i);
                (v > self.dead_zone) as i8 - (v < -self.dead_zone) as i8
            };
            self.state.merge(k, buttons, axis(0), -axis(1));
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
#[test]
fn controller_rearms_only_on_neutral() {
    let mut s = State::default();
    let mut k = WindowInput::default();
    s.merge(&mut k, 4, 1, 0);
    assert!(!k.attack && k.side == 0);
    s.merge(&mut k, 0, 0, 0);
    s.merge(&mut k, 4, 1, 0);
    assert!(k.attack && k.side == 1);
    let mut k = WindowInput::default();
    s.merge(&mut k, 4, 0, 0);
    assert!(!k.attack);
    k.unfocused = true;
    s.merge(&mut k, 0, 0, 0);
    k.unfocused = false;
    s.merge(&mut k, 4, 0, 0);
    assert!(!k.attack);
}
