//! EGL pbuffer owner. Must die *after* every GL resource and on the creating thread.
use std::{
    ffi::{c_char, c_void, CString},
    ptr,
};
type Ptr = *mut c_void;
/// EGL's initialize/terminate is per display, not per EGLContext. Share its lifetime across
/// instances (including those on separate threads). The raw key is used only as an identity.
static DISPLAYS: std::sync::Mutex<std::collections::BTreeMap<usize, usize>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());
#[derive(Copy, Clone)]
struct Current {
    display: Ptr,
    draw: Ptr,
    read: Ptr,
    context: Ptr,
}

#[link(name = "libEGL.so.1", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn eglGetDisplay(display: Ptr) -> Ptr;
    fn eglGetCurrentContext() -> Ptr;
    fn eglGetCurrentDisplay() -> Ptr;
    fn eglGetCurrentSurface(which: i32) -> Ptr;
    fn eglGetPlatformDisplay(platform: u32, display: Ptr, attrs: *const isize) -> Ptr;
    fn eglInitialize(d: Ptr, major: *mut i32, minor: *mut i32) -> u32;
    fn eglTerminate(d: Ptr) -> u32;
    fn eglBindAPI(api: u32) -> u32;
    fn eglChooseConfig(d: Ptr, attrs: *const i32, out: *mut Ptr, n: i32, count: *mut i32) -> u32;
    fn eglCreatePbufferSurface(d: Ptr, config: Ptr, attrs: *const i32) -> Ptr;
    fn eglCreateContext(d: Ptr, config: Ptr, share: Ptr, attrs: *const i32) -> Ptr;
    fn eglMakeCurrent(d: Ptr, draw: Ptr, read: Ptr, ctx: Ptr) -> u32;
    fn eglDestroyContext(d: Ptr, ctx: Ptr) -> u32;
    fn eglDestroySurface(d: Ptr, s: Ptr) -> u32;
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
    fn eglGetError() -> i32;
}
pub(crate) struct Egl {
    display: Ptr,
    surface: Ptr,
    context: Ptr,
    restore: Option<Current>,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
fn err(stage: &str) -> String {
    format!("EGL {stage}: 0x{:04x}; no render evidence", unsafe {
        eglGetError()
    })
}
impl Egl {
    pub(crate) fn new(w: u32, h: u32) -> Result<Self, String> {
        unsafe {
            let n = ptr::null_mut();
            let d = match std::env::var("AERO_EGL").as_deref() {
                Ok("default") => eglGetDisplay(n),
                Err(_) | Ok("surfaceless") => eglGetPlatformDisplay(0x31dd, n, ptr::null()),
                _ => return Err("AERO_EGL must be default or surfaceless".into()),
            };
            if d.is_null() {
                return Err(err("get display"));
            }
            {
                let mut owned = DISPLAYS.lock().unwrap_or_else(|e| e.into_inner());
                let count = owned.entry(d as usize).or_default();
                if *count == 0 && eglInitialize(d, n.cast(), n.cast()) == 0 {
                    owned.remove(&(d as usize));
                    return Err(err("initialize display"));
                }
                *count += 1;
            }
            let mut e = Self {
                display: d,
                surface: n,
                context: n,
                restore: None,
                _thread: Default::default(),
            };
            if eglBindAPI(0x30a2) == 0 {
                return Err(err("bind OpenGL"));
            }
            let attr = [
                0x3033, 1, 0x3040, 8, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3025, 24,
                0x3038,
            ];
            let mut conf = n;
            let mut count = 0;
            if eglChooseConfig(d, attr.as_ptr(), &mut conf, 1, &mut count) == 0 || count != 1 {
                return Err(err("choose RGBA8/depth24 pbuffer"));
            }
            e.surface = eglCreatePbufferSurface(
                d,
                conf,
                [0x3057, w as i32, 0x3056, h as i32, 0x3038].as_ptr(),
            );
            if e.surface.is_null() {
                return Err(err("create pbuffer"));
            }
            e.context = eglCreateContext(
                d,
                conf,
                n,
                [0x3098, 3, 0x30fb, 3, 0x30fd, 1, 0x3038].as_ptr(),
            );
            if e.context.is_null() {
                return Err(err("create OpenGL 3.3 core"));
            }
            e.bind()?;
            Ok(e)
        }
    }
    /// Called before dropping any GL-owning fields. Restore another context only if it
    /// was actually current on this thread when destruction began.
    pub(crate) fn prepare_destroy(&mut self) -> Result<(), String> {
        unsafe {
            let c = eglGetCurrentContext();
            if c == self.context {
                return Ok(());
            }
            self.restore = if c.is_null() {
                None
            } else {
                Some(Current {
                    context: c,
                    display: eglGetCurrentDisplay(),
                    draw: eglGetCurrentSurface(0x3059),
                    read: eglGetCurrentSurface(0x305a),
                })
            };
            self.bind()
        }
    }
    pub(crate) fn bind(&self) -> Result<(), String> {
        if unsafe { eglMakeCurrent(self.display, self.surface, self.surface, self.context) } == 0 {
            return Err(err("make current"));
        }
        Ok(())
    }
    pub(crate) fn proc(name: &str) -> *const c_void {
        CString::new(name)
            .ok()
            .map_or(ptr::null(), |s| unsafe { eglGetProcAddress(s.as_ptr()) })
    }
}
impl Drop for Egl {
    fn drop(&mut self) {
        unsafe {
            let n = ptr::null_mut();
            if !self.context.is_null() && eglGetCurrentContext() == self.context {
                if let Some(old) = self.restore {
                    if eglMakeCurrent(old.display, old.draw, old.read, old.context) == 0 {
                        eglMakeCurrent(self.display, n, n, n);
                    }
                } else {
                    eglMakeCurrent(self.display, n, n, n);
                }
            }
            if !self.context.is_null() {
                eglDestroyContext(self.display, self.context);
            }
            if !self.surface.is_null() {
                eglDestroySurface(self.display, self.surface);
            }
            let mut owned = DISPLAYS.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(references) = owned.get_mut(&(self.display as usize)) {
                *references -= 1;
                if *references == 0 {
                    owned.remove(&(self.display as usize));
                    // Do not tear down a display under a caller's foreign current context.
                    if eglGetCurrentDisplay() != self.display {
                        eglTerminate(self.display);
                    }
                }
            }
        }
    }
}
