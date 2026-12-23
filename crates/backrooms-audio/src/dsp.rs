//! Core real-time DSP primitives, spatial panner, Schroeder corridor reverb, and soft limiter.
//!
//! All components are pure safe Rust, allocation-free after construction, denormal-safe,
//! and strictly bounded against NaN/Inf.

use backrooms_core::math::Rng64;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

pub const LIMITER_CEIL: f32 = 0.98;
const DENORMAL_FLOOR: f32 = 1e-20;

#[inline]
pub fn sanitize(x: f32) -> f32 {
    if x.is_finite() { x } else { 0.0 }
}

#[inline]
pub fn flush_denormal(x: f32) -> f32 {
    if !x.is_finite() || x.abs() < DENORMAL_FLOOR {
        0.0
    } else {
        x
    }
}

/// Fast smooth soft limiter guaranteeing strict output within `[-0.98, 0.98]`.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    if !x.is_finite() {
        return 0.0;
    }
    let y = (x / LIMITER_CEIL).tanh() * LIMITER_CEIL;
    if y.is_finite() {
        y.clamp(-LIMITER_CEIL, LIMITER_CEIL)
    } else {
        0.0
    }
}

/// Advance normalized phase `[0.0, 1.0)` without long-session precision drift.
#[inline]
pub fn advance_phase(phase: &mut f32, freq_hz: f32, inv_sr: f32) -> f32 {
    let cur = *phase;
    let mut next = cur + freq_hz.max(0.0) * inv_sr;
    if next >= 1.0 {
        next -= next.floor();
    } else if next < 0.0 || !next.is_finite() {
        next = 0.0;
    }
    *phase = next;
    cur
}

#[inline]
pub fn sine01(phase01: f32) -> f32 {
    (phase01 * TAU).sin()
}

#[inline]
pub fn tri01(phase01: f32) -> f32 {
    let p = phase01.fract();
    let p = if p < 0.0 { p + 1.0 } else { p };
    if p < 0.25 {
        p * 4.0
    } else if p < 0.75 {
        2.0 - p * 4.0
    } else {
        p * 4.0 - 4.0
    }
}

#[inline]
pub fn saw01(phase01: f32) -> f32 {
    let p = phase01.fract();
    let p = if p < 0.0 { p + 1.0 } else { p };
    p * 2.0 - 1.0
}

#[inline]
pub fn pulse01(phase01: f32, duty: f32) -> f32 {
    let p = phase01.fract();
    let p = if p < 0.0 { p + 1.0 } else { p };
    if p < duty.clamp(0.05, 0.95) { 1.0 } else { -1.0 }
}

#[inline]
pub fn smoothing_coeff(time_constant_sec: f32, sample_rate: f32) -> f32 {
    let tc = time_constant_sec.max(0.0001);
    (1.0 - (-1.0 / (tc * sample_rate.max(1.0))).exp()).clamp(1e-7, 1.0)
}

/// Deterministic zero-allocation noise generator (white, Paul Kellet pink, brown).
#[derive(Clone, Debug)]
pub struct NoiseGen {
    rng: Rng64,
    b0: f32,
    b1: f32,
    b2: f32,
    b3: f32,
    b4: f32,
    b5: f32,
    b6: f32,
    brown: f32,
}

impl NoiseGen {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: Rng64::new(seed),
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            b3: 0.0,
            b4: 0.0,
            b5: 0.0,
            b6: 0.0,
            brown: 0.0,
        }
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        self.rng.next_f32()
    }

    #[inline]
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        self.rng.range_f32(min, max)
    }

    #[inline]
    pub fn range_u32(&mut self, max: u32) -> u32 {
        self.rng.range_u32(max)
    }

    #[inline]
    pub fn white(&mut self) -> f32 {
        self.rng.next_f32() * 2.0 - 1.0
    }

    /// Paul Kellet refined pink noise approximation, normalized roughly into `[-1, 1]`.
    #[inline]
    pub fn pink(&mut self) -> f32 {
        let w = self.white();
        self.b0 = flush_denormal(0.99886 * self.b0 + w * 0.0555179);
        self.b1 = flush_denormal(0.99332 * self.b1 + w * 0.0750759);
        self.b2 = flush_denormal(0.96900 * self.b2 + w * 0.1538520);
        self.b3 = flush_denormal(0.86650 * self.b3 + w * 0.3104856);
        self.b4 = flush_denormal(0.55000 * self.b4 + w * 0.5329522);
        self.b5 = flush_denormal(-0.7616 * self.b5 - w * 0.0168980);
        let out = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + w * 0.5362;
        self.b6 = flush_denormal(w * 0.115926);
        (out * 0.11).clamp(-1.0, 1.0)
    }

    /// Leaky-integrator brownian noise for sub-bass rumble and air ducts.
    #[inline]
    pub fn brown(&mut self) -> f32 {
        let w = self.white();
        self.brown = flush_denormal((self.brown + 0.025 * w) * 0.992);
        (self.brown * 3.2).clamp(-1.0, 1.0)
    }
}

/// First-order lowpass filter with denormal protection.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePoleLp {
    alpha: f32,
    state: f32,
}

impl OnePoleLp {
    pub fn new(cutoff_hz: f32, sample_rate: f32) -> Self {
        let mut f = Self {
            alpha: 1.0,
            state: 0.0,
        };
        f.set_cutoff(cutoff_hz, sample_rate);
        f
    }

    #[inline]
    pub fn set_cutoff(&mut self, cutoff_hz: f32, sample_rate: f32) {
        let fc = sanitize(cutoff_hz).clamp(5.0, sample_rate * 0.45);
        self.alpha = (1.0 - (-TAU * fc / sample_rate.max(1.0)).exp()).clamp(0.0001, 0.9999);
    }

    #[inline]
    pub fn reset(&mut self) {
        self.state = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let x = sanitize(input);
        self.state = flush_denormal(self.state + self.alpha * (x - self.state));
        self.state
    }
}

/// First-order highpass filter derived from a one-pole lowpass.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePoleHp {
    lp: OnePoleLp,
}

impl OnePoleHp {
    pub fn new(cutoff_hz: f32, sample_rate: f32) -> Self {
        Self {
            lp: OnePoleLp::new(cutoff_hz, sample_rate),
        }
    }

    #[inline]
    pub fn set_cutoff(&mut self, cutoff_hz: f32, sample_rate: f32) {
        self.lp.set_cutoff(cutoff_hz, sample_rate);
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let x = sanitize(input);
        x - self.lp.process(x)
    }
}

/// Zero-delay feedback (TPT) state-variable filter — unconditionally stable under modulation.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    g: f32,
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    ic1eq: f32,
    ic2eq: f32,
}

impl Svf {
    pub fn new(cutoff_hz: f32, q: f32, sample_rate: f32) -> Self {
        let mut s = Self::default();
        s.set_params(cutoff_hz, q, sample_rate);
        s
    }

    #[inline]
    pub fn reset(&mut self) {
        self.ic1eq = 0.0;
        self.ic2eq = 0.0;
    }

    #[inline]
    pub fn set_params(&mut self, cutoff_hz: f32, q: f32, sample_rate: f32) {
        let sr = sample_rate.max(8000.0);
        let fc = sanitize(cutoff_hz).clamp(15.0, sr * 0.42);
        let q_clamped = sanitize(q).clamp(0.5, 22.0);
        let g = (PI * fc / sr).tan();
        let k = 1.0 / q_clamped;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        self.g = g;
        self.k = k;
        self.a1 = a1;
        self.a2 = a2;
        self.a3 = a3;
    }

    /// Returns `(lowpass, bandpass, highpass)` simultaneously.
    #[inline]
    pub fn process(&mut self, input: f32) -> (f32, f32, f32) {
        let v0 = sanitize(input);
        let v3 = v0 - self.ic2eq;
        let v1 = self.a1 * self.ic1eq + self.a2 * v3;
        let v2 = self.ic2eq + self.a2 * self.ic1eq + self.a3 * v3;
        self.ic1eq = flush_denormal(2.0 * v1 - self.ic1eq);
        self.ic2eq = flush_denormal(2.0 * v2 - self.ic2eq);
        let lp = v2;
        let bp = v1;
        let hp = v0 - self.k * v1 - lp;
        (lp, bp, hp)
    }

    #[inline]
    pub fn process_bp(&mut self, input: f32) -> f32 {
        self.process(input).1
    }

    #[inline]
    pub fn process_lp(&mut self, input: f32) -> f32 {
        self.process(input).0
    }

    #[inline]
    pub fn process_hp(&mut self, input: f32) -> f32 {
        self.process(input).2
    }
}

/// DC offset blocker tuned around ~7.5 Hz so 60 Hz hum passes cleanly at full strength.
#[derive(Clone, Copy, Debug)]
pub struct DcBlocker {
    r: f32,
    x1: f32,
    y1: f32,
}

impl DcBlocker {
    pub fn new(sample_rate: f32) -> Self {
        let r = (1.0 - (TAU * 7.5 / sample_rate.max(8000.0))).clamp(0.95, 0.9995);
        Self { r, x1: 0.0, y1: 0.0 }
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        let x = sanitize(input);
        let y = flush_denormal(x - self.x1 + self.r * self.y1);
        self.x1 = x;
        self.y1 = y;
        y
    }
}

/// Computed 3D-to-stereo spatialization parameters for a single sound source.
#[derive(Clone, Copy, Debug)]
pub struct SpatialParams {
    pub gain_l: f32,
    pub gain_r: f32,
    pub attenuation: f32,
    pub lpf_cutoff: f32,
    pub reverb_send: f32,
    pub pan: f32,
}

impl SpatialParams {
    pub const CENTER: Self = Self {
        gain_l: 0.707_106_77,
        gain_r: 0.707_106_77,
        attenuation: 1.0,
        lpf_cutoff: 18000.0,
        reverb_send: 0.16,
        pan: 0.0,
    };
}

/// Compute equal-power stereo panning, inverse-distance attenuation, air absorption LPF,
/// and reverb send using the engine's right-handed camera convention:
/// `yaw = 0` faces `-Z`; positive `yaw` turns right (`+X`).
pub fn compute_spatial(
    lx: f32,
    lz: f32,
    yaw: f32,
    sx: f32,
    sz: f32,
    ref_dist: f32,
    max_dist: f32,
) -> SpatialParams {
    let dx = sanitize(sx) - sanitize(lx);
    let dz = sanitize(sz) - sanitize(lz);
    let dist = (dx * dx + dz * dz).sqrt();
    let ref_d = ref_dist.max(0.25);
    let max_d = max_dist.max(ref_d + 1.0);

    if dist < 1e-4 {
        return SpatialParams::CENTER;
    }

    let ux = dx / dist;
    let uz = dz / dist;

    // Matches backrooms_core::math::forward_from_yaw_pitch:
    // forward = (sin(yaw), 0, -cos(yaw)); right = forward x up = (cos(yaw), 0, sin(yaw)).
    let yaw_clean = sanitize(yaw);
    let sin_y = yaw_clean.sin();
    let cos_y = yaw_clean.cos();
    let fx = sin_y;
    let fz = -cos_y;
    let rx = cos_y;
    let rz = sin_y;

    let pan = (ux * rx + uz * rz).clamp(-1.0, 1.0);
    let front = (ux * fx + uz * fz).clamp(-1.0, 1.0);

    let angle = (pan + 1.0) * FRAC_PI_4;
    let pan_l = angle.cos();
    let pan_r = angle.sin();

    // Inverse distance rolloff smoothed to zero at max_dist.
    let dist_norm = (dist / max_d).clamp(0.0, 1.0);
    let inv = ref_d / (ref_d + (dist - ref_d).max(0.0) * 0.62);
    let taper = (1.0 - dist_norm * dist_norm).max(0.0).sqrt();
    let attenuation = (inv * taper).clamp(0.0, 1.0);

    // Air absorption muffling + gentle rear pinna shading.
    let mut lpf_cutoff = 18000.0 * 0.078_f32.powf(dist_norm);
    if front < 0.0 {
        lpf_cutoff *= 1.0 + 0.22 * front;
    }
    lpf_cutoff = lpf_cutoff.clamp(950.0, 18500.0);

    let reverb_send = (0.16 + 0.48 * dist_norm).clamp(0.16, 0.72);

    SpatialParams {
        gain_l: pan_l * attenuation,
        gain_r: pan_r * attenuation,
        attenuation,
        lpf_cutoff,
        reverb_send,
        pan,
    }
}

/// Lowpass-damped feedback comb filter with pre-allocated delay line.
struct CombFilter {
    buffer: Box<[f32]>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(len: usize) -> Self {
        Self {
            buffer: vec![0.0; len.max(8)].into_boxed_slice(),
            idx: 0,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        let out = self.buffer[self.idx];
        self.filter_store = flush_denormal(out * damp2 + self.filter_store * damp1);
        let next = flush_denormal(sanitize(input) + self.filter_store * feedback);
        self.buffer[self.idx] = next.clamp(-8.0, 8.0);
        self.idx += 1;
        if self.idx >= self.buffer.len() {
            self.idx = 0;
        }
        out
    }
}

/// Schroeder allpass diffuser with pre-allocated delay line.
struct AllpassFilter {
    buffer: Box<[f32]>,
    idx: usize,
}

impl AllpassFilter {
    fn new(len: usize) -> Self {
        Self {
            buffer: vec![0.0; len.max(8)].into_boxed_slice(),
            idx: 0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        const FEEDBACK: f32 = 0.5;
        let x = sanitize(input);
        let buf_out = self.buffer[self.idx];
        let out = flush_denormal(-x + buf_out);
        let next = flush_denormal(x + buf_out * FEEDBACK);
        self.buffer[self.idx] = next.clamp(-8.0, 8.0);
        self.idx += 1;
        if self.idx >= self.buffer.len() {
            self.idx = 0;
        }
        out
    }
}

/// Lightweight stereo Schroeder/comb corridor reverb with dynamic biome tail & damping.
/// Longer cavernous tails are driven by Poolrooms & Level 1 Habitable weights.
pub struct CorridorReverb {
    combs_l: [CombFilter; 4],
    combs_r: [CombFilter; 4],
    allpass_l: [AllpassFilter; 2],
    allpass_r: [AllpassFilter; 2],
    feedback: f32,
    damp1: f32,
    wet: f32,
}

impl CorridorReverb {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate.clamp(8000, 192000)) as f32;
        let scale = sr / 48000.0;
        let s = |n: usize| ((n as f32 * scale).round() as usize).max(16);
        // Staggered prime-like lengths give corridor flutter without metallic ring.
        const COMB_TUNINGS: [usize; 4] = [1307, 1619, 1933, 2267];
        const ALLPASS_TUNINGS: [usize; 2] = [241, 563];
        const STEREO_COMB_SPREAD: usize = 29;
        const STEREO_AP_SPREAD: usize = 23;

        Self {
            combs_l: [
                CombFilter::new(s(COMB_TUNINGS[0])),
                CombFilter::new(s(COMB_TUNINGS[1])),
                CombFilter::new(s(COMB_TUNINGS[2])),
                CombFilter::new(s(COMB_TUNINGS[3])),
            ],
            combs_r: [
                CombFilter::new(s(COMB_TUNINGS[0] + STEREO_COMB_SPREAD)),
                CombFilter::new(s(COMB_TUNINGS[1] + STEREO_COMB_SPREAD)),
                CombFilter::new(s(COMB_TUNINGS[2] + STEREO_COMB_SPREAD)),
                CombFilter::new(s(COMB_TUNINGS[3] + STEREO_COMB_SPREAD)),
            ],
            allpass_l: [
                AllpassFilter::new(s(ALLPASS_TUNINGS[0])),
                AllpassFilter::new(s(ALLPASS_TUNINGS[1])),
            ],
            allpass_r: [
                AllpassFilter::new(s(ALLPASS_TUNINGS[0] + STEREO_AP_SPREAD)),
                AllpassFilter::new(s(ALLPASS_TUNINGS[1] + STEREO_AP_SPREAD)),
            ],
            feedback: 0.74,
            damp1: 0.50,
            wet: 0.24,
        }
    }

    /// Blend reverb tail length, HF damping, and return level smoothly across all 25 canonical
    /// `audio_profile` weights (`0..=24`).
    #[inline]
    pub fn set_biome_weights(&mut self, w: &[f32; 25]) {
        // (feedback, damp1, wet) per canonical audio_profile index from backrooms-core::levels.
        const PROFILES: [(f32, f32, f32); 25] = [
            (0.72, 0.54, 0.24), // 0: L0 Lobby — tight damp carpet
            (0.85, 0.34, 0.36), // 1: L1 Habitable — echoing concrete warehouse
            (0.78, 0.28, 0.30), // 2: L2 Pipe Dreams — metallic pipe tunnel
            (0.92, 0.16, 0.54), // 3: L37 Poolrooms — cavernous ceramic echo
            (0.77, 0.36, 0.31), // 4: L3 Electrical — brick & steel substation
            (0.66, 0.56, 0.20), // 5: L4 Office — quiet cubicle acoustic tile
            (0.82, 0.42, 0.34), // 6: L5 Terror Hotel — warm ballroom corridor
            (0.46, 0.78, 0.12), // 7: L6 Lights Out — near-anechoic oppressive dark
            (0.90, 0.30, 0.48), // 8: L7 Thalassophobia — vast flooded interior
            (0.92, 0.24, 0.52), // 9: L8 Caves — long-tail stone cavern
            (0.62, 0.48, 0.18), // 10: L9 Suburbs — cold night street slapback
            (0.52, 0.62, 0.14), // 11: L10 Wheatfield — wide open farmland
            (0.76, 0.38, 0.28), // 12: L11 Endless City — urban canyon echo
            (0.88, 0.26, 0.44), // 13: L14 Paradise — shimmering crimson canopy
            (0.80, 0.40, 0.36), // 14: L18 Memories — warm nostalgic daycare air
            (0.83, 0.28, 0.35), // 15: L52 School Halls — resonant wax corridor
            (0.64, 0.50, 0.20), // 16: L69 Road Trip — foggy barrier highway
            (0.74, 0.38, 0.28), // 17: L94 Motion — surreal village dreamscape
            (0.72, 0.44, 0.26), // 18: L97 Lighthouse — misty coastal island
            (0.89, 0.22, 0.46), // 19: L188 Courtyard — stark towering tile atrium
            (0.84, 0.36, 0.38), // 20: L906 Cygnus Archive — grand wooden library
            (0.79, 0.32, 0.33), // 21: Level Fun =) — hollow tiled playrooms
            (0.76, 0.25, 0.32), // 22: Level ! Run — harsh emergency corridor
            (0.56, 0.66, 0.15), // 23: The End (601) — eerie deadened library
            (0.78, 0.30, 0.32), // 24: Level 3999 — bright retro arcade hall
        ];
        let mut fb = 0.0;
        let mut damp = 0.0;
        let mut wet = 0.0;
        let mut sum = 0.0;
        for i in 0..25 {
            let wi = w[i];
            if wi > 0.0002 {
                let (pfb, pd, pw) = PROFILES[i];
                fb += wi * pfb;
                damp += wi * pd;
                wet += wi * pw;
                sum += wi;
            }
        }
        if sum > 0.001 {
            let inv = 1.0 / sum;
            self.feedback = (fb * inv).clamp(0.42, 0.935);
            self.damp1 = (damp * inv).clamp(0.08, 0.80);
            self.wet = (wet * inv).clamp(0.08, 0.65);
        }
    }

    /// Process a stereo reverb send frame and return the stereo wet tail.
    #[inline]
    pub fn process(&mut self, send_l: f32, send_r: f32) -> (f32, f32) {
        let fb = self.feedback;
        let damp1 = self.damp1;
        let damp2 = 1.0 - damp1;

        // Slight stereo cross-feed simulates reflections off opposite corridor walls.
        let in_l = (send_l * 0.82 + send_r * 0.18) * 0.25;
        let in_r = (send_r * 0.82 + send_l * 0.18) * 0.25;

        let mut acc_l = 0.0;
        let mut acc_r = 0.0;
        for c in &mut self.combs_l {
            acc_l += c.process(in_l, fb, damp1, damp2);
        }
        for c in &mut self.combs_r {
            acc_r += c.process(in_r, fb, damp1, damp2);
        }

        let mut out_l = acc_l;
        let mut out_r = acc_r;
        for ap in &mut self.allpass_l {
            out_l = ap.process(out_l);
        }
        for ap in &mut self.allpass_r {
            out_r = ap.process(out_r);
        }

        (
            flush_denormal(out_l * self.wet),
            flush_denormal(out_r * self.wet),
        )
    }
}
