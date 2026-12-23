//! Direct Android AAudio FFI binding for ultra-low-latency 48 kHz stereo procedural audio.
//! Supported natively on Android 8.1+ (API 27+) -> guaranteed on Android 11–17 (API 30–37).

#![cfg(target_os = "android")]

use std::ffi::c_void;
use std::ptr;
use std::sync::{Arc, Mutex};

use backrooms_audio::AudioEngine;

type AAudioStreamBuilder = c_void;
type AAudioStream = c_void;
type AAudioResult = i32;
type AAudioDataCallback = Option<
    unsafe extern "C" fn(
        stream: *mut AAudioStream,
        user_data: *mut c_void,
        audio_data: *mut c_void,
        num_frames: i32,
    ) -> i32,
>;
type AAudioErrorCallback = Option<
    unsafe extern "C" fn(stream: *mut AAudioStream, user_data: *mut c_void, error: AAudioResult),
>;

const AAUDIO_OK: i32 = 0;
const AAUDIO_DIRECTION_OUTPUT: i32 = 0;
const AAUDIO_FORMAT_PCM_FLOAT: i32 = 2;
const AAUDIO_PERFORMANCE_MODE_LOW_LATENCY: i32 = 12;
const AAUDIO_CALLBACK_RESULT_CONTINUE: i32 = 0;

#[link(name = "aaudio")]
unsafe extern "C" {
    fn AAudio_createStreamBuilder(builder: *mut *mut AAudioStreamBuilder) -> AAudioResult;
    fn AAudioStreamBuilder_setDirection(builder: *mut AAudioStreamBuilder, direction: i32);
    fn AAudioStreamBuilder_setSampleRate(builder: *mut AAudioStreamBuilder, sample_rate: i32);
    fn AAudioStreamBuilder_setChannelCount(builder: *mut AAudioStreamBuilder, channel_count: i32);
    fn AAudioStreamBuilder_setFormat(builder: *mut AAudioStreamBuilder, format: i32);
    fn AAudioStreamBuilder_setPerformanceMode(builder: *mut AAudioStreamBuilder, mode: i32);
    fn AAudioStreamBuilder_setDataCallback(
        builder: *mut AAudioStreamBuilder,
        callback: AAudioDataCallback,
        user_data: *mut c_void,
    );
    fn AAudioStreamBuilder_setErrorCallback(
        builder: *mut AAudioStreamBuilder,
        callback: AAudioErrorCallback,
        user_data: *mut c_void,
    );
    fn AAudioStreamBuilder_openStream(
        builder: *mut AAudioStreamBuilder,
        stream: *mut *mut AAudioStream,
    ) -> AAudioResult;
    fn AAudioStreamBuilder_delete(builder: *mut AAudioStreamBuilder) -> AAudioResult;
    fn AAudioStream_requestStart(stream: *mut AAudioStream) -> AAudioResult;
    fn AAudioStream_requestPause(stream: *mut AAudioStream) -> AAudioResult;
    fn AAudioStream_close(stream: *mut AAudioStream) -> AAudioResult;
    fn AAudioStream_getSampleRate(stream: *mut AAudioStream) -> i32;
}

struct CallbackCtx {
    engine: Arc<Mutex<AudioEngine>>,
}

unsafe extern "C" fn data_cb(
    _stream: *mut AAudioStream,
    user_data: *mut c_void,
    audio_data: *mut c_void,
    num_frames: i32,
) -> i32 {
    if user_data.is_null() || audio_data.is_null() || num_frames <= 0 {
        return AAUDIO_CALLBACK_RESULT_CONTINUE;
    }
    let ctx = unsafe { &*(user_data as *const CallbackCtx) };
    let total = (num_frames as usize).saturating_mul(2);
    let out = unsafe { std::slice::from_raw_parts_mut(audio_data as *mut f32, total) };
    // Never block the real-time AAudio thread.
    if let Ok(mut eng) = ctx.engine.try_lock() {
        eng.render_interleaved_f32(out);
    } else {
        out.fill(0.0);
    }
    AAUDIO_CALLBACK_RESULT_CONTINUE
}

unsafe extern "C" fn error_cb(
    _stream: *mut AAudioStream,
    _user_data: *mut c_void,
    _error: AAudioResult,
) {
    // Disconnected or rerouted audio device — safe no-op; caller handles resume/restart.
}

pub struct AAudioOutput {
    stream: *mut AAudioStream,
    ctx: *mut CallbackCtx,
    pub _sample_rate: u32,
}

unsafe impl Send for AAudioOutput {}

impl AAudioOutput {
    pub fn start(engine: Arc<Mutex<AudioEngine>>) -> Option<Self> {
        unsafe {
            let mut builder: *mut AAudioStreamBuilder = ptr::null_mut();
            if AAudio_createStreamBuilder(&mut builder) != AAUDIO_OK || builder.is_null() {
                return None;
            }
            let ctx = Box::into_raw(Box::new(CallbackCtx { engine }));
            AAudioStreamBuilder_setDirection(builder, AAUDIO_DIRECTION_OUTPUT);
            AAudioStreamBuilder_setSampleRate(builder, 48_000);
            AAudioStreamBuilder_setChannelCount(builder, 2);
            AAudioStreamBuilder_setFormat(builder, AAUDIO_FORMAT_PCM_FLOAT);
            AAudioStreamBuilder_setPerformanceMode(builder, AAUDIO_PERFORMANCE_MODE_LOW_LATENCY);
            AAudioStreamBuilder_setDataCallback(builder, Some(data_cb), ctx as *mut c_void);
            AAudioStreamBuilder_setErrorCallback(builder, Some(error_cb), ctx as *mut c_void);

            let mut stream: *mut AAudioStream = ptr::null_mut();
            let res = AAudioStreamBuilder_openStream(builder, &mut stream);
            AAudioStreamBuilder_delete(builder);
            if res != AAUDIO_OK || stream.is_null() {
                drop(Box::from_raw(ctx));
                return None;
            }
            let sr = AAudioStream_getSampleRate(stream).max(16_000) as u32;
            if AAudioStream_requestStart(stream) != AAUDIO_OK {
                AAudioStream_close(stream);
                drop(Box::from_raw(ctx));
                return None;
            }
            Some(Self { stream, ctx, _sample_rate: sr })
        }
    }

    pub fn pause(&self) {
        unsafe {
            if !self.stream.is_null() {
                AAudioStream_requestPause(self.stream);
            }
        }
    }

    pub fn resume(&self) {
        unsafe {
            if !self.stream.is_null() {
                AAudioStream_requestStart(self.stream);
            }
        }
    }
}

impl Drop for AAudioOutput {
    fn drop(&mut self) {
        unsafe {
            if !self.stream.is_null() {
                AAudioStream_requestPause(self.stream);
                AAudioStream_close(self.stream);
                self.stream = ptr::null_mut();
            }
            if !self.ctx.is_null() {
                drop(Box::from_raw(self.ctx));
                self.ctx = ptr::null_mut();
            }
        }
    }
}
