//! Direct EGL 1.4 + OpenGL ES 3.0 window surface wrapper for Android NativeWindow.
//! Designed for broad compatibility across arm64-v8a GPUs and x86_64 SwiftShader/ANGLE emulators.

#![cfg(target_os = "android")]

use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

pub type EGLDisplay = *mut c_void;
pub type EGLConfig = *mut c_void;
pub type EGLContext = *mut c_void;
pub type EGLSurface = *mut c_void;
pub type EGLNativeWindowType = *mut c_void;
pub type EGLBoolean = u32;
pub type EGLenum = u32;

const EGL_FALSE: EGLBoolean = 0;
const EGL_DEFAULT_DISPLAY: *mut c_void = ptr::null_mut();
const EGL_NO_DISPLAY: EGLDisplay = ptr::null_mut();
const EGL_NO_CONTEXT: EGLContext = ptr::null_mut();
const EGL_NO_SURFACE: EGLSurface = ptr::null_mut();
const EGL_RENDERABLE_TYPE: c_int = 0x3040;
const EGL_SURFACE_TYPE: c_int = 0x3033;
const EGL_WINDOW_BIT: c_int = 0x0004;
const EGL_RED_SIZE: c_int = 0x3024;
const EGL_GREEN_SIZE: c_int = 0x3023;
const EGL_BLUE_SIZE: c_int = 0x3022;
const EGL_ALPHA_SIZE: c_int = 0x3021;
const EGL_DEPTH_SIZE: c_int = 0x3025;
const EGL_NONE: c_int = 0x3038;
const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;
const EGL_OPENGL_ES3_BIT: c_int = 0x0040;
const EGL_OPENGL_ES2_BIT: c_int = 0x0004;
const EGL_OPENGL_ES_API: EGLenum = 0x30A0;
const EGL_WIDTH: c_int = 0x3057;
const EGL_HEIGHT: c_int = 0x3056;

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetDisplay(display_id: *mut c_void) -> EGLDisplay;
    fn eglInitialize(dpy: EGLDisplay, major: *mut c_int, minor: *mut c_int) -> EGLBoolean;
    fn eglBindAPI(api: EGLenum) -> EGLBoolean;
    fn eglChooseConfig(
        dpy: EGLDisplay,
        attrib_list: *const c_int,
        configs: *mut EGLConfig,
        config_size: c_int,
        num_config: *mut c_int,
    ) -> EGLBoolean;
    fn eglCreateContext(
        dpy: EGLDisplay,
        config: EGLConfig,
        share_context: EGLContext,
        attrib_list: *const c_int,
    ) -> EGLContext;
    fn eglCreateWindowSurface(
        dpy: EGLDisplay,
        config: EGLConfig,
        win: EGLNativeWindowType,
        attrib_list: *const c_int,
    ) -> EGLSurface;
    fn eglMakeCurrent(
        dpy: EGLDisplay,
        draw: EGLSurface,
        read: EGLSurface,
        ctx: EGLContext,
    ) -> EGLBoolean;
    fn eglSwapBuffers(dpy: EGLDisplay, surface: EGLSurface) -> EGLBoolean;
    fn eglSwapInterval(dpy: EGLDisplay, interval: c_int) -> EGLBoolean;
    fn eglDestroySurface(dpy: EGLDisplay, surface: EGLSurface) -> EGLBoolean;
    fn eglDestroyContext(dpy: EGLDisplay, ctx: EGLContext) -> EGLBoolean;
    fn eglTerminate(dpy: EGLDisplay) -> EGLBoolean;
    fn eglQuerySurface(
        dpy: EGLDisplay,
        surface: EGLSurface,
        attribute: c_int,
        value: *mut c_int,
    ) -> EGLBoolean;
    fn eglGetProcAddress(procname: *const c_char) -> *const c_void;
}

pub struct EglState {
    display: EGLDisplay,
    config: EGLConfig,
    context: EGLContext,
    surface: EGLSurface,
    pub width: i32,
    pub height: i32,
}

unsafe impl Send for EglState {}

impl EglState {
    pub fn init(native_window: EGLNativeWindowType) -> Result<Self, String> {
        unsafe {
            let display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
            if display == EGL_NO_DISPLAY {
                return Err("eglGetDisplay failed".into());
            }
            let mut major = 0;
            let mut minor = 0;
            if eglInitialize(display, &mut major, &mut minor) == EGL_FALSE {
                return Err("eglInitialize failed".into());
            }
            eglBindAPI(EGL_OPENGL_ES_API);

            // Try ES3 + 24-bit depth first; fallback to ES3/ES2-bit + 16-bit depth for quirky emulators.
            let candidates: &[[c_int; 15]] = &[
                [
                    EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
                    EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                    EGL_RED_SIZE, 8,
                    EGL_GREEN_SIZE, 8,
                    EGL_BLUE_SIZE, 8,
                    EGL_ALPHA_SIZE, 8,
                    EGL_DEPTH_SIZE, 24,
                    EGL_NONE,
                ],
                [
                    EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
                    EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                    EGL_RED_SIZE, 8,
                    EGL_GREEN_SIZE, 8,
                    EGL_BLUE_SIZE, 8,
                    EGL_ALPHA_SIZE, 0,
                    EGL_DEPTH_SIZE, 16,
                    EGL_NONE,
                ],
                [
                    EGL_RENDERABLE_TYPE, EGL_OPENGL_ES2_BIT,
                    EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                    EGL_RED_SIZE, 8,
                    EGL_GREEN_SIZE, 8,
                    EGL_BLUE_SIZE, 8,
                    EGL_ALPHA_SIZE, 0,
                    EGL_DEPTH_SIZE, 16,
                    EGL_NONE,
                ],
            ];

            let mut config: EGLConfig = ptr::null_mut();
            let mut num_configs = 0;
            for attribs in candidates {
                if eglChooseConfig(display, attribs.as_ptr(), &mut config, 1, &mut num_configs)
                    != EGL_FALSE
                    && num_configs > 0
                {
                    break;
                }
            }
            if config.is_null() {
                eglTerminate(display);
                return Err("eglChooseConfig found no compatible GLES 3.0 config".into());
            }

            let ctx_attribs = [EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE];
            let context = eglCreateContext(display, config, EGL_NO_CONTEXT, ctx_attribs.as_ptr());
            if context == EGL_NO_CONTEXT {
                eglTerminate(display);
                return Err("eglCreateContext(GLES 3.0) failed".into());
            }

            let surface = eglCreateWindowSurface(display, config, native_window, ptr::null());
            if surface == EGL_NO_SURFACE {
                eglDestroyContext(display, context);
                eglTerminate(display);
                return Err("eglCreateWindowSurface failed".into());
            }
            if eglMakeCurrent(display, surface, surface, context) == EGL_FALSE {
                eglDestroySurface(display, surface);
                eglDestroyContext(display, context);
                eglTerminate(display);
                return Err("eglMakeCurrent failed".into());
            }
            eglSwapInterval(display, 1);

            let mut w = 1280;
            let mut h = 720;
            eglQuerySurface(display, surface, EGL_WIDTH, &mut w);
            eglQuerySurface(display, surface, EGL_HEIGHT, &mut h);

            Ok(Self {
                display,
                config,
                context,
                surface,
                width: w.max(1),
                height: h.max(1),
            })
        }
    }

    pub fn get_proc_address(name: &str) -> *const c_void {
        let Ok(cstr) = CString::new(name) else {
            return ptr::null();
        };
        unsafe { eglGetProcAddress(cstr.as_ptr()) }
    }

    pub fn swap_buffers(&self) -> bool {
        unsafe { eglSwapBuffers(self.display, self.surface) != EGL_FALSE }
    }

    pub fn update_size(&mut self, w: i32, h: i32) {
        self.width = w.max(1);
        self.height = h.max(1);
    }

    pub fn rebind_surface(&mut self, native_window: EGLNativeWindowType) -> Result<(), String> {
        unsafe {
            if self.surface != EGL_NO_SURFACE {
                eglMakeCurrent(self.display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
                eglDestroySurface(self.display, self.surface);
                self.surface = EGL_NO_SURFACE;
            }
            let surface = eglCreateWindowSurface(self.display, self.config, native_window, ptr::null());
            if surface == EGL_NO_SURFACE {
                return Err("rebind eglCreateWindowSurface failed".into());
            }
            if eglMakeCurrent(self.display, surface, surface, self.context) == EGL_FALSE {
                eglDestroySurface(self.display, surface);
                return Err("rebind eglMakeCurrent failed".into());
            }
            self.surface = surface;
            let mut w = self.width;
            let mut h = self.height;
            eglQuerySurface(self.display, surface, EGL_WIDTH, &mut w);
            eglQuerySurface(self.display, surface, EGL_HEIGHT, &mut h);
            self.width = w.max(1);
            self.height = h.max(1);
            Ok(())
        }
    }
}

impl Drop for EglState {
    fn drop(&mut self) {
        unsafe {
            if self.display != EGL_NO_DISPLAY {
                eglMakeCurrent(self.display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
                if self.surface != EGL_NO_SURFACE {
                    eglDestroySurface(self.display, self.surface);
                }
                if self.context != EGL_NO_CONTEXT {
                    eglDestroyContext(self.display, self.context);
                }
                eglTerminate(self.display);
                self.display = EGL_NO_DISPLAY;
            }
        }
    }
}
