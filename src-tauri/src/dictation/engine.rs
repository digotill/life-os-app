//! sherpa-onnx through its C API, loaded at run time from `sherpa-onnx-c-api.dll`.
//! Loading at run time keeps the build free of import libraries, and the app still starts when the DLL is missing.
//! The structs follow `c-api.h` of sherpa-onnx 2.0.4; sizes were checked with MSVC (see the asserts below).
//! Only the fields this app sets are named, the rest is zero padding.

use std::ffi::{c_char, c_void, CStr, CString};
use std::path::{Path, PathBuf};

use windows_sys::Win32::System::LibraryLoader::{LoadLibraryExW, LOAD_WITH_ALTERED_SEARCH_PATH};

pub const RATE: i32 = 16000;

#[repr(C)]
struct ModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
    joiner: *const c_char,
    _other_models: [usize; 9],
    tokens: *const c_char,
    num_threads: i32,
    debug: i32,
    provider: *const c_char,
    model_type: *const c_char,
    _rest: [usize; 49],
}

#[repr(C)]
struct RecognizerConfig {
    sample_rate: i32,
    feature_dim: i32,
    model: ModelConfig,
    lm_model: *const c_char,
    lm_scale: f32,
    decoding_method: *const c_char,
    max_active_paths: i32,
    hotwords_file: *const c_char,
    hotwords_score: f32,
    rule_fsts: *const c_char,
    rule_fars: *const c_char,
    blank_penalty: f32,
    _hr_and_ctc_fst: [usize; 5],
}

#[repr(C)]
struct VadConfig {
    model: *const c_char,
    threshold: f32,
    min_silence_duration: f32,
    min_speech_duration: f32,
    window_size: i32,
    max_speech_duration: f32,
    _silero_end: i32, // the nested silero struct ends on pointer alignment
    sample_rate: i32,
    num_threads: i32,
    provider: *const c_char,
    debug: i32,
    _ten_vad: [usize; 4],
}

#[repr(C)]
struct Segment {
    start: i64,
    samples: *const f32,
    n: i32,
}

/// The first fields of `SherpaOnnxOfflineRecognizerResult`; the rest is never read.
#[repr(C)]
struct DecodeResult {
    text: *const c_char,
    timestamps: *const f32,
    count: i32,
    _tokens: *const c_char,
    tokens_arr: *const *const c_char,
    _json_lang_emotion_event: [usize; 4],
    durations: *const f32,
}

#[repr(C)]
struct ResampleOut {
    samples: *const f32,
    n: i32,
}

const _: () = assert!(size_of::<ModelConfig>() == 520);
const _: () = assert!(size_of::<RecognizerConfig>() == 640);
const _: () = assert!(size_of::<VadConfig>() == 88);
const _: () = assert!(size_of::<Segment>() == 24);
const _: () = assert!(std::mem::offset_of!(DecodeResult, durations) == 72);
const _: () = assert!(std::mem::offset_of!(ModelConfig, tokens) == 96 && std::mem::offset_of!(ModelConfig, model_type) == 120);
const _: () = assert!(std::mem::offset_of!(RecognizerConfig, lm_model) == 528 && std::mem::offset_of!(RecognizerConfig, decoding_method) == 544);
const _: () = assert!(std::mem::offset_of!(VadConfig, sample_rate) == 32);

type P = *const c_void;

/// The C functions this app uses.
struct Api {
    create_recognizer: unsafe extern "C" fn(*const RecognizerConfig) -> P,
    create_stream: unsafe extern "C" fn(P) -> P,
    destroy_stream: unsafe extern "C" fn(P),
    accept: unsafe extern "C" fn(P, i32, *const f32, i32),
    decode: unsafe extern "C" fn(P, P),
    result: unsafe extern "C" fn(P) -> *const DecodeResult,
    destroy_result: unsafe extern "C" fn(*const DecodeResult),
    create_vad: unsafe extern "C" fn(*const VadConfig, f32) -> P,
    vad_accept: unsafe extern "C" fn(P, *const f32, i32),
    vad_empty: unsafe extern "C" fn(P) -> i32,
    vad_front: unsafe extern "C" fn(P) -> *const Segment,
    vad_pop: unsafe extern "C" fn(P),
    vad_destroy_segment: unsafe extern "C" fn(*const Segment),
    vad_reset: unsafe extern "C" fn(P),
    vad_flush: unsafe extern "C" fn(P),
    create_resampler: unsafe extern "C" fn(i32, i32, f32, i32) -> P,
    destroy_resampler: unsafe extern "C" fn(P),
    resample: unsafe extern "C" fn(P, *const f32, i32, i32) -> *const ResampleOut,
    resample_free: unsafe extern "C" fn(*const ResampleOut),
}

/// Where the DLL is looked for: beside the exe first, then LifeOSDesktop\speech. Hub's folder went to the trash 2026-12-18.
fn dll_path() -> Option<PathBuf> {
    let name = "sherpa-onnx-c-api.dll";
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let speech = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join(r"LifeOSDesktop\speech");
    [exe_dir, speech].into_iter().map(|d| d.join(name)).find(|p| p.exists())
}

/// Adds one C function of the library to what stands in a struct.
macro_rules! sherpa {
    ($lib:expr, $name:literal) => {{
        match unsafe { windows_sys::Win32::System::LibraryLoader::GetProcAddress($lib as _, concat!($name, "\0").as_ptr()) } {
            Some(p) => unsafe { std::mem::transmute(p) },
            None => return Err(format!("sherpa-onnx-c-api.dll has no {}", $name)),
        }
    }};
}
pub(crate) use sherpa;

/// The library itself, loaded once. The voice that speaks (`voice/own.rs`) takes its functions from it too.
pub(crate) fn library() -> Result<usize, String> {
    static LIB: std::sync::OnceLock<Result<usize, String>> = std::sync::OnceLock::new();
    LIB.get_or_init(|| {
        let path = dll_path().ok_or("sherpa-onnx-c-api.dll not found beside the exe or in %LOCALAPPDATA%\\LifeOSDesktop\\speech")?;
        let wide: Vec<u16> = path.as_os_str().to_string_lossy().encode_utf16().chain([0]).collect();
        // Altered search path: onnxruntime.dll is taken from the same folder, not the older copy in System32.
        let lib = unsafe { LoadLibraryExW(wide.as_ptr(), std::ptr::null_mut(), LOAD_WITH_ALTERED_SEARCH_PATH) };
        if lib.is_null() { Err(format!("could not load {}", path.display())) } else { Ok(lib as usize) }
    }).clone()
}

fn load_api() -> Result<&'static Api, String> {
    static API: std::sync::OnceLock<Result<Api, String>> = std::sync::OnceLock::new();
    API.get_or_init(|| {
        let lib = library()?;
        Ok(Api {
            create_recognizer: sherpa!(lib, "SherpaOnnxCreateOfflineRecognizer"),
            create_stream: sherpa!(lib, "SherpaOnnxCreateOfflineStream"),
            destroy_stream: sherpa!(lib, "SherpaOnnxDestroyOfflineStream"),
            accept: sherpa!(lib, "SherpaOnnxAcceptWaveformOffline"),
            decode: sherpa!(lib, "SherpaOnnxDecodeOfflineStream"),
            result: sherpa!(lib, "SherpaOnnxGetOfflineStreamResult"),
            destroy_result: sherpa!(lib, "SherpaOnnxDestroyOfflineRecognizerResult"),
            create_vad: sherpa!(lib, "SherpaOnnxCreateVoiceActivityDetector"),
            vad_accept: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorAcceptWaveform"),
            vad_empty: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorEmpty"),
            vad_front: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorFront"),
            vad_pop: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorPop"),
            vad_destroy_segment: sherpa!(lib, "SherpaOnnxDestroySpeechSegment"),
            vad_reset: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorReset"),
            vad_flush: sherpa!(lib, "SherpaOnnxVoiceActivityDetectorFlush"),
            create_resampler: sherpa!(lib, "SherpaOnnxCreateLinearResampler"),
            destroy_resampler: sherpa!(lib, "SherpaOnnxDestroyLinearResampler"),
            resample: sherpa!(lib, "SherpaOnnxLinearResamplerResample"),
            resample_free: sherpa!(lib, "SherpaOnnxLinearResamplerResampleFree"),
        })
    })
    .as_ref()
    .map_err(|e| e.clone())
}

fn cstr(p: &Path) -> CString {
    CString::new(p.to_string_lossy().as_bytes()).unwrap_or_default()
}

/// One decode: the text, and each token with its start and end in seconds from the start of the audio.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Decoded {
    pub text: String,
    pub tokens: Vec<(String, f32, f32)>,
}

/// The Parakeet recognizer, loaded once. Decode from one thread at a time.
pub struct Recognizer {
    api: &'static Api,
    ptr: P,
    one: std::sync::Mutex<()>,
}

// Alt+Space and the microphone of Jarvis share it (mod.rs, MODEL): `one` lets them in one after the other.
unsafe impl Send for Recognizer {}
unsafe impl Sync for Recognizer {}

/// Threads for the encoder, at most 8; `LIFEOS_DICT_THREADS` overrides it for timing runs. On the laptop
/// (8 cores) 8 kept up best: 0.43 s behind at most, against 0.99 s on 2 threads.
fn threads() -> i32 {
    let all = std::thread::available_parallelism().map_or(4, |n| n.get().min(8)) as i32;
    std::env::var("LIFEOS_DICT_THREADS").ok().and_then(|t| t.parse().ok()).unwrap_or(all)
}

impl Recognizer {
    pub fn load(model_dir: &Path) -> Result<Self, String> {
        let api = load_api()?;
        let f = |n: &str| cstr(&model_dir.join(n));
        let (enc, dec, join, tokens) = (f("encoder.int8.onnx"), f("decoder.int8.onnx"), f("joiner.int8.onnx"), f("tokens.txt"));
        if !model_dir.join("tokens.txt").exists() || !model_dir.join("encoder.int8.onnx").exists() {
            return Err(format!("no speech model in {}", model_dir.display()));
        }
        // Greedy: beam search with hotwords was tried (2026-12-19) and was slower with no better words.
        let (cpu, kind, greedy) = (c"cpu", c"nemo_transducer", c"greedy_search");
        // All zero is "not set" in the C API; the fields below are the ones that matter.
        let mut c: RecognizerConfig = unsafe { std::mem::zeroed() };
        c.sample_rate = RATE;
        c.feature_dim = 80;
        c.model.encoder = enc.as_ptr();
        c.model.decoder = dec.as_ptr();
        c.model.joiner = join.as_ptr();
        c.model.tokens = tokens.as_ptr();
        c.model.num_threads = threads();
        c.model.provider = cpu.as_ptr();
        c.model.model_type = kind.as_ptr();
        c.decoding_method = greedy.as_ptr();
        c.max_active_paths = 4;
        let ptr = unsafe { (api.create_recognizer)(&c) };
        if ptr.is_null() {
            return Err(format!("sherpa-onnx could not load the model in {}", model_dir.display()));
        }
        Ok(Self { api, ptr, one: std::sync::Mutex::new(()) })
    }

    pub fn transcribe(&self, samples: &[f32]) -> Decoded {
        let a = self.api;
        let _one = self.one.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        unsafe {
            let s = (a.create_stream)(self.ptr);
            (a.accept)(s, RATE, samples.as_ptr(), samples.len() as i32);
            (a.decode)(self.ptr, s);
            let r = (a.result)(s);
            let mut out = Decoded::default();
            if !r.is_null() {
                let r = &*r;
                if !r.text.is_null() {
                    out.text = CStr::from_ptr(r.text).to_string_lossy().trim().to_string();
                }
                if !r.timestamps.is_null() && !r.tokens_arr.is_null() {
                    for i in 0..r.count.max(0) as usize {
                        let t = *r.tokens_arr.add(i);
                        if !t.is_null() {
                            let at = *r.timestamps.add(i);
                            // TDT gives durations; without them a token is taken to last one 80 ms frame.
                            let len = if r.durations.is_null() { 0.08 } else { *r.durations.add(i) };
                            out.tokens.push((CStr::from_ptr(t).to_string_lossy().into_owned(), at, at + len));
                        }
                    }
                }
                (a.destroy_result)(r);
            }
            (a.destroy_stream)(s);
            out
        }
    }
}

/// Silero voice activity detection: cuts the stream into speech segments at pauses.
pub struct Vad {
    api: &'static Api,
    ptr: P,
}

unsafe impl Send for Vad {}

impl Vad {
    pub fn load(model: &Path) -> Result<Self, String> {
        let api = load_api()?;
        if !model.exists() {
            return Err(format!("no {}", model.display()));
        }
        let path = cstr(model);
        let mut c: VadConfig = unsafe { std::mem::zeroed() };
        c.model = path.as_ptr();
        c.threshold = 0.5;
        // A pause this long ends a segment, which is then decoded while the key is still held.
        c.min_silence_duration = 0.4;
        c.min_speech_duration = 0.1;
        c.window_size = 512;
        // Talk with no pause is cut here. 10 s cut a word in half in a real test; 20 s is at worst about 1.4 s to decode.
        c.max_speech_duration = 20.0;
        c.sample_rate = RATE;
        c.num_threads = 1;
        c.provider = c"cpu".as_ptr();
        let ptr = unsafe { (api.create_vad)(&c, 60.0) };
        if ptr.is_null() {
            return Err(format!("sherpa-onnx could not load {}", model.display()));
        }
        Ok(Self { api, ptr })
    }

    pub fn accept(&mut self, samples: &[f32]) {
        unsafe { (self.api.vad_accept)(self.ptr, samples.as_ptr(), samples.len() as i32) }
    }

    /// Ends the speech in progress, so `pop` returns it.
    pub fn flush(&mut self) {
        unsafe { (self.api.vad_flush)(self.ptr) }
    }

    pub fn reset(&mut self) {
        unsafe { (self.api.vad_reset)(self.ptr) }
    }

    /// The next finished speech segment, if any: its first sample's index since the last reset, and its samples.
    pub fn pop(&mut self) -> Option<(usize, Vec<f32>)> {
        let a = self.api;
        unsafe {
            if (a.vad_empty)(self.ptr) != 0 {
                return None;
            }
            let s = (a.vad_front)(self.ptr);
            let out = if s.is_null() || (*s).samples.is_null() {
                (0, Vec::new())
            } else {
                ((*s).start.max(0) as usize, std::slice::from_raw_parts((*s).samples, (*s).n as usize).to_vec())
            };
            if !s.is_null() {
                (a.vad_destroy_segment)(s);
            }
            (a.vad_pop)(self.ptr);
            Some(out)
        }
    }
}

/// Turns the mic's rate into 16 kHz.
pub struct Resampler {
    api: &'static Api,
    ptr: P,
}

unsafe impl Send for Resampler {}

impl Resampler {
    pub fn new(from: u32) -> Result<Self, String> {
        let api = load_api()?;
        let cutoff = 0.99 * 0.5 * from.min(RATE as u32) as f32;
        let ptr = unsafe { (api.create_resampler)(from as i32, RATE, cutoff, 6) };
        if ptr.is_null() {
            return Err(format!("no resampler from {from} Hz"));
        }
        Ok(Self { api, ptr })
    }

    pub fn run(&mut self, input: &[f32]) -> Vec<f32> {
        unsafe {
            let r = (self.api.resample)(self.ptr, input.as_ptr(), input.len() as i32, 0);
            if r.is_null() {
                return Vec::new();
            }
            let out = if (*r).samples.is_null() { Vec::new() } else { std::slice::from_raw_parts((*r).samples, (*r).n as usize).to_vec() };
            (self.api.resample_free)(r);
            out
        }
    }
}

impl Drop for Resampler {
    fn drop(&mut self) {
        unsafe { (self.api.destroy_resampler)(self.ptr) }
    }
}
