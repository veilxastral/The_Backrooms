//! Zero-asset-bloat, real-time, lock-free-friendly 48 kHz Stereo Procedural Horror DSP Engine
//! for BACKROOMS: LIMINAL.
//!
//! Pure safe Rust with zero platform-specific dependencies (Linux, `aarch64-linux-android`,
//! `x86_64-linux-android`). Zero heap allocations inside [`AudioEngine::render_interleaved_f32`].

#[path = "Ambience.rs"]
pub mod ambience;
#[path = "Signal_Processing.rs"]
pub mod dsp;
#[path = "Sample_Bank.rs"]
pub mod sample_bank;
#[path = "Sound_Effects.rs"]
pub mod sfx;

use ambience::AmbienceEngine;
use backrooms_core::proto::{EntityKind, ItemKind, WorldEvent};
use backrooms_core::world::{BiomeId, TileType};
use dsp::{sanitize, smoothing_coeff, soft_limit, CorridorReverb, DcBlocker};
use sfx::{SfxKind, SfxPool};

/// Optional stub kept for workspace compatibility.
#[inline]
pub fn init() {}

/// Real-time stereo procedural horror audio engine.
pub struct AudioEngine {
    sample_rate: u32,
    ambience: AmbienceEngine,
    sfx: SfxPool,
    reverb: CorridorReverb,
    dc_l: DcBlocker,
    dc_r: DcBlocker,

    // Target and smoothly slewed mixer gains.
    target_master: f32,
    target_ambience: f32,
    target_sfx: f32,
    curr_master: f32,
    curr_ambience: f32,
    curr_sfx: f32,
    gain_alpha: f32,

    // Listener state.
    lx: f32,
    lz: f32,
    yaw: f32,
    biome: BiomeId,
    tile: TileType,
    sanity: f32,
    entity_danger: f32,
    light_flicker: f32,
    walk_speed: f32,
    crouching: bool,
    active_playing: bool,

    // Procedural footstep cadence tracker.
    step_accum: f32,
    foot_side: f32,
    reverb_ctrl_counter: u32,
}

impl AudioEngine {
    /// Construct a new procedural audio engine tuned to `sample_rate` (typically `48_000`).
    /// All internal delay buffers are allocated once here; subsequent audio rendering performs
    /// zero heap allocations.
    pub fn new(sample_rate: u32) -> Self {
        let sr = if sample_rate == 0 {
            48_000
        } else {
            sample_rate.clamp(8_000, 192_000)
        };
        Self {
            sample_rate: sr,
            ambience: AmbienceEngine::new(sr),
            sfx: SfxPool::new(sr),
            reverb: CorridorReverb::new(sr),
            dc_l: DcBlocker::new(sr as f32),
            dc_r: DcBlocker::new(sr as f32),

            target_master: 0.90,
            target_ambience: 0.85,
            target_sfx: 0.95,
            curr_master: 0.90,
            curr_ambience: 0.85,
            curr_sfx: 0.95,
            gain_alpha: smoothing_coeff(0.025, sr as f32),

            lx: 0.0,
            lz: 0.0,
            yaw: 0.0,
            biome: BiomeId::Level0Lobby,
            tile: TileType::Floor,
            sanity: 100.0,
            entity_danger: 0.0,
            light_flicker: 1.0,
            walk_speed: 0.0,
            crouching: false,
            active_playing: true,

            step_accum: 0.0,
            foot_side: 1.0,
            reverb_ctrl_counter: 0,
        }
    }

    #[inline]
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Update master, ambience, and SFX mix gains (`0.0..=1.5`, smoothly slewed to prevent clicks).
    pub fn set_volumes(&mut self, master: f32, ambience: f32, sfx: f32) {
        self.target_master = sanitize(master).clamp(0.0, 1.5);
        self.target_ambience = sanitize(ambience).clamp(0.0, 1.5);
        self.target_sfx = sanitize(sfx).clamp(0.0, 1.5);
    }

    /// Update listener pose, current biome/surface, horror tension state, and walking cadence inputs.
    #[allow(clippy::too_many_arguments)]
    pub fn update_listener(
        &mut self,
        x: f32,
        z: f32,
        yaw: f32,
        biome: BiomeId,
        tile: TileType,
        sanity: f32,
        entity_danger: f32,
        light_flicker: f32,
        walk_speed: f32,
        crouching: bool,
        active_playing: bool,
    ) {
        self.lx = sanitize(x);
        self.lz = sanitize(z);
        self.yaw = sanitize(yaw);
        self.biome = biome;
        self.tile = tile;
        self.sanity = sanitize(sanity).clamp(0.0, 100.0);
        self.entity_danger = sanitize(entity_danger).clamp(0.0, 1.0);
        self.light_flicker = sanitize(light_flicker).clamp(0.0, 2.0);
        self.walk_speed = sanitize(walk_speed).clamp(0.0, 16.0);
        self.crouching = crouching;
        self.active_playing = active_playing;

        self.ambience.set_biome(biome);
    }

    /// Trigger a procedural spatialized sound for a gameplay [`WorldEvent`].
    pub fn trigger_event(&mut self, event: &WorldEvent, local_player_id: u32) {
        let listener = (self.lx, self.lz, self.yaw);
        match *event {
            WorldEvent::PickupCollected {
                player_id,
                kind,
                x,
                z,
                ..
            } => {
                let sfx_kind = match kind {
                    ItemKind::AlmondWater => SfxKind::AlmondWater,
                    ItemKind::Battery => SfxKind::Battery,
                    ItemKind::Glowstick => SfxKind::Glowstick,
                    ItemKind::LoreNote => SfxKind::LoreNote,
                };
                let (gain, spatial) = if player_id == local_player_id {
                    (0.75, None)
                } else {
                    (0.65, Some((x, z, 2.0, 28.0)))
                };
                self.sfx.spawn(sfx_kind, gain, spatial, listener);
            }
            WorldEvent::FuseActivated { x, z, .. } => {
                self.sfx
                    .spawn(SfxKind::FuseActivate, 0.95, Some((x, z, 3.0, 58.0)), listener);
            }
            WorldEvent::ExitOpened { x, z, .. } => {
                self.sfx
                    .spawn(SfxKind::ExitOpened, 1.0, Some((x, z, 4.5, 110.0)), listener);
            }
            WorldEvent::SectorEscaped { .. } => {
                self.sfx.spawn(SfxKind::SectorEscaped, 0.85, None, listener);
            }
            WorldEvent::FlareDropped { player_id, x, z } => {
                let (gain, spatial) = if player_id == local_player_id {
                    (0.85, None)
                } else {
                    (0.80, Some((x, z, 2.5, 36.0)))
                };
                self.sfx.spawn(SfxKind::Glowstick, gain, spatial, listener);
            }
            WorldEvent::EntityShriek { kind, x, z, .. } => {
                let (sfx_kind, gain, max_d) = match kind {
                    EntityKind::Bacteria => (SfxKind::BacteriaShriek, 1.0, 86.0),
                    EntityKind::Smiler => (SfxKind::SmilerBuzz, 1.0, 86.0),
                    EntityKind::Hound => (SfxKind::HoundGrowl, 1.0, 78.0),
                    EntityKind::Partygoer => (SfxKind::PartygoerGiggle, 0.96, 82.0),
                    EntityKind::SkinStealer => (SfxKind::SkinStealerMimic, 1.0, 76.0),
                    EntityKind::PlushDino => (SfxKind::PlushDinoChime, 0.85, 48.0),
                };
                self.sfx
                    .spawn(sfx_kind, gain, Some((x, z, 3.5, max_d)), listener);
            }
            WorldEvent::PlayerDamaged {
                player_id,
                downed,
                x,
                z,
            } => {
                let (gain, spatial) = if player_id == local_player_id {
                    (1.0, None)
                } else {
                    (0.85, Some((x, z, 2.5, 42.0)))
                };
                self.sfx
                    .spawn(SfxKind::PlayerDamaged { downed }, gain, spatial, listener);
            }
            WorldEvent::PlayerRevived {
                player_id, x, z, ..
            } => {
                let (gain, spatial) = if player_id == local_player_id {
                    (0.88, None)
                } else {
                    (0.75, Some((x, z, 3.0, 48.0)))
                };
                self.sfx.spawn(SfxKind::PlayerRevived, gain, spatial, listener);
            }
            WorldEvent::AlmondUsed { player_id } => {
                let gain = if player_id == local_player_id { 0.88 } else { 0.25 };
                self.sfx.spawn(SfxKind::AlmondWater, gain, None, listener);
            }
            WorldEvent::BatteryUsed { player_id } => {
                let gain = if player_id == local_player_id { 0.85 } else { 0.25 };
                self.sfx.spawn(SfxKind::Battery, gain, None, listener);
            }
            WorldEvent::FlashlightClicked {
                player_id,
                on,
                x,
                z,
            } => {
                let (gain, spatial) = if player_id == local_player_id {
                    (0.78, None)
                } else {
                    (0.70, Some((x, z, 1.8, 22.0)))
                };
                self.sfx
                    .spawn(SfxKind::FlashlightClick { on }, gain, spatial, listener);
            }
        }
    }

    /// Trigger a crisp tactile analog UI click.
    pub fn trigger_ui_click(&mut self) {
        self.sfx
            .spawn(SfxKind::UiClick, 0.72, None, (self.lx, self.lz, self.yaw));
    }

    /// Trigger a subtle cloth-snap and upward breath whoosh on jump takeoff.
    pub fn trigger_jump(&mut self) {
        self.sfx
            .spawn(SfxKind::JumpEffort, 0.62, None, (self.lx, self.lz, self.yaw));
    }

    /// Trigger a surface-aware landing thud scaled by vertical impact speed (m/s).
    pub fn trigger_land(&mut self, tile: TileType, impact: f32) {
        let imp = sanitize(impact).max(0.0);
        if imp < 0.35 {
            return;
        }
        let gain = ((imp / 7.5).clamp(0.22, 1.35) * 0.95).clamp(0.0, 1.30);
        let surface = self.tile_surface_id(tile);
        self.sfx.spawn(
            SfxKind::LandThud { surface },
            gain,
            None,
            (self.lx, self.lz, self.yaw),
        );
    }

    /// Trigger a fabric/gear rustle when crouching down (`true`) or standing up (`false`).
    pub fn trigger_posture_change(&mut self, crouching: bool) {
        self.sfx.spawn(
            SfxKind::CrouchRustle { down: crouching },
            0.58,
            None,
            (self.lx, self.lz, self.yaw),
        );
    }

    /// Trigger the surreal VHS/noclip transition cue and point ambient crossfade toward `biome`.
    pub fn trigger_level_transition(&mut self, biome: BiomeId) {
        self.biome = biome;
        self.ambience.set_biome(biome);
        self.sfx.spawn(
            SfxKind::LevelTransition,
            0.96,
            None,
            (self.lx, self.lz, self.yaw),
        );
    }

    fn tile_surface_id(&self, tile: TileType) -> u8 {
        match tile {
            TileType::Floor => match self.biome {
                BiomeId::Level1Habitable | BiomeId::Level3Electrical => 1,
                _ => 0,
            },
            TileType::Wall | TileType::Pillar => 1,
            TileType::GrateFloor => 2,
            TileType::ShallowWater => 3,
            TileType::WoodFloor => 4,
            TileType::CeramicTile => 5,
            TileType::Asphalt => 6,
            TileType::Grass => 7,
            TileType::RedCarpet => 8,
            TileType::Linoleum => 9,
        }
    }

    fn choose_footstep_kind(&self) -> SfxKind {
        match self.tile {
            TileType::Floor => match self.biome {
                BiomeId::Level1Habitable | BiomeId::Level3Electrical => SfxKind::FootstepConcrete,
                _ => SfxKind::FootstepCarpet,
            },
            TileType::GrateFloor => SfxKind::FootstepGrate,
            TileType::ShallowWater => SfxKind::FootstepWater,
            TileType::WoodFloor => SfxKind::FootstepWood,
            TileType::CeramicTile => SfxKind::FootstepCeramic,
            TileType::Asphalt => SfxKind::FootstepAsphalt,
            TileType::Grass => SfxKind::FootstepGrass,
            TileType::RedCarpet => SfxKind::FootstepRedCarpet,
            TileType::Linoleum => SfxKind::FootstepLinoleum,
            TileType::Wall | TileType::Pillar => SfxKind::FootstepConcrete,
        }
    }

    #[inline]
    fn tick_footsteps(&mut self, inv_sr: f32) {
        if !self.active_playing || self.walk_speed < 0.35 {
            // Reset partway so the first stride upon moving feels immediate.
            self.step_accum = self.step_accum.min(0.65);
            return;
        }
        let stride_m = if self.crouching {
            1.28
        } else if self.walk_speed > 4.6 {
            2.15
        } else {
            1.68
        };
        let step_rate = (self.walk_speed / stride_m).clamp(1.0, 3.8);
        self.step_accum += step_rate * inv_sr;
        if self.step_accum >= 1.0 {
            self.step_accum -= 1.0;
            let vol = if self.crouching {
                0.36
            } else {
                (0.45 + (self.walk_speed / 6.0).clamp(0.0, 1.0) * 0.55).clamp(0.45, 1.0)
            };
            // Subtle stereo alternation for left/right boot offset.
            self.foot_side = -self.foot_side;
            let rx = self.yaw.cos();
            let rz = self.yaw.sin();
            let fx = self.lx + rx * self.foot_side * 0.24;
            let fz = self.lz + rz * self.foot_side * 0.24;
            let kind = self.choose_footstep_kind();
            self.sfx
                .spawn(kind, vol, Some((fx, fz, 1.6, 18.0)), (self.lx, self.lz, self.yaw));
        }
    }

    /// Render interleaved stereo `f32` frames (`[L0, R0, L1, R1, ...]`) directly into `out`.
    /// Guaranteed zero heap allocations, zero NaN/Inf, and strictly clamped to `[-0.98, 0.98]`.
    pub fn render_interleaved_f32(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        let inv_sr = 1.0 / (self.sample_rate as f32);
        let ga = self.gain_alpha;

        for frame in 0..frames {
            self.curr_master += ga * (self.target_master - self.curr_master);
            self.curr_ambience += ga * (self.target_ambience - self.curr_ambience);
            self.curr_sfx += ga * (self.target_sfx - self.curr_sfx);

            self.tick_footsteps(inv_sr);

            let amb = self.ambience.next_frame(
                self.sanity,
                self.entity_danger,
                self.light_flicker,
                self.active_playing,
            );
            if let Some(cue) = amb.distant_cue {
                self.sfx.spawn_distant(cue, self.lx, self.lz, self.yaw);
            }

            if (self.reverb_ctrl_counter & 31) == 0 {
                self.reverb.set_biome_weights(self.ambience.biome_weights());
            }
            self.reverb_ctrl_counter = self.reverb_ctrl_counter.wrapping_add(1);

            let (sfx_dl, sfx_dr, sfx_rl, sfx_rr) =
                self.sfx.next_frame(self.lx, self.lz, self.yaw);

            let amb_g = self.curr_ambience;
            let sfx_g = self.curr_sfx;

            let send_l = amb.rev_l * amb_g + sfx_rl * sfx_g;
            let send_r = amb.rev_r * amb_g + sfx_rr * sfx_g;
            let (wet_l, wet_r) = self.reverb.process(send_l, send_r);

            let mix_l = (amb.dry_l * amb_g + sfx_dl * sfx_g + wet_l) * self.curr_master;
            let mix_r = (amb.dry_r * amb_g + sfx_dr * sfx_g + wet_r) * self.curr_master;

            let out_l = soft_limit(self.dc_l.process(mix_l));
            let out_r = soft_limit(self.dc_r.process(mix_r));

            let i = frame * 2;
            out[i] = out_l;
            out[i + 1] = out_r;
        }

        if out.len() % 2 == 1 {
            out[out.len() - 1] = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn rms_lr(buf: &[f32]) -> (f32, f32) {
        let frames = buf.len() / 2;
        if frames == 0 {
            return (0.0, 0.0);
        }
        let mut sl = 0.0f64;
        let mut sr = 0.0f64;
        for f in 0..frames {
            let l = buf[f * 2] as f64;
            let r = buf[f * 2 + 1] as f64;
            sl += l * l;
            sr += r * r;
        }
        (
            (sl / frames as f64).sqrt() as f32,
            (sr / frames as f64).sqrt() as f32,
        )
    }

    fn assert_clean_bounded(buf: &[f32]) {
        for (idx, &s) in buf.iter().enumerate() {
            assert!(s.is_finite(), "non-finite sample at {idx}: {s}");
            assert!(
                s.abs() <= 0.98 + 1e-6,
                "sample exceeded soft limiter ceil at {idx}: {s}"
            );
        }
    }

    /// Estimate DFT magnitude around a target frequency (mono average) to verify 60 Hz hum.
    fn goertzel_mag(buf: &[f32], sample_rate: f32, target_hz: f32) -> f32 {
        let frames = buf.len() / 2;
        let k = (0.5 + (frames as f32 * target_hz) / sample_rate) as f32;
        let omega = 2.0 * PI * k / frames as f32;
        let coeff = 2.0 * omega.cos();
        let mut q1 = 0.0f64;
        let mut q2 = 0.0f64;
        for f in 0..frames {
            let x = 0.5 * (buf[f * 2] + buf[f * 2 + 1]) as f64;
            let q0 = coeff as f64 * q1 - q2 + x;
            q2 = q1;
            q1 = q0;
        }
        let mag2 = q1 * q1 + q2 * q2 - q1 * q2 * coeff as f64;
        (mag2.max(0.0).sqrt() / frames as f64) as f32
    }

    #[test]
    fn level0_hum_produces_rich_60hz_120hz_180hz_rms() {
        let sr = 48_000;
        let mut engine = AudioEngine::new(sr);
        engine.update_listener(
            0.0,
            0.0,
            0.0,
            BiomeId::Level0Lobby,
            TileType::Floor,
            100.0,
            0.0,
            1.0,
            0.0,
            false,
            true,
        );
        let mut buf = vec![0.0f32; sr as usize * 2]; // 1 second stereo
        engine.render_interleaved_f32(&mut buf);
        assert_clean_bounded(&buf);

        let (rl, rr) = rms_lr(&buf);
        assert!(rl > 0.01 && rr > 0.01, "Level 0 hum too quiet: L={rl}, R={rr}");

        let m60 = goertzel_mag(&buf, sr as f32, 60.0);
        let m120 = goertzel_mag(&buf, sr as f32, 120.0);
        let m180 = goertzel_mag(&buf, sr as f32, 180.0);
        assert!(m60 > 0.008, "expected clear 60 Hz hum, got {m60}");
        assert!(m120 > 0.005, "expected clear 120 Hz harmonic, got {m120}");
        assert!(m180 > 0.002, "expected clear 180 Hz harmonic, got {m180}");
    }

    #[test]
    fn biome_crossfade_transitions_smoothly_to_poolrooms() {
        let sr = 48_000;
        let mut engine = AudioEngine::new(sr);
        let mut warmup = vec![0.0f32; (sr / 4) as usize * 2];
        engine.render_interleaved_f32(&mut warmup);
        assert_clean_bounded(&warmup);
        assert!(engine.ambience.biome_weights()[0] > 0.99);

        // Walk into Poolrooms.
        engine.update_listener(
            120.0,
            0.0,
            0.0,
            BiomeId::Poolrooms,
            TileType::ShallowWater,
            100.0,
            0.0,
            1.0,
            0.0,
            false,
            true,
        );
        let mut mid = vec![0.0f32; (sr / 2) as usize * 2];
        engine.render_interleaved_f32(&mut mid);
        assert_clean_bounded(&mid);
        let w_mid = engine.ambience.biome_weights();
        // Both Level 0 and Poolrooms are smoothly mixed mid-crossfade!
        assert!(w_mid[0] > 0.1 && w_mid[3] > 0.1, "expected smooth blend, got {w_mid:?}");

        let mut settle = vec![0.0f32; sr as usize * 2 * 3];
        engine.render_interleaved_f32(&mut settle);
        assert_clean_bounded(&settle);
        let w_end = engine.ambience.biome_weights();
        assert!(w_end[3] > 0.98, "expected Poolrooms weight near 1.0, got {w_end:?}");

        // Verify serene Poolrooms chord energy (D3/A3/E4) is non-silent.
        let tail = &settle[settle.len() - sr as usize * 2..];
        let (rl, rr) = rms_lr(tail);
        assert!(rl > 0.01 && rr > 0.01, "Poolrooms ambience too quiet: L={rl}, R={rr}");
    }

    #[test]
    fn footsteps_shriek_and_flashlight_click_render_cleanly() {
        let sr = 48_000;
        let mut engine = AudioEngine::new(sr);
        engine.set_volumes(1.0, 0.0, 1.0); // isolate SFX cleanly

        // Footsteps on all 4 surfaces.
        for (biome, tile) in [
            (BiomeId::Level0Lobby, TileType::Floor),
            (BiomeId::Level1Habitable, TileType::Floor),
            (BiomeId::Level2PipeDreams, TileType::GrateFloor),
            (BiomeId::Poolrooms, TileType::ShallowWater),
        ] {
            engine.update_listener(0.0, 0.0, 0.0, biome, tile, 100.0, 0.0, 1.0, 3.8, false, true);
            let mut buf = vec![0.0f32; (sr as usize) * 2];
            engine.render_interleaved_f32(&mut buf);
            assert_clean_bounded(&buf);
            let (rl, rr) = rms_lr(&buf);
            assert!(
                rl > 0.002 && rr > 0.002,
                "footstep silent for {biome:?}/{tile:?}: L={rl}, R={rr}"
            );
        }

        // Flashlight mechanical click.
        engine.update_listener(0.0, 0.0, 0.0, BiomeId::Level0Lobby, TileType::Floor, 100.0, 0.0, 1.0, 0.0, false, true);
        let mut flush = vec![0.0f32; (sr as usize) * 2];
        engine.render_interleaved_f32(&mut flush);

        engine.trigger_event(
            &WorldEvent::FlashlightClicked {
                player_id: 1,
                on: true,
                x: 0.0,
                z: 0.0,
            },
            1,
        );
        let mut click_buf = vec![0.0f32; (sr as usize / 10) * 2];
        engine.render_interleaved_f32(&mut click_buf);
        assert_clean_bounded(&click_buf);
        let (cl, cr) = rms_lr(&click_buf);
        assert!(cl > 0.01 && cr > 0.01, "flashlight click too quiet: L={cl}, R={cr}");

        // Bacteria shriek.
        engine.trigger_event(
            &WorldEvent::EntityShriek {
                entity_id: 7,
                kind: EntityKind::Bacteria,
                x: 0.0,
                z: -4.0,
            },
            1,
        );
        let mut shriek_buf = vec![0.0f32; (sr as usize) * 2];
        engine.render_interleaved_f32(&mut shriek_buf);
        assert_clean_bounded(&shriek_buf);
        let (sl, sr_rms) = rms_lr(&shriek_buf);
        assert!(sl > 0.03 && sr_rms > 0.03, "Bacteria shriek too quiet: L={sl}, R={sr_rms}");
    }

    #[test]
    fn spatial_panning_is_measurably_louder_on_correct_channel() {
        let sr = 48_000;

        // Hard left sound (-X while listener at origin facing -Z, yaw = 0).
        let mut left_eng = AudioEngine::new(sr);
        left_eng.set_volumes(1.0, 0.0, 1.0);
        left_eng.update_listener(0.0, 0.0, 0.0, BiomeId::Level0Lobby, TileType::Floor, 100.0, 0.0, 1.0, 0.0, false, true);
        left_eng.trigger_event(
            &WorldEvent::EntityShriek {
                entity_id: 1,
                kind: EntityKind::Bacteria,
                x: -6.0,
                z: 0.0,
            },
            1,
        );
        let mut left_buf = vec![0.0f32; (sr as usize / 2) * 2];
        left_eng.render_interleaved_f32(&mut left_buf);
        assert_clean_bounded(&left_buf);
        let (ll, lr) = rms_lr(&left_buf);
        assert!(ll > lr * 3.0, "expected LEFT much louder than RIGHT: L={ll}, R={lr}");

        // Hard right sound (+X while listener facing -Z, yaw = 0).
        let mut right_eng = AudioEngine::new(sr);
        right_eng.set_volumes(1.0, 0.0, 1.0);
        right_eng.update_listener(0.0, 0.0, 0.0, BiomeId::Level0Lobby, TileType::Floor, 100.0, 0.0, 1.0, 0.0, false, true);
        right_eng.trigger_event(
            &WorldEvent::EntityShriek {
                entity_id: 2,
                kind: EntityKind::Bacteria,
                x: 6.0,
                z: 0.0,
            },
            1,
        );
        let mut right_buf = vec![0.0f32; (sr as usize / 2) * 2];
        right_eng.render_interleaved_f32(&mut right_buf);
        assert_clean_bounded(&right_buf);
        let (rl, rr) = rms_lr(&right_buf);
        assert!(rr > rl * 3.0, "expected RIGHT much louder than LEFT: L={rl}, R={rr}");
    }

    #[test]
    fn five_seconds_chaotic_simultaneous_sfx_stays_strictly_bounded_and_finite() {
        let sr = 48_000;
        let mut engine = AudioEngine::new(sr);
        engine.set_volumes(1.25, 1.0, 1.25);

        let block_frames = 480; // 10ms blocks
        let total_blocks = 500; // 5 seconds
        let mut block = vec![0.0f32; block_frames * 2];

        for b in 0..total_blocks {
            let biome = BiomeId::ALL[(b / 20) % BiomeId::ALL.len()];
            let tile = biome.spec().base_floor;
            let yaw = (b as f32) * 0.08;
            engine.update_listener(
                (b as f32) * 0.05,
                -(b as f32) * 0.03,
                yaw,
                biome,
                tile,
                15.0, // low sanity -> heartbeat + whisper + L94 warp
                1.0,  // max entity danger
                if b % 7 == 0 { 0.2 } else { 1.0 },
                6.2,  // sprinting footsteps
                false,
                true,
            );

            // Pile on overlapping chaotic horror events continuously!
            match b % 17 {
                0 => {
                    let ek = match (b / 17) % 6 {
                        0 => EntityKind::Bacteria,
                        1 => EntityKind::Smiler,
                        2 => EntityKind::Hound,
                        3 => EntityKind::Partygoer,
                        4 => EntityKind::SkinStealer,
                        _ => EntityKind::PlushDino,
                    };
                    engine.trigger_event(
                        &WorldEvent::EntityShriek {
                            entity_id: 1,
                            kind: ek,
                            x: (b as f32).sin() * 4.0,
                            z: -(b as f32).cos() * 4.0,
                        },
                        1,
                    );
                }
                2 => engine.trigger_event(
                    &WorldEvent::EntityShriek {
                        entity_id: 2,
                        kind: EntityKind::Smiler,
                        x: -3.0,
                        z: -2.0,
                    },
                    1,
                ),
                4 => engine.trigger_event(
                    &WorldEvent::PlayerDamaged {
                        player_id: 1,
                        downed: b % 2 == 0,
                        x: 0.0,
                        z: 0.0,
                    },
                    1,
                ),
                6 => engine.trigger_event(
                    &WorldEvent::ExitOpened {
                        sector_x: 0,
                        sector_z: 0,
                        x: 5.0,
                        z: -8.0,
                    },
                    1,
                ),
                8 => engine.trigger_event(
                    &WorldEvent::FuseActivated {
                        player_id: 1,
                        fuse_id: 9,
                        sector_x: 0,
                        sector_z: 0,
                        x: -2.0,
                        z: -3.0,
                    },
                    1,
                ),
                10 => engine.trigger_event(
                    &WorldEvent::PlayerRevived {
                        player_id: 1,
                        reviver_id: 2,
                        x: 0.0,
                        z: 0.0,
                    },
                    1,
                ),
                12 => engine.trigger_event(&WorldEvent::AlmondUsed { player_id: 1 }, 1),
                13 => engine.trigger_event(&WorldEvent::BatteryUsed { player_id: 1 }, 1),
                14 => engine.trigger_event(
                    &WorldEvent::FlareDropped {
                        player_id: 1,
                        x: 1.0,
                        z: -1.0,
                    },
                    1,
                ),
                15 => engine.trigger_event(
                    &WorldEvent::FlashlightClicked {
                        player_id: 1,
                        on: b % 2 == 0,
                        x: 0.0,
                        z: 0.0,
                    },
                    1,
                ),
                _ => engine.trigger_ui_click(),
            }

            engine.render_interleaved_f32(&mut block);
            assert_clean_bounded(&block);
        }
    }

    #[test]
    fn distant_cue_and_odd_slice_edge_cases() {
        let mut engine = AudioEngine::new(48_000);
        // Trigger odd-length slice safely without panic.
        let mut odd = [1.0f32; 7];
        engine.render_interleaved_f32(&mut odd);
        assert_clean_bounded(&odd);
        assert_eq!(odd[6], 0.0);

        // Verify distant cue spawner produces bounded reverberant audio.
        engine.set_volumes(1.0, 0.0, 1.0);
        engine.sfx.spawn_distant(ambience::DistantCue::MetalThud, 0.0, 0.0, 0.0);
        engine.sfx.spawn_distant(ambience::DistantCue::DistantScrape, 0.0, 0.0, 0.0);
        engine.sfx.spawn_distant(ambience::DistantCue::BallastPop, 0.0, 0.0, 0.0);
        let mut buf = vec![0.0f32; 48_000 * 2];
        engine.render_interleaved_f32(&mut buf);
        assert_clean_bounded(&buf);
        let (rl, rr) = rms_lr(&buf);
        assert!(rl > 0.002 && rr > 0.002, "distant cues too quiet: L={rl}, R={rr}");
    }

    #[test]
    fn all_25_levels_render_finite_bounded_nonzero_audio() {
        let sr = 48_000;
        let mut settle = vec![0.0f32; sr as usize * 2 * 3]; // 3s crossfade settle
        let mut sample = vec![0.0f32; sr as usize * 2 * 2]; // 2s measured window

        for &biome in &BiomeId::ALL {
            let mut engine = AudioEngine::new(sr);
            let spec = biome.spec();
            let profile = spec.audio_profile as usize;
            engine.update_listener(
                0.0,
                0.0,
                0.0,
                biome,
                spec.base_floor,
                100.0,
                0.0,
                1.0,
                0.0,
                false,
                true,
            );
            engine.render_interleaved_f32(&mut settle);
            assert_clean_bounded(&settle);
            assert!(
                engine.ambience.biome_weights()[profile] > 0.98,
                "biome {biome:?} (profile {profile}) did not settle: {}",
                engine.ambience.biome_weights()[profile]
            );

            engine.render_interleaved_f32(&mut sample);
            assert_clean_bounded(&sample);

            let (rl, rr) = rms_lr(&sample);
            let min_rms = match biome {
                // Intentionally near-anechoic / muted levels still maintain subtle non-zero energy.
                BiomeId::Level6LightsOut => 0.0005,
                BiomeId::LevelTheEnd => 0.003,
                _ => 0.004,
            };
            assert!(
                rl > min_rms && rr > min_rms,
                "level {biome:?} ({}) too quiet: L={rl}, R={rr} (min {min_rms})",
                spec.code
            );

            // Signature spectral spot-checks on iconic levels.
            if biome == BiomeId::Level3Electrical {
                let m50 = goertzel_mag(&sample, sr as f32, 50.0);
                let m100 = goertzel_mag(&sample, sr as f32, 100.0);
                assert!(m50 > 0.008 && m100 > 0.005, "L3 transformer hum weak: 50Hz={m50}, 100Hz={m100}");
            } else if biome == BiomeId::LevelTheEnd {
                let m_coil = goertzel_mag(&sample, sr as f32, 7860.0);
                assert!(m_coil > 0.003, "The End CRT coil whine weak at 7860Hz: {m_coil}");
            }
        }
    }

    #[test]
    fn level94_sanity_warps_organ_output_measurably() {
        let sr = 48_000;
        let mut sane = AudioEngine::new(sr);
        let mut stressed = AudioEngine::new(sr);
        let mut warm = vec![0.0f32; sr as usize * 2 * 2];
        let mut out_sane = vec![0.0f32; sr as usize * 2];
        let mut out_stressed = vec![0.0f32; sr as usize * 2];

        sane.update_listener(0.0, 0.0, 0.0, BiomeId::Level94Motion, TileType::Grass, 100.0, 0.0, 1.0, 0.0, false, true);
        stressed.update_listener(0.0, 0.0, 0.0, BiomeId::Level94Motion, TileType::Grass, 5.0, 0.0, 1.0, 0.0, false, true);
        sane.render_interleaved_f32(&mut warm);
        stressed.render_interleaved_f32(&mut warm);
        sane.render_interleaved_f32(&mut out_sane);
        stressed.render_interleaved_f32(&mut out_stressed);
        assert_clean_bounded(&out_sane);
        assert_clean_bounded(&out_stressed);

        let diff_energy: f64 = out_sane
            .iter()
            .zip(out_stressed.iter())
            .map(|(a, b)| {
                let d = (*a - *b) as f64;
                d * d
            })
            .sum::<f64>()
            / out_sane.len() as f64;
        assert!(
            diff_energy.sqrt() > 0.01,
            "expected Level 94 sanity warp to change output clearly, got diff rms {}",
            diff_energy.sqrt()
        );
    }

    #[test]
    fn all_11_footstep_surfaces_produce_distinct_bounded_sound() {
        let sr = 48_000;
        let tiles = [
            TileType::Floor,
            TileType::Wall,
            TileType::Pillar,
            TileType::ShallowWater,
            TileType::GrateFloor,
            TileType::WoodFloor,
            TileType::CeramicTile,
            TileType::Asphalt,
            TileType::Grass,
            TileType::RedCarpet,
            TileType::Linoleum,
        ];

        // Verify every TileType produces bounded non-silent footstep audio via AudioEngine.
        for &tile in &tiles {
            let mut engine = AudioEngine::new(sr);
            engine.set_volumes(1.0, 0.0, 1.0);
            engine.update_listener(0.0, 0.0, 0.0, BiomeId::Level0Lobby, tile, 100.0, 0.0, 1.0, 4.0, false, true);
            let mut buf = vec![0.0f32; sr as usize * 2];
            engine.render_interleaved_f32(&mut buf);
            assert_clean_bounded(&buf);
            let (rl, rr) = rms_lr(&buf);
            assert!(
                rl > 0.002 && rr > 0.002,
                "footstep too quiet for tile {tile:?}: L={rl}, R={rr}"
            );
        }

        // Verify all 10 unique surface SfxKinds produce pairwise-distinct waveforms.
        let unique_kinds = [
            SfxKind::FootstepCarpet,
            SfxKind::FootstepConcrete,
            SfxKind::FootstepGrate,
            SfxKind::FootstepWater,
            SfxKind::FootstepWood,
            SfxKind::FootstepCeramic,
            SfxKind::FootstepAsphalt,
            SfxKind::FootstepGrass,
            SfxKind::FootstepRedCarpet,
            SfxKind::FootstepLinoleum,
        ];
        let mut rendered: Vec<Vec<f32>> = Vec::with_capacity(unique_kinds.len());
        for &kind in &unique_kinds {
            let mut engine = AudioEngine::new(sr);
            engine.set_volumes(1.0, 0.0, 1.0);
            engine.sfx.spawn(kind, 1.0, None, (0.0, 0.0, 0.0));
            let mut buf = vec![0.0f32; (sr as usize / 2) * 2];
            engine.render_interleaved_f32(&mut buf);
            assert_clean_bounded(&buf);
            let (rl, rr) = rms_lr(&buf);
            assert!(rl > 0.01 && rr > 0.01, "surface {kind:?} too quiet: L={rl}, R={rr}");
            rendered.push(buf);
        }
        for i in 0..rendered.len() {
            for j in (i + 1)..rendered.len() {
                let diff_rms = (rendered[i]
                    .iter()
                    .zip(rendered[j].iter())
                    .map(|(a, b)| {
                        let d = (*a - *b) as f64;
                        d * d
                    })
                    .sum::<f64>()
                    / rendered[i].len() as f64)
                    .sqrt();
                assert!(
                    diff_rms > 0.005,
                    "surfaces {:?} and {:?} sound too similar (diff RMS {diff_rms})",
                    unique_kinds[i],
                    unique_kinds[j]
                );
            }
        }
    }

    #[test]
    fn all_6_entity_vocalizations_render_cleanly_and_distinctly() {
        let sr = 48_000;
        let entities = [
            EntityKind::Bacteria,
            EntityKind::Smiler,
            EntityKind::Hound,
            EntityKind::Partygoer,
            EntityKind::SkinStealer,
            EntityKind::PlushDino,
        ];
        let mut rendered: Vec<Vec<f32>> = Vec::with_capacity(entities.len());

        for &kind in &entities {
            let mut engine = AudioEngine::new(sr);
            engine.set_volumes(1.0, 0.0, 1.0);
            engine.update_listener(0.0, 0.0, 0.0, BiomeId::Level0Lobby, TileType::Floor, 100.0, 0.0, 1.0, 0.0, false, true);
            engine.trigger_event(
                &WorldEvent::EntityShriek {
                    entity_id: kind as u32 + 1,
                    kind,
                    x: 0.0,
                    z: -4.0,
                },
                1,
            );
            let mut buf = vec![0.0f32; sr as usize * 2 * 2]; // 2 seconds
            engine.render_interleaved_f32(&mut buf);
            assert_clean_bounded(&buf);
            let (rl, rr) = rms_lr(&buf);
            assert!(
                rl > 0.015 && rr > 0.015,
                "entity vocalization {kind:?} too quiet: L={rl}, R={rr}"
            );
            rendered.push(buf);
        }

        for i in 0..rendered.len() {
            for j in (i + 1)..rendered.len() {
                let diff_rms = (rendered[i]
                    .iter()
                    .zip(rendered[j].iter())
                    .map(|(a, b)| {
                        let d = (*a - *b) as f64;
                        d * d
                    })
                    .sum::<f64>()
                    / rendered[i].len() as f64)
                    .sqrt();
                assert!(
                    diff_rms > 0.02,
                    "entities {:?} and {:?} sound too similar (diff RMS {diff_rms})",
                    entities[i],
                    entities[j]
                );
            }
        }
    }

    #[test]
    fn locomotion_and_level_transition_sfx_render_clean_bounded_stereo() {
        let sr = 48_000;

        // 1. JumpEffort
        let mut jump_eng = AudioEngine::new(sr);
        jump_eng.set_volumes(1.0, 0.0, 1.0);
        jump_eng.trigger_jump();
        let mut jump_buf = vec![0.0f32; (sr as usize / 2) * 2];
        jump_eng.render_interleaved_f32(&mut jump_buf);
        assert_clean_bounded(&jump_buf);
        let (jl, jr) = rms_lr(&jump_buf);
        assert!(jl > 0.005 && jr > 0.005, "JumpEffort too quiet: L={jl}, R={jr}");

        // 2. CrouchRustle down & up
        for crouching in [true, false] {
            let mut c_eng = AudioEngine::new(sr);
            c_eng.set_volumes(1.0, 0.0, 1.0);
            c_eng.trigger_posture_change(crouching);
            let mut c_buf = vec![0.0f32; (sr as usize / 2) * 2];
            c_eng.render_interleaved_f32(&mut c_buf);
            assert_clean_bounded(&c_buf);
            let (cl, cr) = rms_lr(&c_buf);
            assert!(
                cl > 0.005 && cr > 0.005,
                "CrouchRustle(down={crouching}) too quiet: L={cl}, R={cr}"
            );
        }

        // 3. LandThud impact scaling + NaN/zero safety
        let mut soft_eng = AudioEngine::new(sr);
        soft_eng.set_volumes(1.0, 0.0, 1.0);
        soft_eng.trigger_land(TileType::Floor, 2.2);
        let mut soft_buf = vec![0.0f32; (sr as usize / 2) * 2];
        soft_eng.render_interleaved_f32(&mut soft_buf);
        assert_clean_bounded(&soft_buf);
        let (sl, sr_rms) = rms_lr(&soft_buf);

        let mut hard_eng = AudioEngine::new(sr);
        hard_eng.set_volumes(1.0, 0.0, 1.0);
        hard_eng.trigger_land(TileType::Floor, 9.5);
        let mut hard_buf = vec![0.0f32; (sr as usize / 2) * 2];
        hard_eng.render_interleaved_f32(&mut hard_buf);
        assert_clean_bounded(&hard_buf);
        let (hl, hr) = rms_lr(&hard_buf);
        assert!(
            hl > sl * 1.8 && hr > sr_rms * 1.8,
            "hard landing should be louder than soft landing: soft=({sl},{sr_rms}), hard=({hl},{hr})"
        );

        let mut noop_eng = AudioEngine::new(sr);
        noop_eng.set_volumes(1.0, 0.0, 1.0);
        noop_eng.trigger_land(TileType::Floor, f32::NAN);
        noop_eng.trigger_land(TileType::Floor, 0.0);
        let mut noop_buf = vec![0.0f32; 2048];
        noop_eng.render_interleaved_f32(&mut noop_buf);
        assert_clean_bounded(&noop_buf);
        assert_eq!(noop_eng.sfx.active_count(), 0);

        // 4. All 10 LandThud surfaces produce bounded, non-silent, pairwise-distinct audio.
        let mut surface_waveforms: Vec<Vec<f32>> = Vec::with_capacity(10);
        for surface in 0u8..10u8 {
            let mut s_eng = AudioEngine::new(sr);
            s_eng.set_volumes(1.0, 0.0, 1.0);
            s_eng.sfx.spawn(SfxKind::LandThud { surface }, 0.95, None, (0.0, 0.0, 0.0));
            let mut s_buf = vec![0.0f32; (sr as usize * 3 / 5) * 2];
            s_eng.render_interleaved_f32(&mut s_buf);
            assert_clean_bounded(&s_buf);
            let (l, r) = rms_lr(&s_buf);
            assert!(l > 0.01 && r > 0.01, "LandThud surface {surface} too quiet: L={l}, R={r}");
            surface_waveforms.push(s_buf);
        }
        for i in 0..surface_waveforms.len() {
            for j in (i + 1)..surface_waveforms.len() {
                let diff_rms = (surface_waveforms[i]
                    .iter()
                    .zip(surface_waveforms[j].iter())
                    .map(|(a, b)| {
                        let d = (*a - *b) as f64;
                        d * d
                    })
                    .sum::<f64>()
                    / surface_waveforms[i].len() as f64)
                    .sqrt();
                assert!(
                    diff_rms > 0.005,
                    "LandThud surfaces {i} and {j} sound too similar (diff RMS {diff_rms})"
                );
            }
        }

        // 5. LevelTransition produces rich bounded stereo audio and switches ambience target.
        let mut tr_eng = AudioEngine::new(sr);
        tr_eng.set_volumes(1.0, 0.0, 1.0);
        tr_eng.trigger_level_transition(BiomeId::Poolrooms);
        assert_eq!(tr_eng.biome, BiomeId::Poolrooms);
        let mut tr_buf = vec![0.0f32; sr as usize * 2 * 2]; // 2 seconds
        tr_eng.render_interleaved_f32(&mut tr_buf);
        assert_clean_bounded(&tr_buf);
        let (tl, tr_r) = rms_lr(&tr_buf);
        assert!(tl > 0.04 && tr_r > 0.04, "LevelTransition too quiet: L={tl}, R={tr_r}");
        // Check sub-drop energy across the glide band (118 Hz -> 31 Hz spends a short slice per 0.5 Hz bin).
        let sub_band: f32 = [36.0f32, 42.0, 48.0, 56.0, 64.0]
            .into_iter()
            .map(|hz| goertzel_mag(&tr_buf, sr as f32, hz))
            .sum();
        assert!(
            sub_band > 0.025,
            "LevelTransition sub-drop band (36-64Hz) too weak: {sub_band}"
        );
    }
}
