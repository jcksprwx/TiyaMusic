//! TiyaMusic Android Native DSP Engine (ported from TiyaMusic Desktop `src/audio/eq.rs`).
//! Implements 10-band peaking biquad EQ (31.25 Hz – 16 kHz, Q = 1.0), preamp gain,
//! stereo balance, and soft-knee limiter with JNI bindings for Android.

use jni::objects::{JClass, JFloatArray};
use jni::sys::jlong;
use jni::JNIEnv;
use std::f64::consts::PI;

pub const BANDS: [f32; 10] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
pub const MAX_DB: f32 = 12.0;
const Q: f64 = 1.0;

#[derive(Clone, Copy, Debug)]
struct Coefs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Default for Coefs {
    fn default() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 }
    }
}

#[derive(Clone, Copy, Default)]
struct BiquadState {
    z1: f64,
    z2: f64,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, x: f64, c: &Coefs) -> f64 {
        let y = c.b0 * x + self.z1;
        self.z1 = c.b1 * x - c.a1 * y + self.z2;
        self.z2 = c.b2 * x - c.a2 * y;
        y
    }
}

fn peaking_eq(freq: f64, sample_rate: f64, db_gain: f64) -> Coefs {
    if db_gain.abs() < 1e-4 || freq >= sample_rate * 0.49 {
        return Coefs::default();
    }
    let a = 10.0_f64.powf(db_gain / 40.0);
    let w0 = 2.0 * PI * freq / sample_rate;
    let alpha = w0.sin() / (2.0 * Q);
    let cos_w0 = w0.cos();

    let b0 = 1.0 + alpha * a;
    let b1 = -2.0 * cos_w0;
    let b2 = 1.0 - alpha * a;
    let a0 = 1.0 + alpha / a;
    let a1 = -2.0 * cos_w0;
    let a2 = 1.0 - alpha / a;

    Coefs {
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        a1: a1 / a0,
        a2: a2 / a0,
    }
}

pub struct DspProcessor {
    sample_rate: f64,
    enabled: bool,
    preamp_linear: f32,
    balance: f32,
    limiter: bool,
    gains: [f32; 10],
    coefs: [Coefs; 10],
    states: [[BiquadState; 2]; 10],
}

impl DspProcessor {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8000) as f64;
        Self {
            sample_rate: sr,
            enabled: false,
            preamp_linear: 1.0,
            balance: 0.0,
            limiter: true,
            gains: [0.0; 10],
            coefs: [Coefs::default(); 10],
            states: [[BiquadState::default(); 2]; 10],
        }
    }

    pub fn update(&mut self, enabled: bool, preamp_db: f32, balance: f32, limiter: bool, gains: &[f32]) {
        self.enabled = enabled;
        self.preamp_linear = 10.0_f32.powf(preamp_db.clamp(-12.0, 12.0) / 20.0);
        self.balance = balance.clamp(-1.0, 1.0);
        self.limiter = limiter;
        for (i, &g) in gains.iter().take(10).enumerate() {
            let clamped = g.clamp(-MAX_DB, MAX_DB);
            if (self.gains[i] - clamped).abs() > 1e-4 {
                self.gains[i] = clamped;
                self.coefs[i] = peaking_eq(BANDS[i] as f64, self.sample_rate, clamped as f64);
            }
        }
    }

    pub fn process_interleaved_stereo(&mut self, samples: &mut [f32]) {
        if !self.enabled && self.balance.abs() < 1e-4 {
            return;
        }
        let left_gain = if self.balance > 0.0 { 1.0 - self.balance } else { 1.0 };
        let right_gain = if self.balance < 0.0 { 1.0 + self.balance } else { 1.0 };

        for frame in samples.chunks_exact_mut(2) {
            let mut l = frame[0] as f64;
            let mut r = frame[1] as f64;
            if self.enabled {
                l *= self.preamp_linear as f64;
                r *= self.preamp_linear as f64;
                for band in 0..10 {
                    l = self.states[band][0].process(l, &self.coefs[band]);
                    r = self.states[band][1].process(r, &self.coefs[band]);
                }
            }
            let mut out_l = (l as f32) * left_gain;
            let mut out_r = (r as f32) * right_gain;
            if self.limiter {
                out_l = soft_limit(out_l);
                out_r = soft_limit(out_r);
            }
            frame[0] = out_l;
            frame[1] = out_r;
        }
    }
}

#[inline]
fn soft_limit(x: f32) -> f32 {
    let abs = x.abs();
    if abs <= 0.95 {
        x
    } else {
        let excess = abs - 0.95;
        let compressed = 0.95 + excess / (1.0 + excess * 20.0);
        compressed.min(0.999) * x.signum()
    }
}

#[no_mangle]
pub extern "system" fn Java_com_tiya_music_audio_NativeDspBridge_nativeCreate(
    _env: JNIEnv,
    _class: JClass,
    sample_rate: jni::sys::jint,
) -> jlong {
    let boxed = Box::new(DspProcessor::new(sample_rate.max(8000) as u32));
    Box::into_raw(boxed) as jlong
}

#[no_mangle]
pub extern "system" fn Java_com_tiya_music_audio_NativeDspBridge_nativeUpdate(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    enabled: jni::sys::jboolean,
    preamp_db: jni::sys::jfloat,
    balance: jni::sys::jfloat,
    limiter: jni::sys::jboolean,
    gains_arr: JFloatArray,
) {
    if ptr == 0 {
        return;
    }
    let dsp = unsafe { &mut *(ptr as *mut DspProcessor) };
    let mut gains = [0.0_f32; 10];
    let _ = env.get_float_array_region(gains_arr, 0, &mut gains);
    dsp.update(enabled != 0, preamp_db, balance, limiter != 0, &gains);
}

#[no_mangle]
pub extern "system" fn Java_com_tiya_music_audio_NativeDspBridge_nativeProcessStereo(
    env: JNIEnv,
    _class: JClass,
    ptr: jlong,
    pcm: JFloatArray,
) {
    if ptr == 0 {
        return;
    }
    let dsp = unsafe { &mut *(ptr as *mut DspProcessor) };
    if let Ok(len) = env.get_array_length(&pcm) {
        let mut buf = vec![0.0_f32; len as usize];
        if env.get_float_array_region(&pcm, 0, &mut buf).is_ok() {
            dsp.process_interleaved_stereo(&mut buf);
            let _ = env.set_float_array_region(&pcm, 0, &buf);
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_tiya_music_audio_NativeDspBridge_nativeDestroy(
    _env: JNIEnv,
    _class: JClass,
    ptr: jlong,
) {
    if ptr != 0 {
        unsafe { drop(Box::from_raw(ptr as *mut DspProcessor)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_eq_passes_signal_cleanly() {
        let mut dsp = DspProcessor::new(48000);
        dsp.update(true, 0.0, 0.0, true, &[0.0; 10]);
        let mut buf = [0.25_f32, -0.25, 0.5, -0.5];
        dsp.process_interleaved_stereo(&mut buf);
        assert!((buf[0] - 0.25).abs() < 1e-5);
        assert!((buf[1] + 0.25).abs() < 1e-5);
    }

    #[test]
    fn limiter_prevents_hard_clipping() {
        let mut dsp = DspProcessor::new(48000);
        dsp.update(true, 12.0, 0.0, true, &[12.0; 10]);
        let mut buf = [0.9_f32, -0.9, 0.9, -0.9, 0.9, -0.9, 0.9, -0.9];
        dsp.process_interleaved_stereo(&mut buf);
        assert!(buf.iter().all(|&s| s.abs() < 1.0));
    }
}
