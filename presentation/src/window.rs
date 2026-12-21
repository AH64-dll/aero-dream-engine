//! SDL2 desktop host; ordinary keyboard events, no simulation state mutation or debug verbs.
use crate::Capture;
use std::ffi::{c_char, c_void, CStr};
type P = *mut c_void;
#[path = "controller.rs"]
mod controller;
pub use controller::PAD_ACTIONS;
pub const ACTIONS: [(&str, usize); 19] = [
    ("quit", 41),
    ("pause", 19),
    ("right", 7),
    ("left", 4),
    ("forward", 26),
    ("back", 22),
    ("turn_right", 8),
    ("turn_left", 20),
    ("interact", 9),
    ("attack", 13),
    ("attack_alt", 44),
    ("interrupt", 14),
    ("dash", 225),
    ("slide", 224),
    ("jump", 6),
    ("dive", 25),
    ("tune", 21),
    ("swap", 43),
    ("retry", 40),
];
fn remap(keys: &std::collections::BTreeMap<String, usize>) -> Result<[usize; 512], String> {
    let mut map = std::array::from_fn(|i| i);
    let mut seen = std::collections::BTreeSet::new();
    if keys.keys().any(|k| !ACTIONS.iter().any(|(a, _)| a == k)) {
        return Err("unknown control".into());
    }
    for (name, id) in ACTIONS {
        let code = keys.get(name).copied().unwrap_or(id);
        if !(4..=286).contains(&code) || !seen.insert(code) {
            return Err(format!("conflicting or invalid key for {name}"));
        }
        map[id] = code;
    }
    Ok(map)
}
#[test]
fn key_conflict_rejected() {
    let mut keys = std::collections::BTreeMap::new();
    keys.insert("jump".into(), 9);
    assert!(remap(&keys).is_err());
    keys.insert("interact".into(), 6);
    assert_eq!(remap(&keys).unwrap()[9], 6);
}
#[link(name = "libSDL2-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn SDL_GL_SetAttribute(attr: i32, value: i32) -> i32;
    fn SDL_GL_CreateContext(window: P) -> P;
    fn SDL_GL_DeleteContext(context: P);
    fn SDL_GL_MakeCurrent(window: P, context: P) -> i32;
    fn SDL_GL_GetCurrentContext() -> P;
    fn SDL_GL_SetSwapInterval(interval: i32) -> i32;
    fn SDL_GL_GetSwapInterval() -> i32;
    fn SDL_GL_GetDrawableSize(window: P, w: *mut i32, h: *mut i32);
    fn SDL_GL_GetProcAddress(name: *const c_char) -> *const c_void;
    fn SDL_GL_SwapWindow(window: P);
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_QuitSubSystem(flags: u32);
    fn SDL_GetError() -> *const c_char;
    fn SDL_CreateWindow(title: *const c_char, x: i32, y: i32, w: i32, h: i32, flags: u32) -> P;
    fn SDL_DestroyWindow(w: P);
    fn SDL_CreateRenderer(w: P, idx: i32, flags: u32) -> P;
    fn SDL_DestroyRenderer(r: P);
    fn SDL_CreateTexture(r: P, fmt: u32, access: i32, w: i32, h: i32) -> P;
    fn SDL_DestroyTexture(t: P);
    fn SDL_UpdateTexture(t: P, rect: P, pixels: *const c_void, pitch: i32) -> i32;
    fn SDL_RenderClear(r: P) -> i32;
    fn SDL_RenderCopy(r: P, t: P, src: P, dst: P) -> i32;
    fn SDL_RenderPresent(r: P);
    fn SDL_PollEvent(e: *mut AlignedEvent) -> i32;
    fn SDL_GetWindowID(w: P) -> u32;
    fn SDL_SetWindowTitle(w: P, title: *const c_char);
    fn SDL_GetWindowFlags(w: P) -> u32;
    fn SDL_GetScancodeName(code: i32) -> *const c_char;
    fn SDL_GetCurrentVideoDriver() -> *const c_char;
}
#[repr(C, align(8))]
struct AlignedEvent([u8; 64]);
fn errmsg() -> String {
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
pub struct Window {
    window: P,
    gl: P,
    renderer: P,
    tex: P,
    w: u32,
    h: u32,
    window_id: u32,
    input: InputState,
    controller: Option<controller::Controller>,
    pub driver: String,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowInput {
    pub quit: bool,
    pub close_requested: bool,
    pub pressed_key: Option<usize>,
    pub pressed_pad_button: Option<u8>,
    pub tap_side: i8,
    pub tap_forward: i8,
    pub tap_slide: bool,
    pub tap_dive: bool,
    pub held_jump: bool,
    pub pause: bool,
    pub side: i8,
    pub forward: i8,
    pub turn: i8,
    pub interact: bool,
    pub attack: bool,
    pub interrupt: bool,
    pub dash: bool,
    pub slide: bool,
    pub jump: bool,
    pub dive: bool,
    pub tune: bool,
    pub swap: bool,
    pub retry: bool,
    pub unfocused: bool,
    /// Focus was lost at any time in this batch, even if already regained. Clear pre-loss pending actions.
    pub focus_reset: bool,
}
// SDL2's C event header shares type/timestamp/windowID across keyboard and window events.
// SDL_KeyboardEvent.repeat is at byte 13; keysym.scancode begins at aligned byte 16.
// Unlike a post-queue SDL_GetKeyboardState snapshot, this retains short pressed-and-released taps.
struct InputState {
    focused: bool,
    focus_reset: bool,
    map: [usize; 512],
    held: [bool; 512],
    pressed: [bool; 512],
    quit: bool,
}
impl InputState {
    fn new(focused: bool) -> Self {
        Self {
            focused,
            focus_reset: false,
            map: std::array::from_fn(|i| i),
            held: [false; 512],
            pressed: [false; 512],
            quit: false,
        }
    }
    fn start_batch(&mut self) {
        self.pressed.fill(false);
        self.focus_reset = false;
        self.quit = false;
    }
    fn set_focus(&mut self, focused: bool) {
        if self.focused && !focused {
            self.focus_reset = true;
            self.pressed.fill(false);
            self.held.fill(false);
        }
        self.focused = focused;
    }
    fn event(&mut self, owner: u32, event: &AlignedEvent) {
        let e = &event.0;
        let kind = u32::from_ne_bytes(e[..4].try_into().unwrap());
        if kind == 0x100 {
            self.quit = true;
        }
        if owner != u32::from_ne_bytes(e[8..12].try_into().unwrap()) {
            return;
        }
        match kind {
            0x200 => match e[12] {
                12 => self.set_focus(true),
                13 => self.set_focus(false),
                14 => self.quit = true,
                _ => {}
            },
            0x300 | 0x301 if self.focused => {
                let key = u32::from_ne_bytes(e[16..20].try_into().unwrap()) as usize;
                if key >= self.held.len() {
                    return;
                }
                if kind == 0x301 {
                    self.held[key] = false;
                } else if e[13] == 0 {
                    self.pressed[key] |= !self.held[key];
                    self.held[key] = true;
                }
            }
            _ => {}
        }
    }
    fn input(&self) -> WindowInput {
        let on = |i: usize| self.pressed[self.map[i]];
        let now = |i: usize| self.held[self.map[i]];
        WindowInput {
            quit: self.quit || on(41),
            close_requested: self.quit,
            pressed_key: self.pressed.iter().position(|v| *v),
            pressed_pad_button: None,
            tap_side: on(7) as i8 - on(4) as i8,
            tap_forward: on(26) as i8 - on(22) as i8,
            tap_slide: on(224),
            tap_dive: on(25),
            held_jump: now(6),
            pause: on(19),
            unfocused: !self.focused,
            focus_reset: self.focus_reset,
            side: now(7) as i8 - now(4) as i8,
            forward: now(26) as i8 - now(22) as i8,
            turn: on(8) as i8 - on(20) as i8,
            interact: on(9),
            attack: on(13) || on(44),
            interrupt: on(14),
            dash: on(225),
            slide: now(224),
            jump: now(6) || on(6),
            dive: now(25),
            tune: on(21),
            swap: on(43),
            retry: on(40),
        }
    }
}
impl Window {
    pub fn new(w: u32, h: u32) -> Result<Self, String> {
        Self::create(w, h, None)
    }
    pub(crate) fn gl_window(w: u32, h: u32, vsync: bool) -> Result<Self, String> {
        Self::create(w, h, Some(vsync))
    }
    pub(crate) fn bind(&self) -> Result<(), String> {
        unsafe {
            if self.gl.is_null() {
                return Err("no desktop GL context".into());
            }
            if SDL_GL_GetCurrentContext() != self.gl
                && SDL_GL_MakeCurrent(self.window, self.gl) != 0
            {
                return Err(errmsg());
            }
        }
        Ok(())
    }
    pub(crate) fn proc(name: &str) -> *const c_void {
        std::ffi::CString::new(name).map_or(std::ptr::null(), |s| unsafe {
            SDL_GL_GetProcAddress(s.as_ptr())
        })
    }
    pub(crate) fn swap(&self) {
        unsafe { SDL_GL_SwapWindow(self.window) }
    }
    fn create(w: u32, h: u32, gl: Option<bool>) -> Result<Self, String> {
        if !(16..=4096).contains(&w) || !(16..=4096).contains(&h) {
            return Err("invalid framebuffer extent".into());
        }
        unsafe {
            if SDL_Init(0x20) != 0 {
                return Err(errmsg());
            };
            let n = std::ptr::null_mut();
            let mut o = Self {
                window: n,
                gl: n,
                renderer: n,
                tex: n,
                w,
                h,
                window_id: 0,
                input: InputState::new(false),
                controller: None,
                driver: String::new(),
            };
            let driver = SDL_GetCurrentVideoDriver();
            if !driver.is_null() {
                o.driver = CStr::from_ptr(driver).to_string_lossy().into_owned()
            }
            if gl.is_some() {
                // SDL_GLattr: RGB8, alpha8, double buffer, depth24, GL 3.3 core.
                for (attr, val) in [
                    (0, 8),
                    (1, 8),
                    (2, 8),
                    (3, 8),
                    (5, 1),
                    (6, 24),
                    (17, 3),
                    (18, 3),
                    (21, 1),
                ] {
                    if SDL_GL_SetAttribute(attr, val) != 0 {
                        return Err(errmsg());
                    }
                }
            }
            o.window = SDL_CreateWindow(
                c"AERO DREAM | WASD  Q/E turn  F valve  J strike  LShift dash  Esc exit"
                    .as_ptr()
                    .cast(),
                0x2fff0000,
                0x2fff0000,
                w as i32,
                h as i32,
                if gl.is_some() {
                    0x04 | 0x02
                } else {
                    0x04 | 0x20
                },
            );
            if o.window.is_null() {
                return Err(errmsg());
            }
            o.window_id = SDL_GetWindowID(o.window);
            if o.window_id == 0 {
                return Err(errmsg());
            }
            o.input.set_focus(SDL_GetWindowFlags(o.window) & 0x200 != 0);
            if let Some(vsync) = gl {
                o.gl = SDL_GL_CreateContext(o.window);
                if o.gl.is_null() {
                    return Err(errmsg());
                }
                o.bind()?;
                let (mut dw, mut dh) = (0, 0);
                SDL_GL_GetDrawableSize(o.window, &mut dw, &mut dh);
                if (dw, dh) != (w as i32, h as i32) {
                    return Err(format!("drawable size mismatch {dw}x{dh}"));
                }
                if SDL_GL_SetSwapInterval(i32::from(vsync)) != 0
                    && SDL_GL_GetSwapInterval() != i32::from(vsync)
                {
                    return Err(format!("swap interval unavailable: {}", errmsg()));
                }
                o.driver
                    .push_str(&format!(" GL {dw}x{dh} swap={}", SDL_GL_GetSwapInterval()));
                return Ok(o);
            }
            // The PBR device is separate. SDL's software presenter does not switch the EGL context.
            o.renderer = SDL_CreateRenderer(o.window, -1, 1);
            if o.renderer.is_null() {
                return Err(errmsg());
            }
            let rgba32 = if cfg!(target_endian = "little") {
                0x16762004
            } else {
                0x16462004
            };
            o.tex = SDL_CreateTexture(o.renderer, rgba32, 1, w as i32, h as i32);
            if o.tex.is_null() {
                return Err(errmsg());
            }
            Ok(o)
        }
    }
    pub fn set_title(&self, title: &str) -> Result<(), String> {
        let title = std::ffi::CString::new(title).map_err(|_| "window title contains NUL")?;
        unsafe { SDL_SetWindowTitle(self.window, title.as_ptr()) };
        Ok(())
    }
    pub fn key_name(code: usize) -> String {
        if code >= 512 {
            return "Unknown".into();
        }
        unsafe {
            let ptr = SDL_GetScancodeName(code as i32);
            if ptr.is_null() {
                return "Unknown".into();
            }
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
    pub fn validate_bindings(
        keys: &std::collections::BTreeMap<String, usize>,
    ) -> Result<(), String> {
        remap(keys).map(|_| ())
    }
    pub fn validate_controller_bindings(
        keys: &std::collections::BTreeMap<String, u8>,
    ) -> Result<(), String> {
        controller::validate_pad_bindings(keys).map(|_| ())
    }
    pub fn pad_button_name(id: u8) -> &'static str {
        controller::pad_button_name(id)
    }
    pub fn configure(
        &mut self,
        keys: &std::collections::BTreeMap<String, usize>,
        dead_zone: i16,
    ) -> Result<(), String> {
        self.configure_controls(keys, dead_zone, &std::collections::BTreeMap::new(), 5)
    }
    pub fn configure_controls(
        &mut self,
        keys: &std::collections::BTreeMap<String, usize>,
        dead_zone: i16,
        pad_keys: &std::collections::BTreeMap<String, u8>,
        stick_sensitivity: u8,
    ) -> Result<(), String> {
        if !(1000..=30000).contains(&dead_zone) || !(1..=10).contains(&stick_sensitivity) {
            return Err("dead zone must be 1000..30000 and stick sensitivity 1..10".into());
        }
        self.input.map = remap(keys)?;
        controller::validate_pad_bindings(pad_keys)?;
        self.controller = controller::Controller::new(dead_zone, pad_keys, stick_sensitivity);
        Ok(())
    }
    pub fn poll(&mut self) -> WindowInput {
        self.input.start_batch();
        unsafe {
            let mut event = AlignedEvent([0; 64]);
            while SDL_PollEvent(&mut event) == 1 {
                self.input.event(self.window_id, &event);
            }
            // Never let a stalled/missing focus notification retain input on an unfocused window.
            self.input
                .set_focus(SDL_GetWindowFlags(self.window) & 0x200 != 0);
        }
        let mut k = self.input.input();
        if let Some(pad) = &mut self.controller {
            pad.merge(&mut k);
        }
        k
    }
    pub fn show(&mut self, f: &Capture) -> Result<(), String> {
        if self.renderer.is_null() || self.tex.is_null() {
            return Err("copy requires an SDL texture window".into());
        }
        f.require(&f.tag)?;
        if (f.width, f.height) != (self.w, self.h) {
            return Err("SDL frame extent differs".into());
        }
        unsafe {
            let n = std::ptr::null_mut();
            if SDL_UpdateTexture(self.tex, n, f.pixels.as_ptr().cast(), (self.w * 4) as i32) != 0
                || SDL_RenderClear(self.renderer) != 0
                || SDL_RenderCopy(self.renderer, self.tex, n, n) != 0
            {
                return Err(errmsg());
            }
            SDL_RenderPresent(self.renderer)
        }
        Ok(())
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        self.controller.take();
        unsafe {
            if !self.gl.is_null() {
                SDL_GL_DeleteContext(self.gl);
            }
            if !self.tex.is_null() {
                SDL_DestroyTexture(self.tex)
            }
            if !self.renderer.is_null() {
                SDL_DestroyRenderer(self.renderer)
            }
            if !self.window.is_null() {
                SDL_DestroyWindow(self.window)
            }
            SDL_QuitSubSystem(0x20);
        }
    }
}

#[repr(C)]
struct AudioSpec {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: Option<unsafe extern "C" fn(P, *mut u8, i32)>,
    userdata: P,
}
extern "C" {
    fn SDL_OpenAudioDevice(
        name: *const c_char,
        capture: i32,
        desired: *const AudioSpec,
        obtained: *mut AudioSpec,
        allowed: i32,
    ) -> u32;
    fn SDL_GetQueuedAudioSize(dev: u32) -> u32;
    fn SDL_QueueAudio(dev: u32, data: *const c_void, len: u32) -> i32;
    fn SDL_PauseAudioDevice(dev: u32, paused: i32);
    fn SDL_CloseAudioDevice(dev: u32);
    fn SDL_GetCurrentAudioDriver() -> *const c_char;
}
/// Own actual SDL output if available; queuing is not evidence of physical audibility.
pub struct Playback {
    dev: u32,
    pub driver: String,
}
impl Playback {
    pub fn new() -> Result<Self, String> {
        unsafe {
            if SDL_Init(0x10) != 0 {
                return Err(errmsg());
            }
            let spec = AudioSpec {
                freq: 48_000,
                format: if cfg!(target_endian = "little") {
                    0x8010
                } else {
                    0x9010
                },
                channels: 1,
                silence: 0,
                samples: 1024,
                padding: 0,
                size: 0,
                callback: None,
                userdata: std::ptr::null_mut(),
            };
            let dev = SDL_OpenAudioDevice(std::ptr::null(), 0, &spec, std::ptr::null_mut(), 0);
            if dev == 0 {
                let msg = errmsg();
                SDL_QuitSubSystem(0x10);
                return Err(msg);
            }
            let dr = SDL_GetCurrentAudioDriver();
            let driver = if dr.is_null() {
                "unspecified".into()
            } else {
                CStr::from_ptr(dr).to_string_lossy().into_owned()
            };
            SDL_PauseAudioDevice(dev, 0);
            Ok(Self { dev, driver })
        }
    }
    pub fn queue(&self, block: &crate::sound::Mix) -> Result<(), String> {
        if block.pcm.len() > 96000 {
            return Err("audio block exceeds 2 seconds".into());
        }
        if self.queued_bytes() + block.pcm.len() as u32 * 2 > 192000 {
            return Err("output device backlog; audio not credited".into());
        }
        if unsafe {
            SDL_QueueAudio(
                self.dev,
                block.pcm.as_ptr().cast(),
                (block.pcm.len() * 2) as u32,
            )
        } != 0
        {
            return Err(errmsg());
        }
        Ok(())
    }
    pub fn queued_bytes(&self) -> u32 {
        unsafe { SDL_GetQueuedAudioSize(self.dev) }
    }
}
impl Drop for Playback {
    fn drop(&mut self) {
        unsafe {
            SDL_CloseAudioDevice(self.dev);
            SDL_QuitSubSystem(0x10);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern "C" {
        fn SDL_PushEvent(e: *mut AlignedEvent) -> i32;
        fn SDL_GetKeyboardState(len: *mut i32) -> *const u8;
    }
    fn event(kind: u32, owner: u32, code: u8, repeat: u8, scan: u32) -> AlignedEvent {
        let mut e = AlignedEvent([0; 64]);
        e.0[..4].copy_from_slice(&kind.to_ne_bytes());
        e.0[8..12].copy_from_slice(&owner.to_ne_bytes());
        e.0[12] = code;
        e.0[13] = repeat;
        e.0[16..20].copy_from_slice(&scan.to_ne_bytes());
        e
    }
    #[test]
    fn movement_taps_survive_a_single_poll_without_becoming_holds() {
        let mut state = InputState::new(true);
        for key in [4, 26, 224, 25, 6] {
            state.event(1, &event(0x300, 1, 0, 0, key));
            state.event(1, &event(0x301, 1, 0, 0, key));
        }
        let k = state.input();
        assert_eq!(
            (k.tap_side, k.tap_forward, k.side, k.forward),
            (-1, 1, 0, 0)
        );
        assert!(k.tap_slide && k.tap_dive && k.jump);
        assert!(!k.slide && !k.dive && !k.held_jump);
        state.start_batch();
        assert_eq!(state.input().tap_forward, 0);
    }
    #[test]
    fn actual_sdl_queue_preserves_same_batch_attack_tune_and_jump() {
        const OWN: u32 = 73;
        const SDL_INIT_EVENTS: u32 = 0x4000;
        struct EventSubsystem;
        impl Drop for EventSubsystem {
            fn drop(&mut self) {
                unsafe { SDL_QuitSubSystem(SDL_INIT_EVENTS) };
            }
        }
        unsafe {
            assert_eq!(SDL_Init(SDL_INIT_EVENTS), 0, "{}", errmsg());
            let _session = EventSubsystem;
            let mut state = InputState::new(true);
            for (kind, key, owner) in [
                (0x300, 13, OWN),
                (0x301, 13, OWN),
                (0x300, 21, OWN),
                (0x301, 21, OWN),
                (0x300, 6, OWN),
                (0x301, 6, OWN),
                (0x300, 9, OWN + 1),
                (0x301, 9, OWN + 1),
            ] {
                assert_eq!(SDL_PushEvent(&mut event(kind, owner, 0, 0, key)), 1);
            }
            let mut e = AlignedEvent([0; 64]);
            let mut consumed = 0;
            while SDL_PollEvent(&mut e) == 1 {
                consumed += 1;
                state.event(OWN, &e);
            }
            assert_eq!(consumed, 8);
            let old = SDL_GetKeyboardState(std::ptr::null_mut());
            assert!(!old.is_null());
            // All taps are already up. The old final-state-only approach cannot produce any of them.
            assert_eq!((*old.add(13), *old.add(21), *old.add(6)), (0, 0, 0));
            let seen = state.input();
            assert!(seen.attack && seen.tune && seen.jump && !seen.interact);
            state.start_batch();
            let next = state.input();
            assert!(!next.attack && !next.tune && !next.jump);
        }
    }
    #[test]
    fn input_focus_clears_held_and_old_edges_and_ignores_repeat_until_fresh_press() {
        let mut input = InputState::new(true);
        let owner = 4;
        input.event(owner, &event(0x300, owner, 0, 0, 26)); // W
        input.event(owner, &event(0x300, owner, 0, 0, 9)); // F
        assert_eq!(input.input().forward, 1);
        assert!(input.input().interact);
        input.event(owner, &event(0x200, owner, 13, 0, 0));
        input.event(owner, &event(0x300, owner, 0, 0, 13)); // ignored while focus absent
        input.event(owner, &event(0x200, owner, 12, 0, 0)); // regain this same poll
        input.event(owner, &event(0x300, owner, 0, 1, 26)); // carried repeat
        let result = input.input();
        assert!(result.focus_reset && !result.unfocused && !result.interact && !result.attack);
        assert_eq!(result.forward, 0);
        input.start_batch();
        input.event(owner, &event(0x301, owner, 0, 0, 26));
        input.event(owner, &event(0x300, owner, 0, 0, 26));
        input.event(owner, &event(0x300, owner, 0, 0, 9));
        let result = input.input();
        assert!(!result.focus_reset && result.interact && result.forward == 1);
        input.start_batch();
        input.event(owner, &event(0x300, owner, 0, 1, 9));
        assert!(!input.input().interact);
        input.set_focus(false);
        assert!(input.input().unfocused && input.input().forward == 0);
    }
}
