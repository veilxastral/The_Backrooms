//! Fixed-pool 3D spatialized one-shot SFX and procedural horror event synthesizer.
//!
//! Zero heap allocations on trigger or render.

use crate::dsp::{
    advance_phase, compute_spatial, flush_denormal, sanitize, saw01, sine01, smoothing_coeff,
    tri01, NoiseGen, OnePoleLp, SpatialParams, Svf,
};
use crate::sample_bank::{SampleBank, SampleId, SAMPLE_RATE_HZ};

pub const MAX_VOICES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    FootstepCarpet,
    FootstepConcrete,
    FootstepGrate,
    FootstepWater,
    FootstepWood,
    FootstepCeramic,
    FootstepAsphalt,
    FootstepGrass,
    FootstepRedCarpet,
    FootstepLinoleum,
    FlashlightClick { on: bool },
    AlmondWater,
    Battery,
    Glowstick,
    LoreNote,
    FuseActivate,
    ExitOpened,
    SectorEscaped,
    BacteriaShriek,
    SmilerBuzz,
    HoundGrowl,
    PartygoerGiggle,
    SkinStealerMimic,
    PlushDinoChime,
    PlayerDamaged { downed: bool },
    PlayerRevived,
    UiClick,
    DistantMetalThud,
    DistantScrape,
    DistantBallastPop,
    JumpEffort,
    LandThud { surface: u8 },
    CrouchRustle { down: bool },
    LevelTransition,
}

#[derive(Clone, Copy, Debug)]
struct Voice {
    active: bool,
    kind: SfxKind,
    age: f32,
    duration: f32,
    gain: f32,
    pitch: f32,
    p1: f32,
    p2: f32,
    p3: f32,
    p4: f32,
    hold_val: f32,
    hold_timer: f32,
    sample_id: Option<SampleId>,
    sample_pos: f32,
    sample_step: f32,
    sample_mix: f32,
    is_spatial: bool,
    sx: f32,
    sz: f32,
    ref_dist: f32,
    max_dist: f32,
    curr_l: f32,
    curr_r: f32,
    target_l: f32,
    target_r: f32,
    reverb_send: f32,
    svf1: Svf,
    svf2: Svf,
    lp_air: OnePoleLp,
    /// Optional fixed boost for footsteps/remote actions.
    priority: u8,
}

impl Voice {
    fn inactive(sr: f32) -> Self {
        Self {
            active: false,
            kind: SfxKind::UiClick,
            age: 0.0,
            duration: 0.1,
            gain: 0.0,
            pitch: 1.0,
            p1: 0.0,
            p2: 0.0,
            p3: 0.0,
            p4: 0.0,
            hold_val: 0.0,
            hold_timer: 0.0,
            sample_id: None,
            sample_pos: 0.0,
            sample_step: 1.0,
            sample_mix: 0.0,
            is_spatial: false,
            sx: 0.0,
            sz: 0.0,
            ref_dist: 2.0,
            max_dist: 40.0,
            curr_l: 0.0,
            curr_r: 0.0,
            target_l: 0.0,
            target_r: 0.0,
            reverb_send: 0.2,
            svf1: Svf::new(1000.0, 1.5, sr),
            svf2: Svf::new(2000.0, 1.5, sr),
            lp_air: OnePoleLp::new(16000.0, sr),
            priority: 0,
        }
    }
}

pub struct SfxPool {
    sample_rate: f32,
    inv_sr: f32,
    pan_alpha: f32,
    noise: NoiseGen,
    voices: [Voice; MAX_VOICES],
    samples: SampleBank,
    variant_counter: usize,
    ctrl_counter: u32,
}

impl SfxPool {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate.clamp(8000, 192000)) as f32;
        Self {
            sample_rate: sr,
            inv_sr: 1.0 / sr,
            pan_alpha: smoothing_coeff(0.012, sr),
            noise: NoiseGen::new(0x5F10_C0DE_DEAD_BEEF),
            voices: std::array::from_fn(|_| Voice::inactive(sr)),
            samples: SampleBank::load_embedded(),
            variant_counter: 0,
            ctrl_counter: 0,
        }
    }

    pub fn active_count(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    fn alloc_slot(&mut self, incoming_priority: u8) -> usize {
        // 1. Prefer any inactive slot.
        if let Some((idx, _)) = self.voices.iter().enumerate().find(|(_, v)| !v.active) {
            return idx;
        }
        // 2. Otherwise steal lowest-priority oldest voice.
        let mut best_idx = 0usize;
        let mut best_score = f32::NEG_INFINITY;
        for (idx, v) in self.voices.iter().enumerate() {
            let prio_penalty = (v.priority as f32 - incoming_priority as f32) * 10.0;
            let progress = v.age / v.duration.max(0.01);
            let score = progress - prio_penalty;
            if score > best_score {
                best_score = score;
                best_idx = idx;
            }
        }
        best_idx
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn(
        &mut self,
        kind: SfxKind,
        gain: f32,
        spatial: Option<(f32, f32, f32, f32)>, // (sx, sz, ref_dist, max_dist)
        listener: (f32, f32, f32),             // (lx, lz, yaw)
    ) {
        let sr = self.sample_rate;
        let (duration, priority, default_rev) = match kind {
            SfxKind::FootstepCarpet => (0.20, 1, 0.24),
            SfxKind::FootstepConcrete => (0.18, 1, 0.42),
            SfxKind::FootstepGrate => (0.34, 1, 0.36),
            SfxKind::FootstepWater => (0.46, 1, 0.56),
            SfxKind::FootstepWood => (0.26, 1, 0.34),
            SfxKind::FootstepCeramic => (0.16, 1, 0.48),
            SfxKind::FootstepAsphalt => (0.24, 1, 0.22),
            SfxKind::FootstepGrass => (0.28, 1, 0.16),
            SfxKind::FootstepRedCarpet => (0.21, 1, 0.18),
            SfxKind::FootstepLinoleum => (0.24, 1, 0.38),
            SfxKind::FlashlightClick { .. } => (0.065, 3, 0.14),
            SfxKind::AlmondWater => (0.82, 3, 0.18),
            SfxKind::Battery => (0.42, 3, 0.18),
            SfxKind::Glowstick => (0.70, 3, 0.24),
            SfxKind::LoreNote => (0.95, 2, 0.30),
            SfxKind::FuseActivate => (1.15, 4, 0.48),
            SfxKind::ExitOpened => (2.40, 5, 0.58),
            SfxKind::SectorEscaped => (2.80, 5, 0.62),
            SfxKind::BacteriaShriek => (2.05, 5, 0.55),
            SfxKind::SmilerBuzz => (1.70, 4, 0.44),
            SfxKind::HoundGrowl => (1.55, 5, 0.42),
            SfxKind::PartygoerGiggle => (1.65, 5, 0.46),
            SfxKind::SkinStealerMimic => (1.85, 5, 0.52),
            SfxKind::PlushDinoChime => (1.80, 3, 0.58),
            SfxKind::PlayerDamaged { downed } => (if downed { 1.65 } else { 0.85 }, 5, 0.28),
            SfxKind::PlayerRevived => (2.30, 5, 0.52),
            SfxKind::UiClick => (0.038, 2, 0.0),
            SfxKind::DistantMetalThud => (1.60, 0, 0.78),
            SfxKind::DistantScrape => (2.10, 0, 0.80),
            SfxKind::DistantBallastPop => (0.55, 0, 0.62),
            SfxKind::JumpEffort => (0.24, 2, 0.18),
            SfxKind::LandThud { surface } => match surface {
                1 => (0.28, 3, 0.44),
                2 => (0.48, 3, 0.44),
                3 => (0.58, 3, 0.56),
                4 => (0.36, 3, 0.36),
                5 => (0.28, 3, 0.50),
                9 => (0.34, 3, 0.40),
                _ => (0.30, 3, 0.26),
            },
            SfxKind::CrouchRustle { down } => (if down { 0.26 } else { 0.28 }, 2, 0.14),
            SfxKind::LevelTransition => (2.45, 5, 0.68),
        };

        let slot = self.alloc_slot(priority);
        let pitch = match kind {
            SfxKind::FootstepCarpet
            | SfxKind::FootstepConcrete
            | SfxKind::FootstepGrate
            | SfxKind::FootstepWater
            | SfxKind::FootstepWood
            | SfxKind::FootstepCeramic
            | SfxKind::FootstepAsphalt
            | SfxKind::FootstepGrass
            | SfxKind::FootstepRedCarpet
            | SfxKind::FootstepLinoleum => self.noise.range_f32(0.89, 1.13),
            SfxKind::DistantMetalThud | SfxKind::DistantScrape => self.noise.range_f32(0.84, 1.18),
            SfxKind::JumpEffort => self.noise.range_f32(0.93, 1.09),
            SfxKind::LandThud { .. } => self.noise.range_f32(0.90, 1.12),
            SfxKind::CrouchRustle { .. } => self.noise.range_f32(0.92, 1.10),
            _ => 1.0,
        };

        let (is_spatial, sx, sz, ref_dist, max_dist, sp) = match spatial {
            Some((x, z, rd, md)) => {
                let s = compute_spatial(listener.0, listener.1, listener.2, x, z, rd, md);
                (true, sanitize(x), sanitize(z), rd, md, s)
            }
            None => (false, 0.0, 0.0, 1.0, 100.0, SpatialParams::CENTER),
        };

        let rev_send = if is_spatial {
            sp.reverb_send.max(default_rev)
        } else {
            default_rev
        };

        let mut v = Voice::inactive(sr);
        v.active = true;
        v.kind = kind;
        v.duration = duration;
        v.gain = sanitize(gain).clamp(0.0, 2.0);
        v.pitch = pitch;
        v.is_spatial = is_spatial;
        v.sx = sx;
        v.sz = sz;
        v.ref_dist = ref_dist;
        v.max_dist = max_dist;
        v.curr_l = sp.gain_l;
        v.curr_r = sp.gain_r;
        v.target_l = sp.gain_l;
        v.target_r = sp.gain_r;
        v.reverb_send = rev_send;
        v.lp_air.set_cutoff(sp.lpf_cutoff, sr);
        v.priority = priority;

        // Pre-tune voice filters cleanly for immediate zero-click onset.
        match kind {
            SfxKind::FootstepCarpet => {
                v.svf1.set_params(480.0 * pitch, 2.0, sr);
                v.svf2.set_params(3100.0 * pitch, 1.4, sr);
            }
            SfxKind::FootstepConcrete => {
                v.svf1.set_params(1180.0 * pitch, 4.2, sr);
                v.svf2.set_params(2500.0 * pitch, 1.8, sr);
            }
            SfxKind::FootstepGrate => {
                v.svf1.set_params(2450.0 * pitch, 3.0, sr);
                v.svf2.set_params(680.0 * pitch, 5.0, sr);
            }
            SfxKind::FootstepWater => {
                v.svf1.set_params(1250.0 * pitch, 1.8, sr);
                v.svf2.set_params(2600.0 * pitch, 1.4, sr);
            }
            SfxKind::FootstepWood => {
                v.svf1.set_params(520.0 * pitch, 4.5, sr);
                v.svf2.set_params(1480.0 * pitch, 2.8, sr);
            }
            SfxKind::FootstepCeramic => {
                v.svf1.set_params(3400.0 * pitch, 4.0, sr);
                v.svf2.set_params(1920.0 * pitch, 6.2, sr);
            }
            SfxKind::FootstepAsphalt => {
                v.svf1.set_params(1250.0 * pitch, 2.2, sr);
                v.svf2.set_params(3800.0 * pitch, 2.6, sr);
            }
            SfxKind::FootstepGrass => {
                v.svf1.set_params(1550.0 * pitch, 1.2, sr);
                v.svf2.set_params(4100.0 * pitch, 1.5, sr);
            }
            SfxKind::FootstepRedCarpet => {
                v.svf1.set_params(260.0 * pitch, 1.5, sr);
                v.svf2.set_params(780.0 * pitch, 1.2, sr);
            }
            SfxKind::FootstepLinoleum => {
                v.svf1.set_params(1820.0 * pitch, 3.8, sr);
                v.svf2.set_params(2900.0 * pitch, 4.5, sr);
            }
            SfxKind::FlashlightClick { on } => {
                v.svf1.set_params(if on { 3800.0 } else { 3100.0 }, 3.8, sr);
                v.svf2.set_params(if on { 4600.0 } else { 3400.0 }, 3.2, sr);
            }
            SfxKind::AlmondWater => {
                v.svf1.set_params(4800.0, 2.0, sr);
                v.svf2.set_params(320.0, 3.5, sr);
            }
            SfxKind::Battery => {
                v.svf1.set_params(3400.0, 4.0, sr);
            }
            SfxKind::Glowstick => {
                v.svf1.set_params(3200.0, 2.4, sr);
                v.svf2.set_params(4600.0, 1.6, sr);
            }
            SfxKind::LoreNote => {
                v.svf1.set_params(2400.0, 2.0, sr);
            }
            SfxKind::FuseActivate => {
                v.svf1.set_params(2100.0, 3.2, sr);
            }
            SfxKind::ExitOpened => {
                v.svf1.set_params(1500.0, 1.8, sr);
                v.svf2.set_params(190.0, 1.2, sr);
            }
            SfxKind::SectorEscaped => {}
            SfxKind::BacteriaShriek => {
                v.svf1.set_params(1550.0, 2.8, sr);
                v.svf2.set_params(780.0, 2.0, sr);
            }
            SfxKind::SmilerBuzz => {
                v.svf1.set_params(3200.0, 3.5, sr);
            }
            SfxKind::HoundGrowl => {
                v.svf1.set_params(320.0, 4.2, sr);
                v.svf2.set_params(760.0, 3.8, sr);
            }
            SfxKind::PartygoerGiggle => {
                v.svf1.set_params(1180.0, 3.6, sr);
                v.svf2.set_params(2420.0, 4.0, sr);
            }
            SfxKind::SkinStealerMimic => {
                v.svf1.set_params(820.0, 4.5, sr);
                v.svf2.set_params(1420.0, 3.5, sr);
            }
            SfxKind::PlushDinoChime => {
                v.svf1.set_params(1800.0, 1.2, sr);
            }
            SfxKind::PlayerDamaged { .. } => {
                v.svf1.set_params(1800.0, 2.2, sr);
            }
            SfxKind::PlayerRevived => {
                v.svf1.set_params(380.0, 1.2, sr);
            }
            SfxKind::UiClick => {
                v.svf1.set_params(3800.0, 2.8, sr);
            }
            SfxKind::DistantMetalThud => {
                v.svf1.set_params(420.0, 2.2, sr);
            }
            SfxKind::DistantScrape => {
                v.svf1.set_params(1100.0, 6.5, sr);
            }
            SfxKind::DistantBallastPop => {
                v.svf1.set_params(2800.0, 3.0, sr);
            }
            SfxKind::JumpEffort => {
                v.svf1.set_params(1350.0 * pitch, 2.2, sr);
                v.svf2.set_params(520.0 * pitch, 1.6, sr);
            }
            SfxKind::LandThud { surface } => match surface {
                1 => {
                    v.svf1.set_params(980.0 * pitch, 3.6, sr);
                    v.svf2.set_params(2800.0 * pitch, 1.8, sr);
                }
                2 => {
                    v.svf1.set_params(2100.0 * pitch, 2.8, sr);
                    v.svf2.set_params(540.0 * pitch, 4.4, sr);
                }
                3 => {
                    v.svf1.set_params(1850.0 * pitch, 1.6, sr);
                    v.svf2.set_params(2450.0 * pitch, 1.3, sr);
                }
                4 => {
                    v.svf1.set_params(420.0 * pitch, 4.2, sr);
                    v.svf2.set_params(1280.0 * pitch, 2.4, sr);
                }
                5 => {
                    v.svf1.set_params(2900.0 * pitch, 3.8, sr);
                    v.svf2.set_params(1680.0 * pitch, 5.0, sr);
                }
                6 => {
                    v.svf1.set_params(920.0 * pitch, 2.0, sr);
                    v.svf2.set_params(3400.0 * pitch, 2.2, sr);
                }
                7 => {
                    v.svf1.set_params(1220.0 * pitch, 1.2, sr);
                    v.svf2.set_params(3350.0 * pitch, 1.4, sr);
                }
                8 => {
                    v.svf1.set_params(230.0 * pitch, 1.3, sr);
                    v.svf2.set_params(640.0 * pitch, 1.2, sr);
                }
                9 => {
                    v.svf1.set_params(1600.0 * pitch, 3.4, sr);
                    v.svf2.set_params(2450.0 * pitch, 4.2, sr);
                }
                _ => {
                    v.svf1.set_params(420.0 * pitch, 1.9, sr);
                    v.svf2.set_params(2600.0 * pitch, 1.4, sr);
                }
            },
            SfxKind::CrouchRustle { down } => {
                v.svf1.set_params((if down { 980.0 } else { 520.0 }) * pitch, 1.8, sr);
                v.svf2.set_params((if down { 1650.0 } else { 2900.0 }) * pitch, 2.4, sr);
            }
            SfxKind::LevelTransition => {
                v.svf1.set_params(280.0, 4.2, sr);
                v.svf2.set_params(960.0, 5.2, sr);
            }
        }

        self.variant_counter = self.variant_counter.wrapping_add(1);
        let var = self.variant_counter;
        let (sample_id, sample_mix, sample_pitch_mul) = match kind {
            SfxKind::FootstepCarpet => (
                Some([
                    SampleId::FootstepCarpetOne,
                    SampleId::FootstepCarpetTwo,
                    SampleId::FootstepCarpetThree,
                ][var % 3]),
                0.82,
                1.0,
            ),
            SfxKind::FootstepRedCarpet => (
                Some([
                    SampleId::FootstepCarpetOne,
                    SampleId::FootstepCarpetTwo,
                    SampleId::FootstepCarpetThree,
                ][var % 3]),
                0.78,
                0.86,
            ),
            SfxKind::FootstepConcrete => (
                Some([
                    SampleId::FootstepConcreteOne,
                    SampleId::FootstepConcreteTwo,
                    SampleId::FootstepConcreteThree,
                ][var % 3]),
                0.86,
                1.0,
            ),
            SfxKind::FootstepAsphalt | SfxKind::FootstepLinoleum => (
                Some([
                    SampleId::FootstepConcreteOne,
                    SampleId::FootstepConcreteTwo,
                    SampleId::FootstepConcreteThree,
                ][var % 3]),
                0.76,
                if matches!(kind, SfxKind::FootstepLinoleum) { 1.16 } else { 0.92 },
            ),
            SfxKind::FootstepWood => (
                Some([
                    SampleId::FootstepWoodOne,
                    SampleId::FootstepWoodTwo,
                    SampleId::FootstepWoodThree,
                ][var % 3]),
                0.86,
                1.0,
            ),
            SfxKind::FootstepGrass => (
                Some([SampleId::FootstepGrassOne, SampleId::FootstepGrassTwo][var % 2]),
                0.88,
                1.0,
            ),
            SfxKind::FootstepGrate => (
                Some(if var % 2 == 0 {
                    SampleId::ImpactMetalLight
                } else {
                    SampleId::FootstepHardOne
                }),
                0.68,
                1.08,
            ),
            SfxKind::FootstepCeramic => (
                Some([SampleId::FootstepHardOne, SampleId::FootstepHardTwo][var % 2]),
                0.76,
                1.20,
            ),
            SfxKind::FootstepWater => (Some(SampleId::WaterDrop), 0.34, 1.15),
            SfxKind::FlashlightClick { on } => (
                Some(if on {
                    SampleId::FlashlightSwitchOn
                } else {
                    SampleId::FlashlightSwitchOff
                }),
                0.88,
                1.0,
            ),
            SfxKind::Battery => (Some(SampleId::MetalClick), 0.65, 1.05),
            SfxKind::Glowstick => (Some(SampleId::ImpactGlass), 0.48, 1.25),
            SfxKind::LoreNote => (
                Some(if var % 2 == 0 {
                    SampleId::PageFlip
                } else {
                    SampleId::CameraShutter
                }),
                0.78,
                1.0,
            ),
            SfxKind::FuseActivate => (Some(SampleId::FuseLatch), 0.72, 0.92),
            SfxKind::ExitOpened => (Some(SampleId::DoorOpen), 0.76, 0.85),
            SfxKind::SectorEscaped => (Some(SampleId::DoorClose), 0.55, 0.82),
            SfxKind::UiClick => (Some(SampleId::InterfaceClick), 0.82, 1.0),
            SfxKind::DistantMetalThud => (Some(SampleId::ImpactMetalHeavy), 0.78, 0.66),
            SfxKind::DistantScrape => (
                Some(if var % 2 == 0 {
                    SampleId::CorridorCreakOne
                } else {
                    SampleId::CorridorCreakTwo
                }),
                0.76,
                0.78,
            ),
            SfxKind::CrouchRustle { down } => (
                Some(if down {
                    SampleId::ClothRustleOne
                } else {
                    SampleId::ClothRustleTwo
                }),
                0.85,
                if down { 0.95 } else { 1.06 },
            ),
            SfxKind::LandThud { surface } => match surface {
                4 => (Some(SampleId::LandWood), 0.76, 0.95),
                2 => (Some(SampleId::ImpactMetalHeavy), 0.65, 0.92),
                3 => (Some(SampleId::WaterDrop), 0.45, 0.88),
                1 | 5 | 6 | 9 => (Some(SampleId::LandSoft), 0.68, 1.04),
                _ => (Some(SampleId::LandSoft), 0.74, 0.94),
            },
            SfxKind::JumpEffort => (Some(SampleId::ClothRustleOne), 0.46, 1.24),
            _ => (None, 0.0, 1.0),
        };
        v.sample_id = sample_id;
        v.sample_pos = 0.0;
        v.sample_step = (SAMPLE_RATE_HZ / sr) * pitch * sample_pitch_mul;
        v.sample_mix = sample_mix;
        if let Some(id) = sample_id {
            let sdur = self.samples.duration_sec(id) / (pitch * sample_pitch_mul).max(0.25);
            if sdur > v.duration {
                v.duration = sdur.min(2.6);
            }
        }

        self.voices[slot] = v;
    }

    /// Spawn a distant atmospheric cue around the listener at a random angle and distance.
    pub fn spawn_distant(&mut self, cue: crate::ambience::DistantCue, lx: f32, lz: f32, yaw: f32) {
        let angle = self.noise.range_f32(0.0, std::f32::consts::TAU);
        let dist = self.noise.range_f32(18.0, 42.0);
        let sx = lx + angle.cos() * dist;
        let sz = lz + angle.sin() * dist;
        let kind = match cue {
            crate::ambience::DistantCue::MetalThud => SfxKind::DistantMetalThud,
            crate::ambience::DistantCue::DistantScrape => SfxKind::DistantScrape,
            crate::ambience::DistantCue::BallastPop => SfxKind::DistantBallastPop,
        };
        self.spawn(kind, 0.72, Some((sx, sz, 4.0, 72.0)), (lx, lz, yaw));
    }

    /// Render one stereo frame summing all active voices into `(dry_l, dry_r, rev_l, rev_r)`.
    #[inline]
    pub fn next_frame(&mut self, lx: f32, lz: f32, yaw: f32) -> (f32, f32, f32, f32) {
        let update_spatial = (self.ctrl_counter & 31) == 0;
        self.ctrl_counter = self.ctrl_counter.wrapping_add(1);

        let sr = self.sample_rate;
        let inv_sr = self.inv_sr;
        let pan_a = self.pan_alpha;

        let mut dry_l = 0.0;
        let mut dry_r = 0.0;
        let mut rev_l = 0.0;
        let mut rev_r = 0.0;

        for i in 0..MAX_VOICES {
            if !self.voices[i].active {
                continue;
            }

            if update_spatial && self.voices[i].is_spatial {
                let s = compute_spatial(
                    lx,
                    lz,
                    yaw,
                    self.voices[i].sx,
                    self.voices[i].sz,
                    self.voices[i].ref_dist,
                    self.voices[i].max_dist,
                );
                self.voices[i].target_l = s.gain_l;
                self.voices[i].target_r = s.gain_r;
                self.voices[i].reverb_send = s.reverb_send;
                self.voices[i].lp_air.set_cutoff(s.lpf_cutoff, sr);
            }

            let white = self.noise.white();
            let pink = self.noise.pink();

            let v = &mut self.voices[i];
            let t = v.age;
            let dur = v.duration;
            let u = (t / dur).clamp(0.0, 1.0);
            let synth_mono = synth_voice_sample(v, t, u, sr, inv_sr, white, pink);
            let mono = if let Some(sid) = v.sample_id {
                let rec = self.samples.sample_linear(sid, v.sample_pos);
                v.sample_pos += v.sample_step;
                let mix = v.sample_mix;
                rec * mix + synth_mono * (1.0 - mix * 0.65)
            } else {
                synth_mono
            };

            let filtered = if v.is_spatial {
                v.lp_air.process(mono)
            } else {
                mono
            } * v.gain;

            v.curr_l += pan_a * (v.target_l - v.curr_l);
            v.curr_r += pan_a * (v.target_r - v.curr_r);

            let sl = filtered * v.curr_l;
            let sr_out = filtered * v.curr_r;

            dry_l += sl;
            dry_r += sr_out;
            rev_l += sl * v.reverb_send;
            rev_r += sr_out * v.reverb_send;

            v.age += inv_sr;
            if v.age >= dur {
                v.active = false;
            }
        }

        (
            flush_denormal(dry_l),
            flush_denormal(dry_r),
            flush_denormal(rev_l),
            flush_denormal(rev_r),
        )
    }
}

#[inline]
fn synth_voice_sample(
    v: &mut Voice,
    t: f32,
    u: f32,
    sr: f32,
    inv_sr: f32,
    white: f32,
    pink: f32,
) -> f32 {
    match v.kind {
        // Wet commercial carpet: soft muffled low-mid squelch + faint moisture fizz.
        SfxKind::FootstepCarpet => {
            let thud_env = (t * 240.0).min(1.0) * (-t * 32.0).exp();
            let f = (92.0 - 38.0 * u) * v.pitch;
            let thud = sine01(advance_phase(&mut v.p1, f, inv_sr)) * thud_env * 0.42;

            let sq_env = (t * 95.0).min(1.0) * (-t * 22.0).exp();
            let sq = v.svf1.process_bp(pink) * sq_env * 0.48;

            let fizz_env = (-t * 17.0).exp() * (t * 60.0).min(1.0);
            let fizz = v.svf2.process_hp(white) * fizz_env * 0.06;
            thud + sq + fizz
        }

        // Damp concrete: crisp short heel knock + subtle grit scrape.
        SfxKind::FootstepConcrete => {
            let knock_env = (t * 420.0).min(1.0) * (-t * 48.0).exp();
            let f = (195.0 - 105.0 * u) * v.pitch;
            let knock = sine01(advance_phase(&mut v.p1, f, inv_sr)) * knock_env * 0.34;
            let tap = v.svf1.process_bp(white) * knock_env * 0.56;
            let grit = v.svf2.process_hp(white) * (-t * 28.0).exp() * 0.14;
            knock + tap + grit
        }

        // Steel grate: hollow resonant metallic ring!
        SfxKind::FootstepGrate => {
            let hit_env = (t * 500.0).min(1.0) * (-t * 55.0).exp();
            let strike = v.svf1.process_bp(white) * hit_env * 0.44;
            let ring_env = (t * 260.0).min(1.0) * (-t * 10.5).exp();
            let p = v.pitch;
            let m1 = sine01(advance_phase(&mut v.p1, 294.0 * p, inv_sr)) * 0.24;
            let m2 = sine01(advance_phase(&mut v.p2, 548.0 * p, inv_sr)) * 0.18;
            let m3 = sine01(advance_phase(&mut v.p3, 892.0 * p, inv_sr)) * 0.12;
            let m4 = sine01(advance_phase(&mut v.p4, 1345.0 * p, inv_sr)) * 0.07;
            strike + (m1 + m2 + m3 + m4) * ring_env
        }

        // Poolrooms shallow water: filtered splash burst + bubbly droplet chirp.
        SfxKind::FootstepWater => {
            let splash_env = (t * 95.0).min(1.0) * (-t * 8.5).exp();
            let fc1 = (1800.0 - 1150.0 * u).max(380.0) * v.pitch;
            if ((t * sr) as u32 & 15) == 0 {
                v.svf1.set_params(fc1, 1.8, sr);
            }
            let splash1 = v.svf1.process_bp(white * 0.55 + pink * 0.45) * splash_env * 0.44;
            let splash2 = v.svf2.process_hp(pink) * (-t * 14.0).exp() * 0.16;

            // Subtle trailing droplet bubble.
            let drop_t = t - 0.065;
            let drop = if drop_t > 0.0 && drop_t < 0.07 {
                let du = drop_t / 0.07;
                let df = (610.0 + 620.0 * du * du) * v.pitch;
                let de = (du * 22.0).min(1.0) * (1.0 - du).powf(1.8);
                sine01(advance_phase(&mut v.p1, df, inv_sr)) * de * 0.18
            } else {
                0.0
            };
            splash1 + splash2 + drop
        }

        // Warm wooden plank: hollow board knock + subtle stick-slip creak.
        SfxKind::FootstepWood => {
            let knock_env = (t * 380.0).min(1.0) * (-t * 34.0).exp();
            let p = v.pitch;
            let body1 = sine01(advance_phase(&mut v.p1, (158.0 - 58.0 * u) * p, inv_sr)) * 0.42;
            let body2 = sine01(advance_phase(&mut v.p2, 318.0 * p, inv_sr)) * 0.22;
            let tap = v.svf2.process_bp(white) * (-t * 65.0).exp() * 0.34;
            let creak_t = t - 0.055;
            let creak = if creak_t > 0.0 && creak_t < 0.16 {
                let cu = creak_t / 0.16;
                let ce = (cu * std::f32::consts::PI).sin();
                let stick = 0.55 + 0.45 * sine01(advance_phase(&mut v.p4, 34.0, inv_sr));
                let cf = (440.0 + 195.0 * cu) * p;
                let gro = saw01(advance_phase(&mut v.p3, cf, inv_sr));
                v.svf1.process_bp(gro) * ce * stick * 0.22
            } else {
                0.0
            };
            (body1 + body2) * knock_env + tap + creak
        }

        // Hard glazed ceramic tile: crisp bright porcelain heel click.
        SfxKind::FootstepCeramic => {
            let crack_env = (t * 950.0).min(1.0) * (-t * 115.0).exp();
            let crack = v.svf1.process_bp(white) * crack_env * 0.65;
            let ping_env = (t * 650.0).min(1.0) * (-t * 38.0).exp();
            let p = v.pitch;
            let m1 = sine01(advance_phase(&mut v.p1, 1680.0 * p, inv_sr)) * 0.28;
            let m2 = sine01(advance_phase(&mut v.p2, 2940.0 * p, inv_sr)) * 0.18;
            let ring = v.svf2.process_bp(white) * (-t * 48.0).exp() * 0.25;
            crack + (m1 + m2) * ping_env + ring
        }

        // Coarse asphalt: dull heel thud + gritty sandy sole scrape.
        SfxKind::FootstepAsphalt => {
            let thud_env = (t * 320.0).min(1.0) * (-t * 40.0).exp();
            let p = v.pitch;
            let thud = sine01(advance_phase(&mut v.p1, (112.0 - 48.0 * u) * p, inv_sr)) * thud_env * 0.30;
            if ((t * sr) as u32 & 15) == 0 {
                v.svf1.set_params((960.0 + 1180.0 * u) * p, 2.2, sr);
            }
            let scrape_env = (t * 90.0).min(1.0) * (-t * 14.5).exp();
            let grit = v.svf1.process_bp(white * 0.65 + pink * 0.35) * scrape_env * 0.48;
            let pebbles = v.svf2.process_hp(white) * (-t * 24.0).exp() * (0.4 + 0.6 * sine01(advance_phase(&mut v.p2, 62.0, inv_sr)).abs()) * 0.18;
            thud + grit + pebbles
        }

        // Soft dry grass: earthy muffled step + airy leafy rustle.
        SfxKind::FootstepGrass => {
            let thud_env = (t * 140.0).min(1.0) * (-t * 26.0).exp();
            let p = v.pitch;
            let thud = sine01(advance_phase(&mut v.p1, (76.0 - 24.0 * u) * p, inv_sr)) * thud_env * 0.28;
            let rustle_env = (t * 38.0).min(1.0) * (-t * 9.8).exp();
            let r1 = v.svf1.process_bp(pink) * rustle_env * 0.42;
            let r2 = v.svf2.process_bp(white) * rustle_env * 0.20;
            thud + r1 + r2
        }

        // Plush hotel red carpet: deep heavy muffled velvet thump.
        SfxKind::FootstepRedCarpet => {
            let thud_env = (t * 190.0).min(1.0) * (-t * 24.0).exp();
            let p = v.pitch;
            let sub = sine01(advance_phase(&mut v.p1, (68.0 - 26.0 * u) * p, inv_sr)) * thud_env * 0.54;
            let pile = v.svf1.process_lp(pink) * (t * 100.0).min(1.0) * (-t * 20.0).exp() * 0.42;
            let brush = v.svf2.process_bp(pink) * (-t * 28.0).exp() * 0.10;
            sub + pile + brush
        }

        // Waxed linoleum hall: crisp tap + squeaky rubber-on-wax sneaker chirp.
        SfxKind::FootstepLinoleum => {
            let tap_env = (t * 480.0).min(1.0) * (-t * 58.0).exp();
            let p = v.pitch;
            let tap = v.svf1.process_bp(white) * tap_env * 0.44
                + sine01(advance_phase(&mut v.p1, (240.0 - 95.0 * u) * p, inv_sr)) * tap_env * 0.24;
            let sq_t = t - 0.032;
            let squeak = if sq_t > 0.0 && sq_t < 0.14 {
                let su = sq_t / 0.14;
                let se = (su * std::f32::consts::PI).sin().powf(1.2);
                let sf = (2250.0 + 1180.0 * (su * std::f32::consts::PI).sin() - 320.0 * su) * p;
                let friction = 0.72 + 0.28 * sine01(advance_phase(&mut v.p3, 52.0, inv_sr));
                let tone = sine01(advance_phase(&mut v.p2, sf, inv_sr)) * 0.17 * friction;
                (tone + v.svf2.process_bp(white) * 0.06) * se
            } else {
                0.0
            };
            tap + squeak
        }

        // Crisp double-transient mechanical flashlight switch snap.
        SfxKind::FlashlightClick { on } => {
            let e1 = (-t * 360.0).exp() * (t * 1800.0).min(1.0);
            let t1 = v.svf1.process_bp(white) * e1 * 0.95
                + sine01(advance_phase(&mut v.p1, if on { 2150.0 } else { 1720.0 }, inv_sr)) * e1 * 0.42;

            let t2_s = t - 0.022;
            let t2 = if t2_s >= 0.0 {
                let e2 = (-t2_s * 280.0).exp() * (t2_s * 2200.0).min(1.0);
                v.svf2.process_bp(white) * e2 * 0.85
                    + sine01(advance_phase(&mut v.p2, if on { 2950.0 } else { 1980.0 }, inv_sr)) * e2 * 0.34
            } else {
                0.0
            };
            (t1 + t2) * 0.72
        }

        // Almond Water: aluminum can tab pop + fizz hiss + two refreshing gulps.
        SfxKind::AlmondWater => {
            let mut s = 0.0;
            // Tab pop at t = 0..0.04s.
            if t < 0.06 {
                let ep = (-t * 140.0).exp();
                s += (sine01(advance_phase(&mut v.p1, 1680.0, inv_sr)) * 0.32
                    + sine01(advance_phase(&mut v.p2, 2850.0, inv_sr)) * 0.20
                    + white * 0.25)
                    * ep;
            }
            // Refreshing hiss at t = 0.02..0.28s.
            if t > 0.02 && t < 0.32 {
                let ht = t - 0.02;
                let eh = (ht * 55.0).min(1.0) * (-ht * 14.0).exp();
                s += v.svf1.process_bp(white) * eh * 0.42;
            }
            // Two soft gulps at t = 0.24s and t = 0.50s.
            for &gt0 in &[0.24f32, 0.50] {
                let gt = t - gt0;
                if gt > 0.0 && gt < 0.17 {
                    let gu = gt / 0.17;
                    let ge = (gu * std::f32::consts::PI).sin();
                    let gf = 370.0 - 185.0 * gu;
                    s += sine01(advance_phase(&mut v.p3, gf, inv_sr)) * ge * 0.22;
                    s += v.svf2.process_bp(pink) * ge * 0.16;
                }
            }
            s * 0.78
        }

        // 9V Battery: metallic clip snap + tiny capacitor charge chime.
        SfxKind::Battery => {
            let snap_e = (-t * 260.0).exp();
            let snap = (v.svf1.process_bp(white) * 0.75
                + sine01(advance_phase(&mut v.p1, 3150.0, inv_sr)) * 0.25)
                * snap_e;
            let ct = (t - 0.035).max(0.0);
            let chime = if t > 0.035 {
                let ce = (ct * 120.0).min(1.0) * (-ct * 9.5).exp();
                let c1 = sine01(advance_phase(&mut v.p2, 880.0, inv_sr)) * 0.22;
                let c2 = sine01(advance_phase(&mut v.p3, 1318.5, inv_sr)) * 0.16;
                (c1 + c2) * ce
            } else {
                0.0
            };
            (snap * 0.68 + chime) * 0.85
        }

        // Glowstick crack: sharp plastic snap + faint ampoule chemical fizz.
        SfxKind::Glowstick => {
            let crack_e = (-t * 210.0).exp() * (t * 2000.0).min(1.0);
            let crack = v.svf1.process_bp(white) * crack_e * 1.1
                + sine01(advance_phase(&mut v.p1, 2150.0, inv_sr)) * crack_e * 0.25;
            let tinkle_t = t - 0.018;
            let tinkle = if tinkle_t > 0.0 && tinkle_t < 0.06 {
                let te = (-tinkle_t * 95.0).exp();
                sine01(advance_phase(&mut v.p2, 6400.0, inv_sr)) * te * 0.12
            } else {
                0.0
            };
            let fizz_e = (t * 35.0).min(1.0) * (-t * 4.8).exp();
            let fizz = v.svf2.process_hp(white) * fizz_e * 0.12;
            (crack + tinkle + fizz) * 0.78
        }

        // LoreNote VHS paper rustle + faint eerie tape chime.
        SfxKind::LoreNote => {
            let rustle_e = (t * 28.0).min(1.0) * (-t * 8.5).exp();
            let rustle = v.svf1.process_bp(pink * 0.7 + white * 0.3) * rustle_e * 0.38;
            let chime_e = (t * 14.0).min(1.0) * (-t * 3.2).exp();
            let c = (sine01(advance_phase(&mut v.p1, 440.0, inv_sr)) * 0.13
                + sine01(advance_phase(&mut v.p2, 659.25, inv_sr)) * 0.09)
                * chime_e;
            rustle + c
        }

        // Heavy metallic fuse breaker lever thunk + electrical surge hum!
        SfxKind::FuseActivate => {
            let thunk_e = (t * 380.0).min(1.0) * (-t * 26.0).exp();
            let f_t = 122.0 - 72.0 * (t * 12.0).min(1.0);
            let thunk = sine01(advance_phase(&mut v.p1, f_t, inv_sr)) * thunk_e * 0.65
                + sine01(advance_phase(&mut v.p2, 412.0, inv_sr)) * (-t * 34.0).exp() * 0.24
                + white * (-t * 60.0).exp() * 0.32;

            let surge_t = (t - 0.06).max(0.0);
            let surge = if t > 0.06 {
                let se = (surge_t * 28.0).min(1.0) * (-surge_t * 2.4).exp();
                let hf = 55.0 + 65.0 * (surge_t * 3.5).min(1.0);
                let h = saw01(advance_phase(&mut v.p3, hf, inv_sr)) * 0.18
                    + sine01(advance_phase(&mut v.p4, hf * 2.0, inv_sr)) * 0.20;
                let arc = v.svf1.process_bp(white) * (-surge_t * 8.5).exp() * 0.26;
                (h + arc) * se
            } else {
                0.0
            };
            (thunk + surge) * 0.85
        }

        // Exit Elevator open: deep resonant two-tone chime + pneumatic door slide!
        SfxKind::ExitOpened => {
            let chime1_e = (t * 45.0).min(1.0) * (-t * 1.6).exp();
            let chime1 = (sine01(advance_phase(&mut v.p1, 587.33, inv_sr)) * 0.28
                + sine01((v.p1 * 2.0).fract()) * 0.08)
                * chime1_e;

            let c2_t = t - 0.34;
            let chime2 = if c2_t > 0.0 {
                let e = (c2_t * 45.0).min(1.0) * (-c2_t * 1.4).exp();
                (sine01(advance_phase(&mut v.p2, 493.88, inv_sr)) * 0.30
                    + sine01((v.p2 * 2.0).fract()) * 0.07)
                    * e
            } else {
                0.0
            };

            // Pneumatic hydraulic door hiss & steel slide rumble (0.28..1.95s).
            let d_t = t - 0.28;
            let door = if d_t > 0.0 && d_t < 1.67 {
                let du = d_t / 1.67;
                let de = (du * std::f32::consts::PI).sin();
                let hiss = v.svf1.process_bp(white * 0.5 + pink * 0.5) * de * 0.22;
                let slide = v.svf2.process_lp(pink) * de * 0.34;
                hiss + slide
            } else {
                0.0
            };
            (chime1 + chime2 + door) * 0.82
        }

        // Warm eerie ascending chord swell upon escaping a sector.
        SfxKind::SectorEscaped => {
            let env = (u * 5.0).min(1.0) * (1.0 - u).powf(1.5);
            let f1 = 220.0 + 41.6 * u;
            let f2 = 329.63 + 62.4 * u;
            let f3 = 440.0 + 83.2 * u;
            let s = sine01(advance_phase(&mut v.p1, f1, inv_sr)) * 0.22
                + tri01(advance_phase(&mut v.p2, f2, inv_sr)) * 0.14
                + sine01(advance_phase(&mut v.p3, f3, inv_sr)) * 0.12;
            s * env * 0.80
        }

        // Bacteria/Howler: horrifying distorted FM / ring-mod descending cassette-tape scream!
        SfxKind::BacteriaShriek => {
            let env = (u * 26.0).min(1.0) * (1.0 - u).powf(1.35);
            // Tape wobble + erratic vibrato jitter.
            let warble = sine01(advance_phase(&mut v.p4, 11.5 + 7.5 * (1.0 - u), inv_sr));
            let tape_sag = 1.0 - 0.82 * u.powf(0.75);
            let carrier_f = (165.0 + 820.0 * tape_sag) * (1.0 + warble * 0.08);
            let mod_f = carrier_f * 2.73;
            let mod_idx = 6.2 - 3.4 * u;

            let m = sine01(advance_phase(&mut v.p2, mod_f, inv_sr));
            let car_p = advance_phase(&mut v.p1, carrier_f + m * mod_f * mod_idx * 0.08, inv_sr);
            let fm_sig = sine01(car_p + m * 0.42);
            // Ring-mod gritty metallic sub-carrier.
            let ring = sine01(advance_phase(&mut v.p3, 108.0 - 38.0 * u, inv_sr));
            let screech = fm_sig * (0.45 + 0.55 * ring);

            if ((t * sr) as u32 & 31) == 0 {
                v.svf1.set_params(1620.0 - 1080.0 * u, 2.8, sr);
            }
            let grit = v.svf1.process_bp(screech + white * 0.24);
            let dist = ((grit * 3.6 + screech * 1.4).tanh()) * env;
            dist * 0.72
        }

        // Smiler: eerie metallic static swarm buzz/hiss!
        SfxKind::SmilerBuzz => {
            let env = (u * 18.0).min(1.0) * (1.0 - u).powf(1.4);
            let flutter = 0.42 + 0.58 * sine01(advance_phase(&mut v.p4, 31.0, inv_sr)).abs();
            let s1 = saw01(advance_phase(&mut v.p1, 311.0, inv_sr));
            let s2 = saw01(advance_phase(&mut v.p2, 327.0, inv_sr));
            let s3 = sine01(advance_phase(&mut v.p3, 643.0, inv_sr));
            if ((t * sr) as u32 & 31) == 0 {
                let sweep = 2400.0 + 2600.0 * (u * std::f32::consts::PI * 2.0).sin().abs();
                v.svf1.set_params(sweep, 3.6, sr);
            }
            let swarm_noise = v.svf1.process_bp(white);
            let metal = ((s1 + s2) * 0.22 + s3 * 0.16) * flutter;
            ((metal + swarm_noise * 0.55) * 1.6).tanh() * env * 0.62
        }

        // Hound: deep guttural saw-formant growl + sharp snapping bark + panting tail.
        SfxKind::HoundGrowl => {
            let growl_env = (t * 28.0).min(1.0) * (1.0 - (t / 0.90).clamp(0.0, 1.0)).powf(0.8);
            let rattle = 0.45 + 0.55 * sine01(advance_phase(&mut v.p4, 25.0, inv_sr)).abs();
            let s1 = saw01(advance_phase(&mut v.p1, 68.0 - 14.0 * u, inv_sr));
            let s2 = saw01(advance_phase(&mut v.p2, 72.5 - 12.0 * u, inv_sr));
            let throat = (s1 + s2) * 0.45 * rattle + pink * 0.25;
            let f_growl = v.svf1.process_bp(throat) * 0.72 + v.svf2.process_bp(throat) * 0.42;
            let growl = (f_growl * 2.1).tanh() * growl_env * 0.62;

            // Sharp snapping bark burst around t = 0.54..0.82s.
            let bt = t - 0.54;
            let bark = if bt > 0.0 && bt < 0.28 {
                let bu = bt / 0.28;
                let be = (bt * 90.0).min(1.0) * (-bt * 12.0).exp();
                let bf = 285.0 - 185.0 * bu.powf(0.6);
                let b_sig = saw01(advance_phase(&mut v.p3, bf, inv_sr)) * 0.55 + white * 0.55;
                (b_sig * 1.8).tanh() * be * 0.66
            } else {
                0.0
            };

            // Wet rasping panting tail (0.86..1.52s).
            let pt = t - 0.86;
            let pant = if pt > 0.0 {
                let pulse = (pt * std::f32::consts::PI * 5.2).sin().abs().powf(1.5);
                let pe = (1.0 - (pt / 0.69).clamp(0.0, 1.0)).powf(1.1);
                v.svf2.process_bp(pink * 0.6 + white * 0.4) * pulse * pe * 0.28
            } else {
                0.0
            };
            growl + bark + pant
        }

        // Partygoer: uncanny warbling pitch-bent giggle + sharp latex balloon squeak!
        SfxKind::PartygoerGiggle => {
            // Four eerie pitch-bent giggle syllables: "he-he-he-he!"
            let mut giggle = 0.0;
            let bursts: [(f32, f32, f32); 4] = [
                (0.04, 0.16, 610.0),
                (0.22, 0.17, 740.0),
                (0.41, 0.17, 680.0),
                (0.60, 0.22, 540.0),
            ];
            for &(t0, d, f_base) in &bursts {
                let gt = t - t0;
                if gt > 0.0 && gt < d {
                    let gu = gt / d;
                    let ge = (gu * std::f32::consts::PI).sin().powf(0.75);
                    let vib = sine01(advance_phase(&mut v.p4, 15.5, inv_sr)) * 0.09;
                    let f = f_base * (1.0 + 0.34 * gu - 0.50 * gu * gu + vib);
                    let raw = saw01(advance_phase(&mut v.p1, f, inv_sr)) * 0.42
                        + sine01(advance_phase(&mut v.p2, f * 1.98, inv_sr)) * 0.24
                        + pink * 0.18;
                    giggle += (v.svf1.process_bp(raw) * 0.95 + v.svf2.process_bp(raw) * 0.38) * ge;
                }
            }

            // Sharp latex balloon squeak tail (0.94..1.52s).
            let st = t - 0.94;
            let squeak = if st > 0.0 && st < 0.58 {
                let su = st / 0.58;
                let se = (su * 16.0).min(1.0) * (1.0 - su).powf(1.2);
                let sf = 2350.0 + 1650.0 * (su * std::f32::consts::PI).sin() - 480.0 * su;
                let slip = 0.60 + 0.40 * sine01(advance_phase(&mut v.p4, 38.0, inv_sr));
                let sq = sine01(advance_phase(&mut v.p3, sf, inv_sr)) * 0.42
                    + tri01((v.p3 * 1.0).fract()) * 0.18;
                sq * slip * se * 0.56
            } else {
                0.0
            };
            ((giggle * 0.78 + squeak) * 1.25).tanh() * 0.74
        }

        // SkinStealer: hollow wooden clicking mimic whisper + low rasping inhale!
        SfxKind::SkinStealerMimic => {
            // Hollow jaw/knuckle wooden clicks.
            let mut clicks = 0.0;
            for &(ct0, cf) in &[(0.04f32, 740.0f32), (0.16, 980.0), (0.31, 660.0), (0.45, 1140.0)] {
                let ct = t - ct0;
                if ct > 0.0 && ct < 0.075 {
                    let ce = (ct * 900.0).min(1.0) * (-ct * 78.0).exp();
                    clicks += (sine01(advance_phase(&mut v.p1, cf, inv_sr)) * 0.48
                        + v.svf1.process_bp(white) * 0.55)
                        * ce;
                }
            }

            // Unintelligible eerie whispered mimic contour (0.18..0.82s).
            let mt = t - 0.18;
            let mimic = if mt > 0.0 && mt < 0.64 {
                let mu = mt / 0.64;
                if ((t * sr) as u32 & 31) == 0 {
                    let fc = 540.0 + 980.0 * (mu * std::f32::consts::PI * 2.5).sin().abs();
                    v.svf2.set_params(fc, 4.8, sr);
                }
                let me = (mu * std::f32::consts::PI).sin().powf(0.9);
                let carrier = pink * 0.65 + white * 0.35 + saw01(advance_phase(&mut v.p2, 92.0 - 24.0 * mu, inv_sr)) * 0.14;
                v.svf2.process_bp(carrier) * me * 0.72
            } else {
                0.0
            };

            // Low rasping inhale rising eerily across 0.78..1.80s.
            let rt = t - 0.78;
            let rasp = if rt > 0.0 {
                let ru = (rt / 1.04).clamp(0.0, 1.0);
                let re = (ru * std::f32::consts::PI).sin().powf(0.8);
                let croak = 0.55 + 0.45 * sine01(advance_phase(&mut v.p4, 19.0, inv_sr));
                let chest = saw01(advance_phase(&mut v.p3, 58.0 + 18.0 * ru, inv_sr)) * 0.28 + pink * 0.58;
                v.svf1.process_bp(chest) * croak * re * 0.62
            } else {
                0.0
            };
            (clicks * 0.85 + mimic + rasp).tanh() * 0.78
        }

        // PlushDino (friendly): gentle warm glowing marimba/pad comfort chime!
        SfxKind::PlushDinoChime => {
            let notes: [(f32, f32); 4] = [
                (0.00, 261.63), // C4
                (0.18, 329.63), // E4
                (0.36, 392.00), // G4
                (0.56, 587.33), // D5 (warm add9 sparkle)
            ];
            let mut marimba = 0.0;
            for &(t0, freq) in &notes {
                let nt = t - t0;
                if nt >= 0.0 {
                    let ne = (nt * 120.0).min(1.0) * (-nt * 3.4).exp();
                    let ph = (nt * freq).fract();
                    let tone = sine01(ph) * 0.55
                        + sine01((ph * 4.0).fract()) * 0.14 * (-nt * 11.0).exp();
                    marimba += tone * ne * 0.36;
                }
            }
            let pad_env = (u * 3.5).min(1.0) * (1.0 - u).powf(1.3);
            let pad = (sine01(advance_phase(&mut v.p2, 261.63, inv_sr)) * 0.14
                + tri01(advance_phase(&mut v.p3, 392.00, inv_sr)) * 0.10
                + sine01(advance_phase(&mut v.p4, 523.25, inv_sr)) * 0.07)
                * pad_env;
            v.svf1.process_lp(marimba + pad) * 0.92
        }

        // Player Damaged / Hit: brutal sub-bass impact + static glitch burst!
        SfxKind::PlayerDamaged { downed } => {
            let sub_e = (t * 480.0).min(1.0) * (-t * if downed { 4.2 } else { 7.5 }).exp();
            let sub_f = 32.0 + 108.0 * (-t * 16.0).exp();
            let sub = sine01(advance_phase(&mut v.p1, sub_f, inv_sr)) * sub_e * 0.85;

            // Decimated sample-and-hold static glitch burst!
            v.hold_timer -= inv_sr;
            if v.hold_timer <= 0.0 {
                v.hold_timer = if t < 0.25 { 0.00035 + t * 0.0018 } else { 0.0025 };
                v.hold_val = white;
            }
            let glitch_e = (-t * if downed { 5.2 } else { 11.0 }).exp();
            let glitch = v.svf1.process_bp(v.hold_val) * glitch_e * 0.72;

            // Faint high ringing tinnitus when downed.
            let ring = if downed {
                sine01(advance_phase(&mut v.p2, 3720.0, inv_sr)) * (u * 8.0).min(1.0) * (1.0 - u) * 0.09
            } else {
                0.0
            };
            ((sub + glitch + ring) * 1.15).tanh() * 0.90
        }

        // Player Revived: warm rising major-9th relief pad chord!
        SfxKind::PlayerRevived => {
            let env = (u * 3.8).min(1.0) * (1.0 - u).powf(1.4);
            let s = sine01(advance_phase(&mut v.p1, 261.63, inv_sr)) * 0.26
                + sine01(advance_phase(&mut v.p2, 392.0, inv_sr)) * 0.19
                + tri01(advance_phase(&mut v.p3, 493.88, inv_sr)) * 0.11
                + sine01(advance_phase(&mut v.p4, 587.33, inv_sr)) * 0.12;
            if ((t * sr) as u32 & 31) == 0 {
                v.svf1.set_params(340.0 + 2100.0 * u, 1.1, sr);
            }
            v.svf1.process_lp(s) * env * 0.95
        }

        // Tactile analog UI click.
        SfxKind::UiClick => {
            let e = (t * 2200.0).min(1.0) * (-t * 170.0).exp();
            let body = sine01(advance_phase(&mut v.p1, 1480.0, inv_sr)) * 0.34;
            let tick = v.svf1.process_bp(white) * 0.42;
            (body + tick) * e * 0.65
        }

        // Distant far-off metallic thud.
        SfxKind::DistantMetalThud => {
            let e = (t * 80.0).min(1.0) * (-t * 3.2).exp();
            let p = v.pitch;
            let s = sine01(advance_phase(&mut v.p1, 82.0 * p, inv_sr)) * 0.48
                + sine01(advance_phase(&mut v.p2, 137.0 * p, inv_sr)) * 0.25
                + sine01(advance_phase(&mut v.p3, 219.0 * p, inv_sr)) * 0.14
                + v.svf1.process_bp(pink) * (-t * 12.0).exp() * 0.35;
            s * e * 0.72
        }

        // Distant scraping echo across corridor concrete/metal.
        SfxKind::DistantScrape => {
            let env = (u * std::f32::consts::PI).sin();
            if ((t * sr) as u32 & 31) == 0 {
                let fc = (900.0 + 1350.0 * (u * 2.4).sin().abs()) * v.pitch;
                v.svf1.set_params(fc, 6.8, sr);
            }
            let friction = v.svf1.process_bp(pink * 0.6 + white * 0.4);
            friction * env * 0.55
        }

        // Quiet distant fluorescent ballast pop & brief arc sputter.
        SfxKind::DistantBallastPop => {
            let pop = (-t * 140.0).exp() * (white * 0.5 + sine01(advance_phase(&mut v.p1, 1850.0, inv_sr)) * 0.3);
            let sputter = if t > 0.03 {
                let se = (-t * 6.5).exp();
                v.svf1.process_bp(white) * (t * 280.0).sin().abs() * se * 0.28
            } else {
                0.0
            };
            (pop + sputter) * 0.65
        }

        // Jump effort: soft hazmat cloth snap + subtle upward breath/push-off air whoosh.
        SfxKind::JumpEffort => {
            let p = v.pitch;
            let snap_e = (t * 600.0).min(1.0) * (-t * 48.0).exp();
            let snap = v.svf1.process_bp(pink * 0.65 + white * 0.35) * snap_e * 0.42;

            if ((t * sr) as u32 & 15) == 0 {
                let fc = ((480.0 + 1020.0 * u.powf(0.85)) * p).clamp(160.0, sr * 0.36);
                v.svf2.set_params(fc, 1.6, sr);
            }
            let whoosh_e = (u * 5.5).min(1.0) * (1.0 - u).powf(1.55);
            let whoosh = v.svf2.process_bp(pink * 0.72 + white * 0.28) * whoosh_e * 0.38;

            let lift_e = (t * 180.0).min(1.0) * (-t * 22.0).exp();
            let lift = sine01(advance_phase(&mut v.p1, (75.0 + 58.0 * u) * p, inv_sr)) * lift_e * 0.16;
            (snap + whoosh + lift) * 0.85
        }

        // Surface-aware weighted double-foot landing thud scaled by impact gain.
        SfxKind::LandThud { surface } => {
            let p = v.pitch;
            let raw = match surface {
                // Concrete: solid heavy heel-pair impact + knock + grit scatter.
                1 => {
                    let body_e = (t * 420.0).min(1.0) * (-t * 28.0).exp();
                    let body = sine01(advance_phase(&mut v.p1, (142.0 - 86.0 * u) * p, inv_sr)) * body_e * 0.56;
                    let knock = v.svf1.process_bp(white) * (-t * 36.0).exp() * 0.52;
                    let grit = v.svf2.process_hp(white) * (-t * 20.0).exp() * 0.18;
                    body + knock + grit
                }
                // Steel grate: heavy metallic stomp + four hollow ringing modes.
                2 => {
                    let hit_e = (t * 500.0).min(1.0) * (-t * 38.0).exp();
                    let strike = v.svf1.process_bp(white) * hit_e * 0.52;
                    let ring_e = (t * 240.0).min(1.0) * (-t * 8.2).exp();
                    let sub = sine01(advance_phase(&mut v.p1, (110.0 - 44.0 * u) * p, inv_sr)) * (-t * 22.0).exp() * 0.42;
                    let m1 = sine01(advance_phase(&mut v.p2, 245.0 * p, inv_sr)) * 0.24;
                    let m2 = sine01(advance_phase(&mut v.p3, 458.0 * p, inv_sr)) * 0.18;
                    let m3 = sine01(advance_phase(&mut v.p4, 762.0 * p, inv_sr)) * 0.12;
                    let body_ping = v.svf2.process_bp(pink) * (-t * 14.0).exp() * 0.28;
                    sub + strike + (m1 + m2 + m3) * ring_e + body_ping
                }
                // Shallow water (Poolrooms): heavy double splash + spray + two droplet bubbles.
                3 => {
                    let splash_e = (t * 110.0).min(1.0) * (-t * 6.2).exp();
                    if ((t * sr) as u32 & 15) == 0 {
                        let fc = ((2100.0 - 1550.0 * u) * p).clamp(240.0, sr * 0.36);
                        v.svf1.set_params(fc, 1.5, sr);
                    }
                    let sub = sine01(advance_phase(&mut v.p1, (92.0 - 48.0 * u) * p, inv_sr)) * (-t * 18.0).exp() * 0.42;
                    let splash = v.svf1.process_bp(white * 0.55 + pink * 0.45) * splash_e * 0.58;
                    let spray = v.svf2.process_hp(pink) * (-t * 10.5).exp() * 0.22;
                    let mut drops = 0.0;
                    for &(dt0, df0) in &[(0.08f32, 540.0f32), (0.17, 720.0)] {
                        let dt_b = t - dt0;
                        if dt_b > 0.0 && dt_b < 0.08 {
                            let bu = dt_b / 0.08;
                            let de = (bu * 20.0).min(1.0) * (1.0 - bu).powf(1.6);
                            let df = (df0 + 580.0 * bu * bu) * p;
                            drops += sine01(advance_phase(&mut v.p2, df, inv_sr)) * de * 0.16;
                        }
                    }
                    sub + splash + spray + drops
                }
                // Wood plank: deep hollow double-board boom + slap + brief creak.
                4 => {
                    let boom_e = (t * 360.0).min(1.0) * (-t * 22.0).exp();
                    let b1 = sine01(advance_phase(&mut v.p1, (128.0 - 72.0 * u) * p, inv_sr)) * 0.54;
                    let b2 = sine01(advance_phase(&mut v.p2, 256.0 * p, inv_sr)) * 0.26;
                    let slap = v.svf2.process_bp(white) * (-t * 48.0).exp() * 0.40;
                    let ct = t - 0.05;
                    let creak = if ct > 0.0 && ct < 0.19 {
                        let cu = ct / 0.19;
                        let ce = (cu * std::f32::consts::PI).sin();
                        let saw = saw01(advance_phase(&mut v.p3, (390.0 + 170.0 * cu) * p, inv_sr));
                        let stick = 0.5 + 0.5 * sine01(advance_phase(&mut v.p4, 30.0, inv_sr));
                        v.svf1.process_bp(saw) * ce * stick * 0.22
                    } else {
                        0.0
                    };
                    (b1 + b2) * boom_e + slap + creak
                }
                // Ceramic tile: crisp hard porcelain slap + bright tile resonances.
                5 => {
                    let sub_e = (t * 480.0).min(1.0) * (-t * 32.0).exp();
                    let sub = sine01(advance_phase(&mut v.p1, (185.0 - 98.0 * u) * p, inv_sr)) * sub_e * 0.46;
                    let crack = v.svf1.process_bp(white) * (-t * 82.0).exp() * 0.68;
                    let ping_e = (t * 600.0).min(1.0) * (-t * 28.0).exp();
                    let m1 = sine01(advance_phase(&mut v.p2, 1420.0 * p, inv_sr)) * 0.26;
                    let m2 = sine01(advance_phase(&mut v.p3, 2480.0 * p, inv_sr)) * 0.18;
                    let ring = v.svf2.process_bp(white) * (-t * 34.0).exp() * 0.28;
                    sub + crack + (m1 + m2) * ping_e + ring
                }
                // Coarse asphalt: heavy stomp + gritty grind + gravel scatter.
                6 => {
                    let body_e = (t * 340.0).min(1.0) * (-t * 28.0).exp();
                    let body = sine01(advance_phase(&mut v.p1, (98.0 - 54.0 * u) * p, inv_sr)) * body_e * 0.50;
                    if ((t * sr) as u32 & 15) == 0 {
                        let fc = ((820.0 + 1040.0 * u) * p).clamp(200.0, sr * 0.36);
                        v.svf1.set_params(fc, 2.0, sr);
                    }
                    let grit = v.svf1.process_bp(white * 0.65 + pink * 0.35) * (-t * 14.0).exp() * 0.48;
                    let gravel = v.svf2.process_hp(white) * (-t * 20.0).exp() * (0.35 + 0.65 * sine01(advance_phase(&mut v.p2, 68.0, inv_sr)).abs()) * 0.24;
                    body + grit + gravel
                }
                // Grass: muffled earthy stomp + leafy brush.
                7 => {
                    let body_e = (t * 190.0).min(1.0) * (-t * 20.0).exp();
                    let body = sine01(advance_phase(&mut v.p1, (64.0 - 30.0 * u) * p, inv_sr)) * body_e * 0.52;
                    let brush_e = (t * 48.0).min(1.0) * (-t * 9.5).exp();
                    let r1 = v.svf1.process_bp(pink) * brush_e * 0.46;
                    let r2 = v.svf2.process_bp(white) * brush_e * 0.24;
                    body + r1 + r2
                }
                // Plush red carpet: deep velvet sub thump + warm muffled cushion.
                8 => {
                    let body_e = (t * 220.0).min(1.0) * (-t * 18.0).exp();
                    let sub = sine01(advance_phase(&mut v.p1, (58.0 - 28.0 * u) * p, inv_sr)) * body_e * 0.68;
                    let pile = v.svf1.process_lp(pink) * (t * 110.0).min(1.0) * (-t * 15.0).exp() * 0.48;
                    let brush = v.svf2.process_bp(pink) * (-t * 20.0).exp() * 0.12;
                    sub + pile + brush
                }
                // Linoleum: firm flat thump + crisp slap + brief rubber scuff/squeak.
                9 => {
                    let body_e = (t * 440.0).min(1.0) * (-t * 30.0).exp();
                    let body = sine01(advance_phase(&mut v.p1, (195.0 - 115.0 * u) * p, inv_sr)) * body_e * 0.48;
                    let slap = v.svf1.process_bp(white) * (-t * 44.0).exp() * 0.52;
                    let st = t - 0.04;
                    let squeak = if st > 0.0 && st < 0.13 {
                        let su = st / 0.13;
                        let se = (su * std::f32::consts::PI).sin().powf(1.2);
                        let sf = (1950.0 + 820.0 * (su * std::f32::consts::PI).sin() - 240.0 * su) * p;
                        let tone = sine01(advance_phase(&mut v.p2, sf, inv_sr)) * 0.18;
                        (tone + v.svf2.process_bp(white) * 0.08) * se
                    } else {
                        0.0
                    };
                    body + slap + squeak
                }
                // Damp yellow Backrooms carpet (default surface 0).
                _ => {
                    let body_e = (t * 260.0).min(1.0) * (-t * 24.0).exp();
                    let body = sine01(advance_phase(&mut v.p1, (78.0 - 40.0 * u) * p, inv_sr)) * body_e * 0.62;
                    let sq = v.svf1.process_bp(pink) * (t * 95.0).min(1.0) * (-t * 17.5).exp() * 0.48;
                    let puff = v.svf2.process_hp(white) * (-t * 14.0).exp() * 0.09;
                    body + sq + puff
                }
            };
            (raw * 1.15).tanh() * 0.85
        }

        // Crouch / stand fabric & hazmat gear shift rustle.
        SfxKind::CrouchRustle { down } => {
            let p = v.pitch;
            if ((t * sr) as u32 & 15) == 0 {
                let fc = if down {
                    (980.0 - 620.0 * u) * p
                } else {
                    (520.0 + 1000.0 * u) * p
                }
                .clamp(160.0, sr * 0.36);
                v.svf1.set_params(fc, 1.8, sr);
            }
            let env = (u * 5.0).min(1.0) * (1.0 - u).powf(1.35);
            let rustle = v.svf1.process_bp(pink * 0.75 + white * 0.25) * env * 0.56;
            let detail = if down {
                let ct = t - 0.07;
                if ct > 0.0 && ct < 0.06 {
                    let ce = (-ct * 68.0).exp();
                    v.svf2.process_bp(white) * ce * 0.22
                } else {
                    0.0
                }
            } else {
                v.svf2.process_hp(white) * env * 0.14
            };
            (rustle + detail) * 0.76
        }

        // Deep surreal Backrooms VHS/noclip sub-drop + shimmering resonant whoosh + tape flutter.
        SfxKind::LevelTransition => {
            let env = (u * 14.0).min(1.0) * (1.0 - u).powf(1.45);
            let flutter = 1.0
                + 0.035 * sine01(advance_phase(&mut v.p4, 6.8, inv_sr))
                + 0.015 * (t * 144.5).sin();

            // Deep sub-drop gliding from 118 Hz -> 31 Hz with faint eerie detuned fifth beating.
            let sub_f = (31.0 + 87.0 * (-t * 1.95).exp()) * flutter;
            let sub1 = sine01(advance_phase(&mut v.p1, sub_f, inv_sr)) * 0.52;
            let sub2 = sine01(advance_phase(&mut v.p2, sub_f * 1.503, inv_sr)) * 0.18 * (1.0 - u * 0.45);

            // Shimmering resonant bandpass whoosh arc + secondary harmonic sweep.
            if ((t * sr) as u32 & 31) == 0 {
                let arc = (u * std::f32::consts::PI).sin();
                let fc1 = (260.0 + 2390.0 * arc.powf(0.9)).clamp(160.0, sr * 0.36);
                let fc2 = (920.0 + 2480.0 * u.powf(0.8) * (1.0 - 0.35 * u)).clamp(240.0, sr * 0.38);
                v.svf1.set_params(fc1, 4.2, sr);
                v.svf2.set_params(fc2, 5.2, sr);
            }
            let noise_blend = pink * 0.62 + white * 0.38;
            let whoosh = v.svf1.process_bp(noise_blend) * 0.56;
            let shimmer = v.svf2.process_bp(noise_blend + sub2 * 0.25) * 0.34;

            // Brief VHS tracking warble/glitch near onset (0.12..0.44s).
            let gt = t - 0.12;
            let glitch = if gt > 0.0 && gt < 0.32 {
                v.hold_timer -= inv_sr;
                if v.hold_timer <= 0.0 {
                    v.hold_timer = 0.00055 + (gt / 0.32) * 0.0018;
                    v.hold_val = white;
                }
                let ge = ((gt / 0.32) * std::f32::consts::PI).sin();
                let tape_hiss = v.hold_val * ge * 0.14;
                let tracking = sine01(advance_phase(&mut v.p3, 1650.0 - 980.0 * (gt / 0.32), inv_sr)) * ge * 0.08;
                tape_hiss + tracking
            } else {
                0.0
            };

            let tape_wow = 0.88 + 0.12 * (t * 42.7).sin();
            (((sub1 + sub2) * 1.1 + (whoosh + shimmer) * tape_wow + glitch) * 1.08).tanh() * env * 0.86
        }
    }
}
