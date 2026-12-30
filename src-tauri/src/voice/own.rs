//! The voice of Jarvis: Supertonic 3 by Supertone, a small model that runs on the processor, through the same sherpa-onnx library that
//! hears (dictation/engine.rs). 145 MB, once, from Hugging Face. Its licence (OpenRAIL-M) allows free use; who hears it has to know that it is a machine.
//! The structs follow `c-api.h` of sherpa-onnx 2.0.4.

use crate::dictation::engine::{library, sherpa};
use crate::faces::models::{self, Model};
use std::ffi::{c_char, c_void, CString};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

macro_rules! file {
    ($name:literal, $size:expr, $sum:literal) => { Model { name: $name, from: concat!("csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11/resolve/cca5a0e6c96e1d2c720986bf7e75fcc81dee3ae4/", $name), size: $size, sum: $sum } };
}
pub const FILES: &[Model] = &[
    file!("duration_predictor.int8.onnx", 3_700_147, "c3eb91414d5ff8a7a239b7fe9e34e7e2bf8a8140d8375ffb14718b1c639325db"),
    file!("text_encoder.int8.onnx", 36_416_150, "c7befd5ea8c3119769e8a6c1486c4edc6a3bc8365c67621c881bbb774b9902ff"),
    file!("vector_estimator.int8.onnx", 78_400_833, "20cd86fa5c6effedfda0e7cffe5b0569ca401c440a0c3a1d72bf39286c0db3fd"),
    file!("vocoder.int8.onnx", 25_991_073, "e923d60f53f95eb1ce235f1dc33ec56d9c057823c96fa6f8acf98f32b0da6152"),
    file!("tts.json", 8_253, "42078d3aef1cd43ab43021f3c54f47d2d75ceb4e75f627f118890128b06a0d09"),
    file!("unicode_indexer.bin", 262_144, "8402ca48e5189a8950138580b0fff64db6f072f24ac07cd54ba8b2fbb9883b30"),
    file!("voice.bin", 517_168, "67d5209b0ee8ce6c74105ffbe12fe6a7628aea3b4ba2fcb308a4a67938a93ce8"),
];

pub fn dir() -> PathBuf { crate::foryou::local().join("voice") }
pub fn there() -> bool { models::there(&dir(), FILES) }

/// How often it goes over the sound. With 3 whole words were wrong now and then, 8 took twice as long as 5 for the same words.
const STEPS: i32 = 5;
const SPEED: f32 = 1.05;

#[repr(C)]
struct TtsConfig {
    _vits: [usize; 7],
    threads: i32,
    debug: i32,
    provider: *const c_char,
    _others: [usize; 37],
    /// duration, text, vector, vocoder, json, indexer, voices
    supertonic: [*const c_char; 7],
    _rule_fsts: usize,
    sentences: i32,
    _rule_fars: usize,
    silence: f32,
}

#[repr(C)]
struct How {
    silence: f32,
    speed: f32,
    voice: i32,
    _reference: [usize; 3],
    steps: i32,
    extra: *const c_char,
    _phonemes: [usize; 6],
}

#[repr(C)]
struct Sound { samples: *const f32, n: i32, rate: i32 }

type P = *const c_void;
struct Api {
    create: unsafe extern "C" fn(*const TtsConfig) -> P,
    destroy: unsafe extern "C" fn(P),
    say: unsafe extern "C" fn(P, *const c_char, *const How, *const c_void, *const c_void) -> *const Sound,
    free: unsafe extern "C" fn(*const Sound),
}
fn api() -> Result<&'static Api, String> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| {
        let lib = library()?;
        Ok(Api { create: sherpa!(lib, "SherpaOnnxCreateOfflineTts"), destroy: sherpa!(lib, "SherpaOnnxDestroyOfflineTts"), say: sherpa!(lib, "SherpaOnnxOfflineTtsGenerateWithConfig"), free: sherpa!(lib, "SherpaOnnxDestroyOfflineTtsGeneratedAudio") })
    }).as_ref().map_err(Clone::clone)
}

pub struct Own { api: &'static Api, ptr: P }
unsafe impl Send for Own {}

impl Own {
    /// About half a second.
    pub fn load(d: &Path) -> Result<Own, String> {
        let api = api()?;
        let at: Vec<CString> = FILES.iter().map(|f| CString::new(d.join(f.name).to_string_lossy().as_bytes()).unwrap_or_default()).collect();
        let mut c: TtsConfig = unsafe { std::mem::zeroed() };
        for (to, from) in c.supertonic.iter_mut().zip(&at) { *to = from.as_ptr(); }
        c.threads = 4;
        c.provider = c"cpu".as_ptr();
        c.sentences = 1;
        let ptr = unsafe { (api.create)(&c) };
        if ptr.is_null() { return Err("The voice of Jarvis could not be loaded.".into()); }
        Ok(Own { api, ptr })
    }
    /// The sound of a sentence and its rate.
    pub fn say(&self, text: &str, voice: i32, lang: &str) -> Option<(Vec<f32>, u32)> {
        let (text, extra) = (CString::new(text).ok()?, CString::new(format!("{{\"lang\":\"{lang}\"}}")).ok()?);
        let mut how: How = unsafe { std::mem::zeroed() };
        (how.silence, how.speed, how.voice, how.steps, how.extra) = (0.2, SPEED, voice, STEPS, extra.as_ptr());
        unsafe {
            let s = (self.api.say)(self.ptr, text.as_ptr(), &how, std::ptr::null(), std::ptr::null());
            let r = s.as_ref()?;
            let out = (!r.samples.is_null() && r.n > 0).then(|| (std::slice::from_raw_parts(r.samples, r.n as usize).to_vec(), r.rate as u32));
            (self.api.free)(s);
            out
        }
    }
}
impl Drop for Own { fn drop(&mut self) { unsafe { (self.api.destroy)(self.ptr) } } }

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    /// Measured with a C compiler on `c-api.h` 2.0.4. Another library needs them measured again.
    #[test]
    fn the_structs_are_those_of_the_library() {
        assert_eq!((size_of::<TtsConfig>(), size_of::<How>(), size_of::<Sound>()), (456, 104, 16));
        assert_eq!((offset_of!(TtsConfig, threads), offset_of!(TtsConfig, provider), offset_of!(TtsConfig, supertonic), offset_of!(TtsConfig, sentences), offset_of!(TtsConfig, silence)), (56, 64, 368, 432, 448));
        assert_eq!((offset_of!(How, voice), offset_of!(How, steps), offset_of!(How, extra)), (8, 40, 48));
    }
}
