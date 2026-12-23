//! Continuous signature liminal ambience for all 25 canonical Backrooms levels,
//! smooth crossfading, dynamic sanity/horror layer, and periodic distant atmospheric cues.
//!
//! 100% safe Rust, zero heap allocations inside [`AmbienceEngine::next_frame`].

use crate::dsp::{
    advance_phase, flush_denormal, pulse01, sanitize, saw01, sine01, smoothing_coeff, tri01,
    NoiseGen, OnePoleHp, OnePoleLp, Svf,
};
use backrooms_core::levels::LEVEL_COUNT;
use backrooms_core::world::BiomeId;
use std::f32::consts::FRAC_PI_4;

pub const AUDIO_PROFILE_COUNT: usize = LEVEL_COUNT; // 25 canonical profiles (0..=24)

/// Distant environmental one-shot cues fired randomly every 12-28 seconds during active play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistantCue {
    MetalThud,
    DistantScrape,
    BallastPop,
}

/// Output frame from the ambience synthesizer, split into dry stereo + reverb send stereo.
#[derive(Clone, Copy, Debug, Default)]
pub struct AmbienceFrame {
    pub dry_l: f32,
    pub dry_r: f32,
    pub rev_l: f32,
    pub rev_r: f32,
    pub distant_cue: Option<DistantCue>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MicroFxKind {
    WaterDrip,
    ArcZap,
    RainTap,
    VinylPop,
    ClockTick { is_tock: bool },
    PhantomScrape,
    InsectClick,
    SchoolBell,
    GlassKnock,
    HearthPop,
    PageTurn,
    BalloonSqueak,
}

/// Lightweight pre-allocated transient voice for level-specific micro-events.
#[derive(Clone, Copy)]
struct MicroFx {
    active: bool,
    kind: MicroFxKind,
    age: f32,
    dur: f32,
    p1: f32,
    p2: f32,
    f0: f32,
    f1: f32,
    pan_l: f32,
    pan_r: f32,
    gain: f32,
    rev_send: f32,
    svf: Svf,
}

impl MicroFx {
    fn inactive(sr: f32) -> Self {
        Self {
            active: false,
            kind: MicroFxKind::WaterDrip,
            age: 0.0,
            dur: 0.05,
            p1: 0.0,
            p2: 0.0,
            f0: 1000.0,
            f1: 2000.0,
            pan_l: 0.707,
            pan_r: 0.707,
            gain: 0.0,
            rev_send: 0.3,
            svf: Svf::new(1200.0, 2.5, sr),
        }
    }
}

#[inline]
fn pan_lr(pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * FRAC_PI_4;
    (angle.cos(), angle.sin())
}

// Morse SOS: dot=0.09, dash=0.27, intra-gap=0.09, letter-gap=0.27, cycle-gap=2.6
const MORSE_SOS: &[(bool, f32)] = &[
    (true, 0.09), (false, 0.09), (true, 0.09), (false, 0.09), (true, 0.09), (false, 0.27),
    (true, 0.27), (false, 0.09), (true, 0.27), (false, 0.09), (true, 0.27), (false, 0.27),
    (true, 0.09), (false, 0.09), (true, 0.09), (false, 0.09), (true, 0.09), (false, 2.60),
];

// Level 18 (Memories): wistful nostalgic music-box lullaby arpeggio (Hz).
const L18_NOTES: [f32; 12] = [
    783.99, 659.25, 523.25, 587.33, 659.25, 440.00, 523.25, 493.88, 659.25, 523.25, 392.00, 523.25,
];

// Level 94 (Motion): bright surreal toy-organ melody (Hz) + sanity-warped target ratios.
const L94_NOTES: [f32; 8] = [
    349.23, 440.00, 523.25, 659.25, 587.33, 523.25, 392.00, 523.25,
];
const L94_WARP: [f32; 8] = [
    1.0, 0.94387, 1.0, 0.94387, 0.94387, 1.0, 0.94387, 1.0293, // eerie flattened/tritone bends
];

// Level 188 (Courtyard): distant eerie 3/4 waltz motif (Hz).
const L188_WALTZ: [f32; 9] = [
    329.63, 493.88, 493.88, 392.00, 493.88, 493.88, 349.23, 440.00, 440.00,
];

// Level Fun (=)): uncanny detuned birthday calliope tune (Hz).
const LFUN_NOTES: [f32; 12] = [
    261.63, 261.63, 293.66, 261.63, 349.23, 329.63, 261.63, 261.63, 293.66, 261.63, 392.00, 349.23,
];

// Level 3999 (Neon Arcade): uplifting retro 1980s synthwave arpeggio chords (Am - F - C - G).
const L3999_CHORDS: [[f32; 4]; 4] = [
    [220.00, 261.63, 329.63, 440.00], // Am
    [174.61, 220.00, 261.63, 349.23], // F
    [261.63, 329.63, 392.00, 523.25], // C
    [196.00, 246.94, 293.66, 392.00], // G
];

pub struct AmbienceEngine {
    sample_rate: f32,
    inv_sr: f32,
    noise: NoiseGen,

    // Smooth weights across all 25 canonical audio profiles (0..=24).
    weights: [f32; AUDIO_PROFILE_COUNT],
    target_biome: usize,
    weight_alpha: f32,

    // Smoothed modulation parameters.
    flicker: f32,
    sanity: f32,
    entity_danger: f32,
    active_mix: f32,
    param_alpha: f32,
    active_alpha: f32,

    // Fixed micro-event pool (zero allocations).
    micro: [MicroFx; 6],

    // 0: Level 0 Lobby — 60/120/180 Hz fluorescent hum + ballast buzz.
    l0_p60_l: f32,
    l0_p60_r: f32,
    l0_p120_l: f32,
    l0_p120_r: f32,
    l0_p180: f32,
    l0_buzz_bp1: Svf,
    l0_buzz_bp2: Svf,
    l0_room_lp: OnePoleLp,

    // 1: Level 1 Habitable — concrete ventilation rumble + ducts + drips.
    l1_sub1: f32,
    l1_sub2: f32,
    l1_lfo1: f32,
    l1_lfo2: f32,
    l1_rumble_lp: OnePoleLp,
    l1_duct1: Svf,
    l1_duct2: Svf,
    l1_drip_timer: f32,

    // 2: Level 2 Pipe Dreams — steam hiss + boiler throb.
    l2_throb_lfo: f32,
    l2_drone1: f32,
    l2_drone2: f32,
    l2_steam_lfo: f32,
    l2_steam_bp_l: Svf,
    l2_steam_bp_r: Svf,
    l2_drone_lp: OnePoleLp,

    // 3: Level 37 Poolrooms — airy cathedral aqua drone + lapping ripples.
    p_pad1_l: f32,
    p_pad1_r: f32,
    p_pad2: f32,
    p_pad3: f32,
    p_ripple_lfo_l: f32,
    p_ripple_lfo_r: f32,
    p_ripple_l: Svf,
    p_ripple_r: Svf,
    p_air_hp: OnePoleHp,
    p_air_lp: OnePoleLp,

    // 4: Level 3 Electrical — 50/100/150 Hz transformer drone + arc zap crackles.
    e_p50_l: f32,
    e_p50_r: f32,
    e_p100_l: f32,
    e_p100_r: f32,
    e_p150: f32,
    e_rumble_lp: OnePoleLp,
    e_arc_timer: f32,

    // 5: Level 4 Office — soft HVAC + rain on window panes.
    l4_hvac_lp: OnePoleLp,
    l4_rain_bp_l: Svf,
    l4_rain_bp_r: Svf,
    l4_tap_timer: f32,
    l4_hum_p: f32,

    // 6: Level 5 Terror Hotel — vintage 1930s muffled jazz chord + antique clock.
    l5_p1: f32,
    l5_p2: f32,
    l5_p3: f32,
    l5_p4: f32,
    l5_wow_lfo: f32,
    l5_radio_hp: OnePoleHp,
    l5_radio_lp: OnePoleLp,
    l5_clock_timer: f32,
    l5_clock_tock: bool,
    l5_vinyl_timer: f32,

    // 7: Level 6 Lights Out — near-anechoic dark + nervous breathing + phantom scrapes.
    l6_sub_p: f32,
    l6_breath_lfo: f32,
    l6_breath_bp: Svf,
    l6_sub_lp: OnePoleLp,
    l6_scrape_timer: f32,

    // 8: Level 7 Thalassophobia — deep ocean surf waves + subterranean hull groan.
    l7_swell_lfo1: f32,
    l7_swell_lfo2: f32,
    l7_surf_l: Svf,
    l7_surf_r: Svf,
    l7_groan_p: f32,
    l7_groan_mod: f32,
    l7_groan_cycle: f32,
    l7_sub_lp: OnePoleLp,

    // 9: Level 8 Caves — deep rock rumble + long-tail stone drips + insectoid clicking.
    l8_sub1: f32,
    l8_sub2: f32,
    l8_rumble_lp: OnePoleLp,
    l8_drip_timer: f32,
    l8_click_timer: f32,

    // 10: Level 9 Suburbs — midnight wind + crickets cutting silent + distant thump.
    l9_wind_lfo: f32,
    l9_wind_bp_l: Svf,
    l9_wind_bp_r: Svf,
    l9_crick_car: f32,
    l9_crick_syl: f32,
    l9_crick_gate: f32,
    l9_silence_timer: f32,
    l9_crickets_muted: bool,
    l9_thump_timer: f32,
    l9_thump_env: f32,
    l9_thump_p: f32,

    // 11: Level 10 Wheatfield — rustling grain wind + overcast rain + distant thunder.
    l10_gust_lfo_l: f32,
    l10_gust_lfo_r: f32,
    l10_grain_l: Svf,
    l10_grain_r: Svf,
    l10_rain_hp: OnePoleHp,
    l10_thunder_timer: f32,
    l10_thunder_env: f32,
    l10_thunder_lp: OnePoleLp,

    // 12: Level 11 Endless City — urban canyon wind + muted siren + crosswalk hum.
    l11_gust_lfo: f32,
    l11_wind_bp1: Svf,
    l11_wind_bp2: Svf,
    l11_siren_p: f32,
    l11_siren_lfo: f32,
    l11_cross_p: f32,
    l11_cross_timer: f32,

    // 13: Level 14 Paradise — waterfall wash + alluring harmonic siren choir pad.
    l14_fall_hp: OnePoleHp,
    l14_fall_lp: OnePoleLp,
    l14_c1: f32,
    l14_c2: f32,
    l14_c3: f32,
    l14_c4: f32,
    l14_vowel_lfo: f32,
    l14_form1: Svf,
    l14_form2: Svf,

    // 14: Level 18 Memories — slow nostalgic music-box lullaby arpeggio.
    l18_note_idx: usize,
    l18_note_timer: f32,
    l18_age: f32,
    l18_freq: f32,
    l18_p1: f32,
    l18_p2: f32,
    l18_air_lp: OnePoleLp,

    // 15: Level 52 School Halls — quiet wax-hallway hum + distant school bell chime.
    l52_p60: f32,
    l52_p120: f32,
    l52_air_lp: OnePoleLp,
    l52_bell_timer: f32,

    // 16: Level 69 Road Trip — muffled engine idle + highway wind + faint radio whisper.
    l69_eng_p: f32,
    l69_eng_lfo: f32,
    l69_eng_lp: OnePoleLp,
    l69_wind_bp_l: Svf,
    l69_wind_bp_r: Svf,
    l69_wind_lfo: f32,
    l69_radio_bp: Svf,
    l69_radio_whistle: f32,
    l69_radio_lfo: f32,

    // 17: Level 94 Motion — cheerful surreal looping organ/chime (warps on low sanity!).
    l94_note_idx: usize,
    l94_note_timer: f32,
    l94_age: f32,
    l94_p1: f32,
    l94_p2: f32,
    l94_p3: f32,
    l94_trem_lfo: f32,
    l94_wow_lfo: f32,

    // 18: Level 97 Lighthouse — saltwater surf + distant foghorn + SOS Morse code.
    l97_surf_lfo: f32,
    l97_surf_bp: Svf,
    l97_horn_lfo: f32,
    l97_horn_p1: f32,
    l97_horn_p2: f32,
    l97_horn_lp: OnePoleLp,
    l97_morse_idx: usize,
    l97_morse_timer: f32,
    l97_morse_p: f32,

    // 19: Level 188 Courtyard — frigid dry AC whistle + glass knocks + warped waltz.
    l188_whistle_lfo: f32,
    l188_ac_bp1: Svf,
    l188_ac_bp2: Svf,
    l188_knock_timer: f32,
    l188_waltz_idx: usize,
    l188_waltz_timer: f32,
    l188_waltz_age: f32,
    l188_wp1: f32,
    l188_wp2: f32,

    // 20: Level 906 Cygnus Archive — hearth crackle + astral chime pad + page turns.
    l906_p1: f32,
    l906_p2: f32,
    l906_p3: f32,
    l906_p4: f32,
    l906_p5: f32,
    l906_hearth_lp: OnePoleLp,
    l906_pop_timer: f32,
    l906_page_timer: f32,

    // 21: Level Fun (=)) — warped detuned birthday calliope + rubber balloon squeak.
    lfun_idx: usize,
    lfun_timer: f32,
    lfun_age: f32,
    lfun_p1: f32,
    lfun_p2: f32,
    lfun_p3: f32,
    lfun_warble: f32,
    lfun_lp: OnePoleLp,
    lfun_squeak_timer: f32,

    // 22: Level ! (Run For Your Life!) — crimson hospital siren + racing panic sub-bass.
    lrun_siren_lfo: f32,
    lrun_siren_p: f32,
    lrun_siren_bp: Svf,
    lrun_bass_lfo: f32,
    lrun_bass_p: f32,
    lrun_rush_bp: Svf,

    // 23: The End (601) — eerie -6 dB silence + harsh CRT terminal fan/coil whine.
    lend_fan_lp: OnePoleLp,
    lend_fan_lfo: f32,
    lend_psu_120: f32,
    lend_coil_a: f32,
    lend_coil_b: f32,
    lend_coil_c: f32,
    lend_room_lp: OnePoleLp,

    // 24: Level 3999 (Neon Arcade) — uplifting 1980s synth arpeggio + arcade cabinet hum.
    l3999_step_timer: f32,
    l3999_step: usize,
    l3999_arp_age: f32,
    l3999_arp_p: f32,
    l3999_pad1: f32,
    l3999_pad2: f32,
    l3999_pad3: f32,
    l3999_bass: f32,
    l3999_pad_lp: OnePoleLp,

    // Sanity & horror layer: pulsing heartbeat + eerie whisper texture.
    hb_timer: f32,
    hb_dub_pending: bool,
    hb_dub_timer: f32,
    hb_env1: f32,
    hb_env2: f32,
    hb_p1: f32,
    hb_p2: f32,
    whisper_lfo1: f32,
    whisper_lfo2: f32,
    whisper_bp_l: Svf,
    whisper_bp_r: Svf,
    whisper_mod_lfo: f32,

    // Distant atmospheric one-shot timer (12..28 seconds).
    distant_timer: f32,
    ctrl_counter: u32,
}

impl AmbienceEngine {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate.clamp(8000, 192000)) as f32;
        let mut noise = NoiseGen::new(0xB4C8_1200_7A11_C0DE);
        let mut weights = [0.0f32; AUDIO_PROFILE_COUNT];
        weights[0] = 1.0;

        let init_drip = noise.range_f32(1.4, 3.8);
        let init_distant = noise.range_f32(12.0, 28.0);

        Self {
            sample_rate: sr,
            inv_sr: 1.0 / sr,
            noise,
            weights,
            target_biome: BiomeId::Level0Lobby.spec().audio_profile as usize,
            // ~0.55s exponential time constant -> silky ~1.5s boundary crossfade.
            weight_alpha: smoothing_coeff(0.55, sr),

            flicker: 1.0,
            sanity: 100.0,
            entity_danger: 0.0,
            active_mix: 1.0,
            param_alpha: smoothing_coeff(0.08, sr),
            active_alpha: smoothing_coeff(0.25, sr),

            micro: std::array::from_fn(|_| MicroFx::inactive(sr)),

            // 0: Level 0 Lobby
            l0_p60_l: 0.0,
            l0_p60_r: 0.03,
            l0_p120_l: 0.0,
            l0_p120_r: 0.04,
            l0_p180: 0.0,
            l0_buzz_bp1: Svf::new(1180.0, 5.2, sr),
            l0_buzz_bp2: Svf::new(2420.0, 6.0, sr),
            l0_room_lp: OnePoleLp::new(430.0, sr),

            // 1: Level 1 Habitable
            l1_sub1: 0.0,
            l1_sub2: 0.31,
            l1_lfo1: 0.0,
            l1_lfo2: 0.44,
            l1_rumble_lp: OnePoleLp::new(115.0, sr),
            l1_duct1: Svf::new(185.0, 6.8, sr),
            l1_duct2: Svf::new(430.0, 8.2, sr),
            l1_drip_timer: init_drip,

            // 2: Level 2 Pipe Dreams
            l2_throb_lfo: 0.0,
            l2_drone1: 0.0,
            l2_drone2: 0.27,
            l2_steam_lfo: 0.13,
            l2_steam_bp_l: Svf::new(2950.0, 2.2, sr),
            l2_steam_bp_r: Svf::new(3450.0, 2.5, sr),
            l2_drone_lp: OnePoleLp::new(270.0, sr),

            // 3: Level 37 Poolrooms
            p_pad1_l: 0.0,
            p_pad1_r: 0.19,
            p_pad2: 0.37,
            p_pad3: 0.61,
            p_ripple_lfo_l: 0.0,
            p_ripple_lfo_r: 0.52,
            p_ripple_l: Svf::new(420.0, 3.0, sr),
            p_ripple_r: Svf::new(560.0, 3.0, sr),
            p_air_hp: OnePoleHp::new(820.0, sr),
            p_air_lp: OnePoleLp::new(3600.0, sr),

            // 4: Level 3 Electrical
            e_p50_l: 0.0,
            e_p50_r: 0.05,
            e_p100_l: 0.0,
            e_p100_r: 0.07,
            e_p150: 0.0,
            e_rumble_lp: OnePoleLp::new(160.0, sr),
            e_arc_timer: 0.45,

            // 5: Level 4 Office
            l4_hvac_lp: OnePoleLp::new(520.0, sr),
            l4_rain_bp_l: Svf::new(1750.0, 1.3, sr),
            l4_rain_bp_r: Svf::new(2450.0, 1.5, sr),
            l4_tap_timer: 0.09,
            l4_hum_p: 0.0,

            // 6: Level 5 Terror Hotel
            l5_p1: 0.0,
            l5_p2: 0.17,
            l5_p3: 0.33,
            l5_p4: 0.51,
            l5_wow_lfo: 0.0,
            l5_radio_hp: OnePoleHp::new(240.0, sr),
            l5_radio_lp: OnePoleLp::new(1650.0, sr),
            l5_clock_timer: 0.35,
            l5_clock_tock: false,
            l5_vinyl_timer: 0.22,

            // 7: Level 6 Lights Out
            l6_sub_p: 0.0,
            l6_breath_lfo: 0.0,
            l6_breath_bp: Svf::new(720.0, 2.2, sr),
            l6_sub_lp: OnePoleLp::new(85.0, sr),
            l6_scrape_timer: 0.85,

            // 8: Level 7 Thalassophobia
            l7_swell_lfo1: 0.15,
            l7_swell_lfo2: 0.62,
            l7_surf_l: Svf::new(420.0, 0.9, sr),
            l7_surf_r: Svf::new(510.0, 0.9, sr),
            l7_groan_p: 0.0,
            l7_groan_mod: 0.0,
            l7_groan_cycle: 0.2,
            l7_sub_lp: OnePoleLp::new(110.0, sr),

            // 9: Level 8 Caves
            l8_sub1: 0.0,
            l8_sub2: 0.41,
            l8_rumble_lp: OnePoleLp::new(95.0, sr),
            l8_drip_timer: 0.40,
            l8_click_timer: 0.95,

            // 10: Level 9 Suburbs
            l9_wind_lfo: 0.0,
            l9_wind_bp_l: Svf::new(360.0, 2.4, sr),
            l9_wind_bp_r: Svf::new(480.0, 2.6, sr),
            l9_crick_car: 0.0,
            l9_crick_syl: 0.0,
            l9_crick_gate: 0.0,
            l9_silence_timer: 4.5,
            l9_crickets_muted: false,
            l9_thump_timer: 0.7,
            l9_thump_env: 0.0,
            l9_thump_p: 0.0,

            // 11: Level 10 Wheatfield
            l10_gust_lfo_l: 0.0,
            l10_gust_lfo_r: 0.38,
            l10_grain_l: Svf::new(1850.0, 1.4, sr),
            l10_grain_r: Svf::new(2350.0, 1.5, sr),
            l10_rain_hp: OnePoleHp::new(1200.0, sr),
            l10_thunder_timer: 1.6,
            l10_thunder_env: 0.0,
            l10_thunder_lp: OnePoleLp::new(140.0, sr),

            // 12: Level 11 Endless City
            l11_gust_lfo: 0.1,
            l11_wind_bp1: Svf::new(290.0, 4.8, sr),
            l11_wind_bp2: Svf::new(530.0, 5.4, sr),
            l11_siren_p: 0.0,
            l11_siren_lfo: 0.25,
            l11_cross_p: 0.0,
            l11_cross_timer: 0.4,

            // 13: Level 14 Paradise
            l14_fall_hp: OnePoleHp::new(260.0, sr),
            l14_fall_lp: OnePoleLp::new(4200.0, sr),
            l14_c1: 0.0,
            l14_c2: 0.13,
            l14_c3: 0.27,
            l14_c4: 0.49,
            l14_vowel_lfo: 0.0,
            l14_form1: Svf::new(620.0, 3.8, sr),
            l14_form2: Svf::new(1180.0, 4.2, sr),

            // 14: Level 18 Memories
            l18_note_idx: 0,
            l18_note_timer: 0.12,
            l18_age: 10.0,
            l18_freq: L18_NOTES[0],
            l18_p1: 0.0,
            l18_p2: 0.0,
            l18_air_lp: OnePoleLp::new(900.0, sr),

            // 15: Level 52 School Halls
            l52_p60: 0.0,
            l52_p120: 0.0,
            l52_air_lp: OnePoleLp::new(460.0, sr),
            l52_bell_timer: 0.65,

            // 16: Level 69 Road Trip
            l69_eng_p: 0.0,
            l69_eng_lfo: 0.0,
            l69_eng_lp: OnePoleLp::new(165.0, sr),
            l69_wind_bp_l: Svf::new(540.0, 1.4, sr),
            l69_wind_bp_r: Svf::new(720.0, 1.6, sr),
            l69_wind_lfo: 0.2,
            l69_radio_bp: Svf::new(1180.0, 3.2, sr),
            l69_radio_whistle: 0.0,
            l69_radio_lfo: 0.0,

            // 17: Level 94 Motion
            l94_note_idx: 0,
            l94_note_timer: 0.08,
            l94_age: 0.0,
            l94_p1: 0.0,
            l94_p2: 0.0,
            l94_p3: 0.0,
            l94_trem_lfo: 0.0,
            l94_wow_lfo: 0.0,

            // 18: Level 97 Lighthouse
            l97_surf_lfo: 0.0,
            l97_surf_bp: Svf::new(480.0, 0.9, sr),
            l97_horn_lfo: 0.05,
            l97_horn_p1: 0.0,
            l97_horn_p2: 0.2,
            l97_horn_lp: OnePoleLp::new(260.0, sr),
            l97_morse_idx: 0,
            l97_morse_timer: MORSE_SOS[0].1,
            l97_morse_p: 0.0,

            // 19: Level 188 Courtyard
            l188_whistle_lfo: 0.0,
            l188_ac_bp1: Svf::new(690.0, 8.0, sr),
            l188_ac_bp2: Svf::new(1380.0, 9.0, sr),
            l188_knock_timer: 0.9,
            l188_waltz_idx: 0,
            l188_waltz_timer: 0.12,
            l188_waltz_age: 0.0,
            l188_wp1: 0.0,
            l188_wp2: 0.0,

            // 20: Level 906 Cygnus Archive
            l906_p1: 0.0,
            l906_p2: 0.19,
            l906_p3: 0.37,
            l906_p4: 0.59,
            l906_p5: 0.77,
            l906_hearth_lp: OnePoleLp::new(280.0, sr),
            l906_pop_timer: 0.28,
            l906_page_timer: 1.4,

            // 21: Level Fun (=))
            lfun_idx: 0,
            lfun_timer: 0.08,
            lfun_age: 0.0,
            lfun_p1: 0.0,
            lfun_p2: 0.0,
            lfun_p3: 0.0,
            lfun_warble: 0.0,
            lfun_lp: OnePoleLp::new(1900.0, sr),
            lfun_squeak_timer: 0.85,

            // 22: Level ! (Run For Your Life!)
            lrun_siren_lfo: 0.0,
            lrun_siren_p: 0.0,
            lrun_siren_bp: Svf::new(920.0, 2.2, sr),
            lrun_bass_lfo: 0.0,
            lrun_bass_p: 0.0,
            lrun_rush_bp: Svf::new(620.0, 1.8, sr),

            // 23: The End (601)
            lend_fan_lp: OnePoleLp::new(580.0, sr),
            lend_fan_lfo: 0.0,
            lend_psu_120: 0.0,
            lend_coil_a: 0.0,
            lend_coil_b: 0.0,
            lend_coil_c: 0.0,
            lend_room_lp: OnePoleLp::new(240.0, sr),

            // 24: Level 3999 (Neon Arcade)
            l3999_step_timer: 0.05,
            l3999_step: 0,
            l3999_arp_age: 0.0,
            l3999_arp_p: 0.0,
            l3999_pad1: 0.0,
            l3999_pad2: 0.17,
            l3999_pad3: 0.31,
            l3999_bass: 0.0,
            l3999_pad_lp: OnePoleLp::new(1350.0, sr),

            hb_timer: 0.3,
            hb_dub_pending: false,
            hb_dub_timer: 0.0,
            hb_env1: 0.0,
            hb_env2: 0.0,
            hb_p1: 0.0,
            hb_p2: 0.0,
            whisper_lfo1: 0.0,
            whisper_lfo2: 0.33,
            whisper_bp_l: Svf::new(1250.0, 4.8, sr),
            whisper_bp_r: Svf::new(1950.0, 5.2, sr),
            whisper_mod_lfo: 0.12,

            distant_timer: init_distant,
            ctrl_counter: 0,
        }
    }

    #[inline]
    pub fn biome_weights(&self) -> &[f32; AUDIO_PROFILE_COUNT] {
        &self.weights
    }

    #[inline]
    pub fn set_biome(&mut self, biome: BiomeId) {
        let profile = biome.spec().audio_profile as usize;
        self.target_biome = profile.min(AUDIO_PROFILE_COUNT - 1);
    }

    fn spawn_micro_fx(
        micro: &mut [MicroFx; 6],
        sr: f32,
        kind: MicroFxKind,
        dur: f32,
        f0: f32,
        f1: f32,
        pan: f32,
        gain: f32,
        rev_send: f32,
    ) {
        let mut slot = 0usize;
        let mut oldest_prog = -1.0f32;
        for (idx, fx) in micro.iter().enumerate() {
            if !fx.active {
                slot = idx;
                break;
            }
            let prog = fx.age / fx.dur.max(0.005);
            if prog > oldest_prog {
                oldest_prog = prog;
                slot = idx;
            }
        }
        let (pan_l, pan_r) = pan_lr(pan);
        let mut fx = MicroFx::inactive(sr);
        fx.active = true;
        fx.kind = kind;
        fx.dur = dur.max(0.008);
        fx.f0 = f0;
        fx.f1 = f1;
        fx.pan_l = pan_l;
        fx.pan_r = pan_r;
        fx.gain = gain;
        fx.rev_send = rev_send;
        match kind {
            MicroFxKind::ArcZap => fx.svf.set_params(f0, 3.0, sr),
            MicroFxKind::RainTap => fx.svf.set_params(f0, 5.5, sr),
            MicroFxKind::VinylPop => fx.svf.set_params(f0, 3.2, sr),
            MicroFxKind::ClockTick { .. } => fx.svf.set_params(f0, 4.5, sr),
            MicroFxKind::PhantomScrape => fx.svf.set_params(f0, 4.8, sr),
            MicroFxKind::InsectClick => fx.svf.set_params(f0, 6.2, sr),
            MicroFxKind::SchoolBell => fx.svf.set_params(2100.0, 2.2, sr),
            MicroFxKind::GlassKnock => fx.svf.set_params(f0, 2.5, sr),
            MicroFxKind::HearthPop => fx.svf.set_params(f0, 3.8, sr),
            MicroFxKind::PageTurn => fx.svf.set_params(f0, 2.0, sr),
            MicroFxKind::BalloonSqueak => fx.svf.set_params(2600.0, 3.5, sr),
            MicroFxKind::WaterDrip => {}
        }
        micro[slot] = fx;
    }

    /// Generate one stereo ambience frame with smooth 25-level crossfading, horror layers,
    /// and optional distant atmospheric cue trigger.
    #[inline]
    pub fn next_frame(
        &mut self,
        target_sanity: f32,
        target_danger: f32,
        target_flicker: f32,
        active_playing: bool,
    ) -> AmbienceFrame {
        let inv_sr = self.inv_sr;
        let sr = self.sample_rate;
        let wa = self.weight_alpha;
        for i in 0..AUDIO_PROFILE_COUNT {
            let tgt = if i == self.target_biome { 1.0 } else { 0.0 };
            self.weights[i] = flush_denormal(self.weights[i] + wa * (tgt - self.weights[i]));
        }

        let pa = self.param_alpha;
        self.sanity += pa * (sanitize(target_sanity).clamp(0.0, 100.0) - self.sanity);
        self.entity_danger +=
            pa * (sanitize(target_danger).clamp(0.0, 1.0) - self.entity_danger);
        self.flicker += pa * (sanitize(target_flicker).clamp(0.0, 2.0) - self.flicker);

        let tgt_act = if active_playing { 1.0 } else { 0.62 };
        self.active_mix += self.active_alpha * (tgt_act - self.active_mix);

        let sanity_stress = ((60.0 - self.sanity) / 60.0).clamp(0.0, 1.0);
        let update_ctrl = (self.ctrl_counter & 31) == 0;
        self.ctrl_counter = self.ctrl_counter.wrapping_add(1);

        let pink = self.noise.pink();
        let brown = self.noise.brown();
        let white = self.noise.white();

        let mut dry_l = 0.0;
        let mut dry_r = 0.0;
        let mut rev_l = 0.0;
        let mut rev_r = 0.0;

        // ---------------------------------------------------------------------
        // 0. Level 0 Lobby: 60/120/180 Hz fluorescent ballast hum + buzzing noise
        // ---------------------------------------------------------------------
        let w0 = self.weights[0];
        if w0 > 0.0004 {
            let flick = self.flicker.clamp(0.0, 1.5);
            let hum_sag = 0.72 + 0.28 * flick.min(1.0);
            let pitch_drift = 1.0 - (1.0 - flick.min(1.0)) * 0.012;

            let p60_l = advance_phase(&mut self.l0_p60_l, 60.0 * pitch_drift, inv_sr);
            let p60_r = advance_phase(&mut self.l0_p60_r, 60.11 * pitch_drift, inv_sr);
            let p120_l = advance_phase(&mut self.l0_p120_l, 120.0 * pitch_drift, inv_sr);
            let p120_r = advance_phase(&mut self.l0_p120_r, 120.17 * pitch_drift, inv_sr);
            let p180 = advance_phase(&mut self.l0_p180, 180.0 * pitch_drift, inv_sr);

            let s180 = sine01(p180);
            let s240_l = sine01((p120_l * 2.0).fract());
            let s240_r = sine01((p120_r * 2.0).fract());
            let s300 = sine01((p60_l * 5.0).fract());

            let hum_l = (sine01(p60_l) * 0.34
                + sine01(p120_l) * 0.24
                + s180 * 0.14
                + s240_l * 0.045
                + s300 * 0.025)
                * hum_sag;
            let hum_r = (sine01(p60_r) * 0.34
                + sine01(p120_r) * 0.24
                + s180 * 0.14
                + s240_r * 0.045
                + s300 * 0.025)
                * hum_sag;

            let rect120 = sine01(p120_l).abs();
            let buzz_mod =
                (0.35 + 0.65 * rect120) * (0.45 + 0.85 * (1.0 - flick * 0.45).clamp(0.15, 1.35));
            let buzz1 = self.l0_buzz_bp1.process_bp(white * 0.65 + pink * 0.35);
            let buzz2 = self.l0_buzz_bp2.process_bp(white);
            let room = self.l0_room_lp.process(pink) * 0.11;

            let l0_l = (hum_l * 0.24 + (buzz1 * 0.11 + buzz2 * 0.045) * buzz_mod + room) * w0;
            let l0_r = (hum_r * 0.24 + (buzz1 * 0.095 + buzz2 * 0.055) * buzz_mod + room) * w0;
            dry_l += l0_l;
            dry_r += l0_r;
            rev_l += l0_l * 0.30;
            rev_r += l0_r * 0.30;
        }

        // ---------------------------------------------------------------------
        // 1. Level 1 Habitable: concrete ventilation rumble + metallic duct + drips
        // ---------------------------------------------------------------------
        let w1 = self.weights[1];
        if w1 > 0.0004 {
            let s1 = sine01(advance_phase(&mut self.l1_sub1, 38.0, inv_sr));
            let s2 = sine01(advance_phase(&mut self.l1_sub2, 41.3, inv_sr));
            let sub_rumble = s1 * 0.14 + s2 * 0.10 + self.l1_rumble_lp.process(brown) * 0.36;

            let lfo1 = sine01(advance_phase(&mut self.l1_lfo1, 0.073, inv_sr));
            let lfo2 = sine01(advance_phase(&mut self.l1_lfo2, 0.113, inv_sr));
            if update_ctrl {
                self.l1_duct1.set_params(185.0 + lfo1 * 38.0, 6.8, sr);
                self.l1_duct2.set_params(430.0 + lfo2 * 75.0, 8.2, sr);
            }
            let d1 = self.l1_duct1.process_bp(pink) * 0.22;
            let d2 = self.l1_duct2.process_bp(pink * 0.75 + brown * 0.25) * 0.11;
            let duct_l = d1 * (0.85 + 0.15 * lfo1) + d2 * (0.75 - 0.20 * lfo2);
            let duct_r = d1 * (0.85 - 0.15 * lfo1) + d2 * (0.75 + 0.20 * lfo2);

            self.l1_drip_timer -= inv_sr;
            if self.l1_drip_timer <= 0.0 {
                self.l1_drip_timer = self.noise.range_f32(2.0, 5.2);
                let dur = self.noise.range_f32(0.028, 0.048);
                let f0 = self.noise.range_f32(920.0, 1380.0);
                let f1 = self.noise.range_f32(1950.0, 2750.0);
                let pan = self.noise.range_f32(-0.85, 0.85);
                let gain = self.noise.range_f32(0.16, 0.28) * w1;
                Self::spawn_micro_fx(&mut self.micro, sr, MicroFxKind::WaterDrip, dur, f0, f1, pan, gain, 1.35);
            }

            let l1_l = (sub_rumble + duct_l) * w1;
            let l1_r = (sub_rumble + duct_r) * w1;
            dry_l += l1_l;
            dry_r += l1_r;
            rev_l += duct_l * 0.45 * w1;
            rev_r += duct_r * 0.45 * w1;
        }

        // ---------------------------------------------------------------------
        // 2. Level 2 Pipe Dreams: steam hiss + low boiler throb
        // ---------------------------------------------------------------------
        let w2 = self.weights[2];
        if w2 > 0.0004 {
            let throb_p = advance_phase(&mut self.l2_throb_lfo, 0.85, inv_sr);
            let throb_env = (1.0 - throb_p).powf(3.2) * 0.85 + 0.15;
            let throb_hit = if throb_p < 0.08 {
                let k = throb_p / 0.08;
                (1.0 - k) * (k * 8.0).min(1.0)
            } else {
                0.0
            };

            let d1 = saw01(advance_phase(&mut self.l2_drone1, 49.0, inv_sr));
            let d2 = saw01(advance_phase(&mut self.l2_drone2, 49.45, inv_sr));
            let fifth = sine01((self.l2_drone1 * 1.5).fract());
            let warm_drone =
                self.l2_drone_lp.process((d1 + d2) * 0.22 + fifth * 0.18) * (0.65 + 0.65 * throb_env);
            let pipe_knock = throb_hit * sine01((self.l2_drone1 * 2.0).fract()) * 0.14;

            let s_lfo = sine01(advance_phase(&mut self.l2_steam_lfo, 0.19, inv_sr));
            if update_ctrl {
                self.l2_steam_bp_l.set_params(2750.0 + s_lfo * 520.0, 2.2, sr);
                self.l2_steam_bp_r.set_params(3350.0 - s_lfo * 480.0, 2.5, sr);
            }
            let steam_env = 0.55 + 0.45 * s_lfo.abs();
            let steam_l = self.l2_steam_bp_l.process_bp(white * 0.6 + pink * 0.4) * 0.13 * steam_env;
            let steam_r = self.l2_steam_bp_r.process_bp(white * 0.5 + pink * 0.5) * 0.13 * steam_env;

            dry_l += (warm_drone + pipe_knock + steam_l) * w2;
            dry_r += (warm_drone + pipe_knock + steam_r) * w2;
            rev_l += (pipe_knock * 0.8 + steam_l * 0.55) * w2;
            rev_r += (pipe_knock * 0.8 + steam_r * 0.55) * w2;
        }

        // ---------------------------------------------------------------------
        // 3. Level 37 Poolrooms (index 3 in canonical levels.rs!)
        // ---------------------------------------------------------------------
        let w3 = self.weights[3];
        if w3 > 0.0004 {
            let p1_l = advance_phase(&mut self.p_pad1_l, 146.83, inv_sr);
            let p1_r = advance_phase(&mut self.p_pad1_r, 147.28, inv_sr);
            let p2 = advance_phase(&mut self.p_pad2, 220.0, inv_sr);
            let p3 = advance_phase(&mut self.p_pad3, 329.63, inv_sr);

            let pad_l = sine01(p1_l) * 0.085 + tri01(p2) * 0.04 + sine01(p3) * 0.028;
            let pad_r = sine01(p1_r) * 0.085 + tri01(p2) * 0.036 + sine01(p3) * 0.032;

            let rl_lfo = sine01(advance_phase(&mut self.p_ripple_lfo_l, 0.21, inv_sr));
            let rl_lfo_r = sine01(advance_phase(&mut self.p_ripple_lfo_r, 0.27, inv_sr));
            if update_ctrl {
                self.p_ripple_l.set_params(440.0 + rl_lfo * 220.0, 3.0, sr);
                self.p_ripple_r.set_params(560.0 + rl_lfo_r * 250.0, 3.2, sr);
            }
            let ripple_l = self.p_ripple_l.process_bp(pink) * (0.14 + 0.09 * rl_lfo.abs());
            let ripple_r = self.p_ripple_r.process_bp(pink) * (0.14 + 0.09 * rl_lfo_r.abs());
            let air = self.p_air_lp.process(self.p_air_hp.process(pink)) * 0.07;

            let p_l = (pad_l + ripple_l + air) * w3;
            let p_r = (pad_r + ripple_r + air) * w3;
            dry_l += p_l * 0.72;
            dry_r += p_r * 0.72;
            rev_l += p_l * 1.15;
            rev_r += p_r * 1.15;
        }

        // ---------------------------------------------------------------------
        // 4. Level 3 Electrical Station: loud 50/100 Hz transformer drone + arc zaps
        // ---------------------------------------------------------------------
        let w4 = self.weights[4];
        if w4 > 0.0004 {
            let p50_l = advance_phase(&mut self.e_p50_l, 50.0, inv_sr);
            let p50_r = advance_phase(&mut self.e_p50_r, 50.18, inv_sr);
            let p100_l = advance_phase(&mut self.e_p100_l, 100.0, inv_sr);
            let p100_r = advance_phase(&mut self.e_p100_r, 100.23, inv_sr);
            let p150 = advance_phase(&mut self.e_p150, 150.0, inv_sr);

            let trans_l = sine01(p50_l) * 0.42 + sine01(p100_l) * 0.30 + saw01(p150) * 0.08;
            let trans_r = sine01(p50_r) * 0.42 + sine01(p100_r) * 0.30 + saw01(p150) * 0.08;
            let dynamo = self.e_rumble_lp.process(brown) * 0.25;

            self.e_arc_timer -= inv_sr;
            if self.e_arc_timer <= 0.0 {
                self.e_arc_timer = self.noise.range_f32(1.1, 3.4);
                let dur = self.noise.range_f32(0.09, 0.28);
                let fc = self.noise.range_f32(2200.0, 4400.0);
                let pan = self.noise.range_f32(-0.9, 0.9);
                Self::spawn_micro_fx(&mut self.micro, sr, MicroFxKind::ArcZap, dur, fc, 100.0, pan, 0.42 * w4, 0.65);
            }

            let l_out = (trans_l * 0.26 + dynamo) * w4;
            let r_out = (trans_r * 0.26 + dynamo) * w4;
            dry_l += l_out;
            dry_r += r_out;
            rev_l += l_out * 0.35;
            rev_r += r_out * 0.35;
        }

        // ---------------------------------------------------------------------
        // 5. Level 4 Abandoned Office: soft HVAC + rain tapping on window panes
        // ---------------------------------------------------------------------
        let w5 = self.weights[5];
        if w5 > 0.0004 {
            let hvac = self.l4_hvac_lp.process(pink) * 0.14;
            let hum = sine01(advance_phase(&mut self.l4_hum_p, 60.0, inv_sr)) * 0.018;
            let rain_l = self.l4_rain_bp_l.process_bp(white * 0.45 + pink * 0.55) * 0.085;
            let rain_r = self.l4_rain_bp_r.process_bp(white * 0.50 + pink * 0.50) * 0.085;

            self.l4_tap_timer -= inv_sr;
            if self.l4_tap_timer <= 0.0 {
                self.l4_tap_timer = self.noise.range_f32(0.08, 0.29);
                let fc = self.noise.range_f32(1450.0, 3400.0);
                let pan = self.noise.range_f32(-0.9, 0.9);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::RainTap,
                    self.noise.range_f32(0.02, 0.045),
                    fc,
                    fc * 0.6,
                    pan,
                    self.noise.range_f32(0.09, 0.20) * w5,
                    0.35,
                );
            }

            let l_out = (hvac + hum + rain_l) * w5;
            let r_out = (hvac + hum + rain_r) * w5;
            dry_l += l_out;
            dry_r += r_out;
            rev_l += (rain_l * 0.35 + hvac * 0.20) * w5;
            rev_r += (rain_r * 0.35 + hvac * 0.20) * w5;
        }

        // ---------------------------------------------------------------------
        // 6. Level 5 Terror Hotel: vintage 1930s muffled jazz chord + antique clock
        // ---------------------------------------------------------------------
        let w6 = self.weights[6];
        if w6 > 0.0004 {
            let wow = 1.0 + 0.007 * sine01(advance_phase(&mut self.l5_wow_lfo, 0.35, inv_sr));
            // Haunting Cm(maj7) ballroom ghost chord: C3, Eb3, G3, B3
            let c1 = tri01(advance_phase(&mut self.l5_p1, 130.81 * wow, inv_sr)) * 0.16;
            let c2 = sine01(advance_phase(&mut self.l5_p2, 155.56 * wow, inv_sr)) * 0.13;
            let c3 = tri01(advance_phase(&mut self.l5_p3, 196.00 * wow, inv_sr)) * 0.12;
            let c4 = sine01(advance_phase(&mut self.l5_p4, 246.94 * wow * 1.003, inv_sr)) * 0.09;
            let gramophone = self.l5_radio_lp.process(self.l5_radio_hp.process(c1 + c2 + c3 + c4 + pink * 0.06));

            self.l5_vinyl_timer -= inv_sr;
            if self.l5_vinyl_timer <= 0.0 {
                self.l5_vinyl_timer = self.noise.range_f32(0.18, 0.65);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::VinylPop,
                    0.012,
                    self.noise.range_f32(1400.0, 2900.0),
                    0.0,
                    self.noise.range_f32(-0.3, 0.3),
                    self.noise.range_f32(0.05, 0.12) * w6,
                    0.3,
                );
            }

            self.l5_clock_timer -= inv_sr;
            if self.l5_clock_timer <= 0.0 {
                self.l5_clock_timer = 1.0;
                let is_tock = self.l5_clock_tock;
                self.l5_clock_tock = !is_tock;
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::ClockTick { is_tock },
                    0.055,
                    if is_tock { 1320.0 } else { 1940.0 },
                    if is_tock { 440.0 } else { 620.0 },
                    0.38,
                    0.22 * w6,
                    0.75,
                );
            }

            let out_g = gramophone * 0.36 * w6;
            dry_l += out_g * 0.92;
            dry_r += out_g * 1.04;
            rev_l += out_g * 0.85;
            rev_r += out_g * 0.85;
        }

        // ---------------------------------------------------------------------
        // 7. Level 6 Lights Out: near-anechoic silence + breathing + phantom scrapes
        // ---------------------------------------------------------------------
        let w7 = self.weights[7];
        if w7 > 0.0004 {
            // Very low oppressive sub-pressure bed (non-zero finite energy).
            let sub = sine01(advance_phase(&mut self.l6_sub_p, 30.0, inv_sr)) * 0.016
                + self.l6_sub_lp.process(brown) * 0.024;
            // Slow tense human breathing cycle (~0.24 Hz inhale/exhale).
            let bp = advance_phase(&mut self.l6_breath_lfo, 0.24, inv_sr);
            let br_env = if bp < 0.42 {
                (bp / 0.42 * std::f32::consts::PI).sin() * 0.85
            } else if bp < 0.88 {
                ((bp - 0.42) / 0.46 * std::f32::consts::PI).sin() * 1.0
            } else {
                0.0
            };
            if update_ctrl {
                let fc = if bp < 0.42 { 860.0 } else { 540.0 };
                self.l6_breath_bp.set_params(fc, 2.2, sr);
            }
            let breath = self.l6_breath_bp.process_bp(pink) * br_env * 0.038;

            self.l6_scrape_timer -= inv_sr;
            if self.l6_scrape_timer <= 0.0 {
                self.l6_scrape_timer = self.noise.range_f32(1.9, 4.4);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::PhantomScrape,
                    self.noise.range_f32(0.18, 0.45),
                    self.noise.range_f32(680.0, 1450.0),
                    self.noise.range_f32(1200.0, 2200.0),
                    self.noise.range_f32(-0.95, 0.95),
                    self.noise.range_f32(0.08, 0.16) * w7,
                    0.22,
                );
            }

            let l_out = (sub + breath * 0.96) * w7;
            let r_out = (sub + breath * 1.04) * w7;
            dry_l += l_out;
            dry_r += r_out;
            rev_l += breath * 0.12 * w7;
            rev_r += breath * 0.12 * w7;
        }

        // ---------------------------------------------------------------------
        // 8. Level 7 Thalassophobia: deep ocean surf waves + subterranean hull groan
        // ---------------------------------------------------------------------
        let w8 = self.weights[8];
        if w8 > 0.0004 {
            let sw1 = 0.5 + 0.5 * sine01(advance_phase(&mut self.l7_swell_lfo1, 0.11, inv_sr));
            let sw2 = 0.5 + 0.5 * sine01(advance_phase(&mut self.l7_swell_lfo2, 0.075, inv_sr));
            let wave_l = sw1 * sw1;
            let wave_r = sw2 * sw2;
            if update_ctrl {
                self.l7_surf_l.set_params(180.0 + wave_l * 720.0, 0.9, sr);
                self.l7_surf_r.set_params(210.0 + wave_r * 780.0, 0.9, sr);
            }
            let surf_l = self.l7_surf_l.process_lp(brown * 0.65 + pink * 0.35) * (0.24 + 0.32 * wave_l);
            let surf_r = self.l7_surf_r.process_lp(brown * 0.60 + pink * 0.40) * (0.24 + 0.32 * wave_r);
            let deep = self.l7_sub_lp.process(brown) * 0.18;

            // Subterranean metallic hull/abyss groan cresting slowly.
            let gc = advance_phase(&mut self.l7_groan_cycle, 0.125, inv_sr);
            let groan_env = if gc > 0.55 {
                (((gc - 0.55) / 0.45) * std::f32::consts::PI).sin().powf(1.8)
            } else {
                0.0
            };
            let g_mod = sine01(advance_phase(&mut self.l7_groan_mod, 0.42, inv_sr));
            let g_freq = 54.0 + 18.0 * g_mod;
            let groan = saw01(advance_phase(&mut self.l7_groan_p, g_freq, inv_sr)) * groan_env * 0.085;
            let groan_f = groan * 0.65;

            dry_l += (surf_l + deep + groan_f) * w8;
            dry_r += (surf_r + deep + groan_f * 0.9) * w8;
            rev_l += (groan_f * 1.1 + surf_l * 0.35) * w8;
            rev_r += (groan_f * 1.1 + surf_r * 0.35) * w8;
        }

        // ---------------------------------------------------------------------
        // 9. Level 8 Caves: rock rumble + long-tail stone drips + insectoid clicks
        // ---------------------------------------------------------------------
        let w9 = self.weights[9];
        if w9 > 0.0004 {
            let s1 = sine01(advance_phase(&mut self.l8_sub1, 31.5, inv_sr));
            let s2 = sine01(advance_phase(&mut self.l8_sub2, 34.2, inv_sr));
            let rock = self.l8_rumble_lp.process(brown) * 0.38 + (s1 + s2) * 0.095;

            self.l8_drip_timer -= inv_sr;
            if self.l8_drip_timer <= 0.0 {
                self.l8_drip_timer = self.noise.range_f32(1.0, 2.8);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::WaterDrip,
                    self.noise.range_f32(0.03, 0.055),
                    self.noise.range_f32(780.0, 1280.0),
                    self.noise.range_f32(1800.0, 2800.0),
                    self.noise.range_f32(-0.9, 0.9),
                    self.noise.range_f32(0.20, 0.32) * w9,
                    1.55,
                );
            }

            self.l8_click_timer -= inv_sr;
            if self.l8_click_timer <= 0.0 {
                self.l8_click_timer = self.noise.range_f32(1.5, 3.8);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::InsectClick,
                    0.18,
                    self.noise.range_f32(3200.0, 5200.0),
                    0.0,
                    self.noise.range_f32(-0.95, 0.95),
                    0.18 * w9,
                    0.75,
                );
            }

            dry_l += rock * w9;
            dry_r += rock * w9;
            rev_l += rock * 0.45 * w9;
            rev_r += rock * 0.45 * w9;
        }

        // ---------------------------------------------------------------------
        // 10. Level 9 Suburbs: cold midnight wind + crickets cutting silent + thump
        // ---------------------------------------------------------------------
        let w10 = self.weights[10];
        if w10 > 0.0004 {
            let wl = sine01(advance_phase(&mut self.l9_wind_lfo, 0.14, inv_sr));
            if update_ctrl {
                self.l9_wind_bp_l.set_params(340.0 + wl * 130.0, 2.4, sr);
                self.l9_wind_bp_r.set_params(440.0 - wl * 120.0, 2.6, sr);
            }
            let wind_l = self.l9_wind_bp_l.process_bp(pink * 0.7 + brown * 0.3) * (0.19 + 0.09 * wl.abs());
            let wind_r = self.l9_wind_bp_r.process_bp(pink * 0.6 + brown * 0.4) * (0.19 + 0.09 * wl.abs());

            // Creepy crickets that periodically drop completely silent!
            self.l9_silence_timer -= inv_sr;
            if self.l9_silence_timer <= 0.0 {
                self.l9_crickets_muted = !self.l9_crickets_muted;
                self.l9_silence_timer = if self.l9_crickets_muted {
                    self.noise.range_f32(1.8, 3.8)
                } else {
                    self.noise.range_f32(3.5, 6.5)
                };
            }
            let crick_gate_p = advance_phase(&mut self.l9_crick_gate, 0.92, inv_sr);
            let crick_syl_p = advance_phase(&mut self.l9_crick_syl, 28.0, inv_sr);
            let crick_env = if !self.l9_crickets_muted && crick_gate_p < 0.48 {
                sine01(crick_syl_p).max(0.0) * 0.036
            } else {
                0.0
            };
            let crickets = sine01(advance_phase(&mut self.l9_crick_car, 4280.0, inv_sr)) * crick_env;

            // Distant rhythmic low thump in the dark fog.
            self.l9_thump_timer -= inv_sr;
            if self.l9_thump_timer <= 0.0 {
                self.l9_thump_timer = 1.65;
                self.l9_thump_env = 1.0;
                self.l9_thump_p = 0.0;
            }
            let mut thump = 0.0;
            if self.l9_thump_env > 0.001 {
                let f = 46.0 + 36.0 * self.l9_thump_env;
                thump = sine01(advance_phase(&mut self.l9_thump_p, f, inv_sr)) * self.l9_thump_env * 0.14;
                self.l9_thump_env *= (-inv_sr * 7.5).exp();
            }

            dry_l += (wind_l + crickets * 0.7 + thump) * w10;
            dry_r += (wind_r + crickets * 1.1 + thump) * w10;
            rev_l += (thump * 0.9 + crickets * 0.3) * w10;
            rev_r += (thump * 0.9 + crickets * 0.3) * w10;
        }

        // ---------------------------------------------------------------------
        // 11. Level 10 Wheatfield: grain wind + gentle rain + soft distant thunder
        // ---------------------------------------------------------------------
        let w11 = self.weights[11];
        if w11 > 0.0004 {
            let gl = sine01(advance_phase(&mut self.l10_gust_lfo_l, 0.16, inv_sr));
            let gr = sine01(advance_phase(&mut self.l10_gust_lfo_r, 0.19, inv_sr));
            if update_ctrl {
                self.l10_grain_l.set_params(1450.0 + gl * 620.0, 1.4, sr);
                self.l10_grain_r.set_params(1950.0 + gr * 680.0, 1.5, sr);
            }
            let grain_l = self.l10_grain_l.process_bp(pink * 0.75 + white * 0.25) * (0.14 + 0.10 * gl.abs());
            let grain_r = self.l10_grain_r.process_bp(pink * 0.70 + white * 0.30) * (0.14 + 0.10 * gr.abs());
            let rain = self.l10_rain_hp.process(white * 0.5 + pink * 0.5) * 0.042;

            self.l10_thunder_timer -= inv_sr;
            if self.l10_thunder_timer <= 0.0 {
                self.l10_thunder_timer = self.noise.range_f32(5.5, 11.5);
                self.l10_thunder_env = 1.0;
            }
            let mut thunder = 0.0;
            if self.l10_thunder_env > 0.002 {
                thunder = self.l10_thunder_lp.process(brown) * self.l10_thunder_env * 0.42;
                self.l10_thunder_env *= (-inv_sr * 0.78).exp();
            }

            dry_l += (grain_l + rain + thunder) * w11;
            dry_r += (grain_r + rain + thunder * 0.95) * w11;
            rev_l += thunder * 0.45 * w11;
            rev_r += thunder * 0.45 * w11;
        }

        // ---------------------------------------------------------------------
        // 12. Level 11 Endless City: canyon wind + muted distant siren + crosswalk hum
        // ---------------------------------------------------------------------
        let w12 = self.weights[12];
        if w12 > 0.0004 {
            let g = sine01(advance_phase(&mut self.l11_gust_lfo, 0.11, inv_sr));
            if update_ctrl {
                self.l11_wind_bp1.set_params(285.0 + g * 85.0, 4.8, sr);
                self.l11_wind_bp2.set_params(520.0 - g * 110.0, 5.4, sr);
            }
            let wind1 = self.l11_wind_bp1.process_bp(pink) * 0.24;
            let wind2 = self.l11_wind_bp2.process_bp(pink) * 0.11;

            let sl = 0.5 + 0.5 * sine01(advance_phase(&mut self.l11_siren_lfo, 0.18, inv_sr));
            let s_freq = 440.0 + 210.0 * sl;
            let siren = sine01(advance_phase(&mut self.l11_siren_p, s_freq, inv_sr)) * 0.022 * (0.4 + 0.6 * sl);

            self.l11_cross_timer -= inv_sr;
            if self.l11_cross_timer <= 0.0 {
                self.l11_cross_timer = 1.25;
            }
            let cross_env = if self.l11_cross_timer > 1.07 { 0.024 } else { 0.0 };
            let cross = sine01(advance_phase(&mut self.l11_cross_p, 760.0, inv_sr)) * cross_env;

            dry_l += (wind1 + siren * 0.8 + cross * 0.4) * w12;
            dry_r += (wind2 + wind1 * 0.6 + siren * 0.5 + cross * 0.9) * w12;
            rev_l += (siren * 1.4 + wind2 * 0.5) * w12;
            rev_r += (siren * 1.4 + wind1 * 0.5) * w12;
        }

        // ---------------------------------------------------------------------
        // 13. Level 14 Paradise: waterfall noise wash + eerie harmonic siren choir
        // ---------------------------------------------------------------------
        let w13 = self.weights[13];
        if w13 > 0.0004 {
            let fall = self.l14_fall_lp.process(self.l14_fall_hp.process(pink * 0.65 + white * 0.35)) * 0.12;
            let bend = 1.0 - sanity_stress * 0.045;
            // Alluring crimson forest siren choir (F3, C4, A4, E5 — drifting eerie at low sanity)
            let raw_c = saw01(advance_phase(&mut self.l14_c1, 174.61, inv_sr)) * 0.16
                + tri01(advance_phase(&mut self.l14_c2, 261.63 * bend, inv_sr)) * 0.18
                + saw01(advance_phase(&mut self.l14_c3, 440.00 * bend, inv_sr)) * 0.13
                + sine01(advance_phase(&mut self.l14_c4, 659.25 * (1.0 + sanity_stress * 0.06), inv_sr)) * 0.11;

            let vl = sine01(advance_phase(&mut self.l14_vowel_lfo, 0.13, inv_sr));
            if update_ctrl {
                self.l14_form1.set_params(560.0 + vl * 240.0, 3.8, sr);
                self.l14_form2.set_params(1120.0 - vl * 320.0, 4.2, sr);
            }
            let choir_l = self.l14_form1.process_bp(raw_c) * 0.32;
            let choir_r = self.l14_form2.process_bp(raw_c) * 0.28;

            dry_l += (fall + choir_l * 0.8) * w13;
            dry_r += (fall + choir_r * 0.8) * w13;
            rev_l += (choir_l * 1.15 + fall * 0.25) * w13;
            rev_r += (choir_r * 1.15 + fall * 0.25) * w13;
        }

        // ---------------------------------------------------------------------
        // 14. Level 18 Memories: delicate slow music-box lullaby arpeggio
        // ---------------------------------------------------------------------
        let w14 = self.weights[14];
        if w14 > 0.0004 {
            self.l18_note_timer -= inv_sr;
            if self.l18_note_timer <= 0.0 {
                self.l18_note_timer = 0.88;
                self.l18_freq = L18_NOTES[self.l18_note_idx];
                self.l18_note_idx = (self.l18_note_idx + 1) % L18_NOTES.len();
                self.l18_age = 0.0;
                self.l18_p1 = 0.0;
                self.l18_p2 = 0.0;
            }
            let env = (self.l18_age * 160.0).min(1.0) * (-self.l18_age * 2.4).exp();
            let tine = (sine01(advance_phase(&mut self.l18_p1, self.l18_freq, inv_sr)) * 0.72
                + sine01(advance_phase(&mut self.l18_p2, self.l18_freq * 2.0, inv_sr)) * 0.16
                + sine01((self.l18_p1 * 4.0).fract()) * 0.08 * (-self.l18_age * 9.0).exp())
                * env
                * 0.16;
            self.l18_age += inv_sr;
            let warm_air = self.l18_air_lp.process(pink) * 0.065;

            dry_l += (warm_air + tine * 0.88) * w14;
            dry_r += (warm_air + tine * 1.05) * w14;
            rev_l += tine * 1.1 * w14;
            rev_r += tine * 1.1 * w14;
        }

        // ---------------------------------------------------------------------
        // 15. Level 52 School Halls: quiet wax-hallway hum + hollow school bell
        // ---------------------------------------------------------------------
        let w15 = self.weights[15];
        if w15 > 0.0004 {
            let hum = sine01(advance_phase(&mut self.l52_p60, 60.0, inv_sr)) * 0.042
                + sine01(advance_phase(&mut self.l52_p120, 120.0, inv_sr)) * 0.025;
            let air = self.l52_air_lp.process(pink) * 0.085;

            self.l52_bell_timer -= inv_sr;
            if self.l52_bell_timer <= 0.0 {
                self.l52_bell_timer = self.noise.range_f32(4.2, 8.2);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::SchoolBell,
                    1.65,
                    587.33,
                    1174.66,
                    self.noise.range_f32(-0.7, 0.7),
                    0.26 * w15,
                    1.1,
                );
            }

            let out_s = (hum + air) * w15;
            dry_l += out_s;
            dry_r += out_s;
            rev_l += out_s * 0.4;
            rev_r += out_s * 0.4;
        }

        // ---------------------------------------------------------------------
        // 16. Level 69 Road Trip: engine idle + highway wind + faint radio whisper
        // ---------------------------------------------------------------------
        let w16 = self.weights[16];
        if w16 > 0.0004 {
            let chug = 0.72 + 0.28 * sine01(advance_phase(&mut self.l69_eng_lfo, 6.8, inv_sr));
            let eng = self.l69_eng_lp.process(
                saw01(advance_phase(&mut self.l69_eng_p, 44.0, inv_sr)) * 0.45
                    + sine01((self.l69_eng_p * 2.0).fract()) * 0.35,
            ) * 0.26 * chug;

            let wl = sine01(advance_phase(&mut self.l69_wind_lfo, 0.17, inv_sr));
            if update_ctrl {
                self.l69_wind_bp_l.set_params(520.0 + wl * 160.0, 1.4, sr);
                self.l69_wind_bp_r.set_params(720.0 - wl * 180.0, 1.6, sr);
            }
            let wind_l = self.l69_wind_bp_l.process_bp(pink) * 0.19;
            let wind_r = self.l69_wind_bp_r.process_bp(pink) * 0.19;

            let rl = sine01(advance_phase(&mut self.l69_radio_lfo, 0.41, inv_sr));
            if update_ctrl {
                self.l69_radio_bp.set_params(1180.0 + rl * 480.0, 3.2, sr);
            }
            let radio = self.l69_radio_bp.process_bp(white * 0.5 + pink * 0.5) * 0.045
                + sine01(advance_phase(&mut self.l69_radio_whistle, 1480.0 + rl * 35.0, inv_sr)) * 0.012;

            dry_l += (eng + wind_l + radio * 0.5) * w16;
            dry_r += (eng + wind_r + radio * 0.95) * w16;
            rev_l += radio * 0.35 * w16;
            rev_r += radio * 0.35 * w16;
        }

        // ---------------------------------------------------------------------
        // 17. Level 94 Motion: cheerful looping organ/chime (warps dissonantly!)
        // ---------------------------------------------------------------------
        let w17 = self.weights[17];
        if w17 > 0.0004 {
            self.l94_note_timer -= inv_sr;
            if self.l94_note_timer <= 0.0 {
                self.l94_note_timer = 0.48;
                self.l94_note_idx = (self.l94_note_idx + 1) % L94_NOTES.len();
                self.l94_age = 0.0;
            }
            let base_f = L94_NOTES[self.l94_note_idx];
            let warp_t = sanity_stress;
            let ratio = 1.0 + (L94_WARP[self.l94_note_idx] - 1.0) * warp_t;
            let wow = 1.0 + sine01(advance_phase(&mut self.l94_wow_lfo, 0.65 + warp_t * 1.1, inv_sr)) * (0.004 + 0.048 * warp_t);
            let f1 = base_f * ratio * wow;
            let detune = 1.0 + 0.005 + 0.055 * warp_t;
            let trem = 0.80 + 0.20 * sine01(advance_phase(&mut self.l94_trem_lfo, 4.6, inv_sr));
            let env = (self.l94_age * 60.0).min(1.0) * (-self.l94_age * 2.1).exp();
            let organ = (tri01(advance_phase(&mut self.l94_p1, f1, inv_sr)) * 0.45
                + sine01(advance_phase(&mut self.l94_p2, f1 * 2.0 * detune, inv_sr)) * 0.22
                + sine01(advance_phase(&mut self.l94_p3, f1 * 0.5, inv_sr)) * 0.20)
                * env
                * trem
                * 0.16;
            self.l94_age += inv_sr;
            let breeze = pink * (0.025 + 0.04 * warp_t);

            dry_l += (organ + breeze) * w17;
            dry_r += (organ * 0.96 + breeze) * w17;
            rev_l += organ * 0.65 * w17;
            rev_r += organ * 0.65 * w17;
        }

        // ---------------------------------------------------------------------
        // 18. Level 97 Lighthouse: surf + haunting foghorn + Morse SOS motif
        // ---------------------------------------------------------------------
        let w18 = self.weights[18];
        if w18 > 0.0004 {
            let sl = 0.5 + 0.5 * sine01(advance_phase(&mut self.l97_surf_lfo, 0.13, inv_sr));
            if update_ctrl {
                self.l97_surf_bp.set_params(280.0 + sl * 520.0, 0.9, sr);
            }
            let surf = self.l97_surf_bp.process_lp(brown * 0.6 + pink * 0.4) * (0.16 + 0.18 * sl);

            let hl = advance_phase(&mut self.l97_horn_lfo, 0.12, inv_sr);
            let horn_env = if hl < 0.36 {
                ((hl / 0.36) * std::f32::consts::PI).sin().powf(1.2)
            } else {
                0.0
            };
            let horn_raw = saw01(advance_phase(&mut self.l97_horn_p1, 58.27, inv_sr)) * 0.36
                + saw01(advance_phase(&mut self.l97_horn_p2, 87.31, inv_sr)) * 0.22;
            let horn = self.l97_horn_lp.process(horn_raw) * horn_env * 0.42;

            self.l97_morse_timer -= inv_sr;
            if self.l97_morse_timer <= 0.0 {
                self.l97_morse_idx = (self.l97_morse_idx + 1) % MORSE_SOS.len();
                self.l97_morse_timer = MORSE_SOS[self.l97_morse_idx].1;
            }
            let morse_on = MORSE_SOS[self.l97_morse_idx].0;
            let morse = if morse_on {
                sine01(advance_phase(&mut self.l97_morse_p, 880.0, inv_sr)) * 0.042
            } else {
                0.0
            };

            dry_l += (surf + horn * 0.92 + morse * 0.5) * w18;
            dry_r += (surf + horn * 1.02 + morse * 0.95) * w18;
            rev_l += (horn * 0.95 + morse * 0.7) * w18;
            rev_r += (horn * 0.95 + morse * 0.7) * w18;
        }

        // ---------------------------------------------------------------------
        // 19. Level 188 Courtyard: frigid AC whistle + glass knock + warped waltz
        // ---------------------------------------------------------------------
        let w19 = self.weights[19];
        if w19 > 0.0004 {
            let wl = sine01(advance_phase(&mut self.l188_whistle_lfo, 0.22, inv_sr));
            if update_ctrl {
                self.l188_ac_bp1.set_params(680.0 + wl * 95.0, 8.0, sr);
                self.l188_ac_bp2.set_params(1360.0 - wl * 140.0, 9.0, sr);
            }
            let ac_l = self.l188_ac_bp1.process_bp(pink * 0.7 + white * 0.3) * 0.14;
            let ac_r = self.l188_ac_bp2.process_bp(pink * 0.6 + white * 0.4) * 0.095;

            self.l188_knock_timer -= inv_sr;
            if self.l188_knock_timer <= 0.0 {
                self.l188_knock_timer = self.noise.range_f32(3.2, 6.8);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::GlassKnock,
                    0.42,
                    220.0,
                    95.0,
                    self.noise.range_f32(-0.85, 0.85),
                    0.34 * w19,
                    1.15,
                );
            }

            self.l188_waltz_timer -= inv_sr;
            if self.l188_waltz_timer <= 0.0 {
                self.l188_waltz_timer = 0.56;
                self.l188_waltz_idx = (self.l188_waltz_idx + 1) % L188_WALTZ.len();
                self.l188_waltz_age = 0.0;
            }
            let wf = L188_WALTZ[self.l188_waltz_idx] * (0.985 + 0.008 * wl);
            let we = (self.l188_waltz_age * 70.0).min(1.0) * (-self.l188_waltz_age * 3.1).exp();
            let waltz = (tri01(advance_phase(&mut self.l188_wp1, wf, inv_sr)) * 0.55
                + sine01(advance_phase(&mut self.l188_wp2, wf * 1.012, inv_sr)) * 0.45)
                * we
                * 0.055;
            self.l188_waltz_age += inv_sr;

            dry_l += (ac_l + waltz * 0.8) * w19;
            dry_r += (ac_r + ac_l * 0.4 + waltz * 1.0) * w19;
            rev_l += (ac_l * 0.5 + waltz * 1.2) * w19;
            rev_r += (ac_r * 0.5 + waltz * 1.2) * w19;
        }

        // ---------------------------------------------------------------------
        // 20. Level 906 Cygnus Archive: hearth crackle + astral chime + page turns
        // ---------------------------------------------------------------------
        let w20 = self.weights[20];
        if w20 > 0.0004 {
            // Peaceful warm Dmaj9 astral pad: D3, A3, F#4, C#5, E5
            let pad_l = sine01(advance_phase(&mut self.l906_p1, 146.83, inv_sr)) * 0.08
                + tri01(advance_phase(&mut self.l906_p2, 220.00, inv_sr)) * 0.045
                + sine01(advance_phase(&mut self.l906_p3, 369.99, inv_sr)) * 0.032;
            let pad_r = sine01(advance_phase(&mut self.l906_p4, 554.37, inv_sr)) * 0.025
                + sine01(advance_phase(&mut self.l906_p5, 659.25, inv_sr)) * 0.020
                + pad_l * 0.85;
            let hearth = self.l906_hearth_lp.process(brown) * 0.16;

            self.l906_pop_timer -= inv_sr;
            if self.l906_pop_timer <= 0.0 {
                self.l906_pop_timer = self.noise.range_f32(0.18, 0.85);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::HearthPop,
                    0.022,
                    self.noise.range_f32(1600.0, 3800.0),
                    0.0,
                    self.noise.range_f32(-0.55, 0.55),
                    self.noise.range_f32(0.08, 0.18) * w20,
                    0.42,
                );
            }

            self.l906_page_timer -= inv_sr;
            if self.l906_page_timer <= 0.0 {
                self.l906_page_timer = self.noise.range_f32(2.4, 5.2);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::PageTurn,
                    0.38,
                    self.noise.range_f32(1800.0, 2900.0),
                    0.0,
                    self.noise.range_f32(-0.7, 0.7),
                    0.12 * w20,
                    0.60,
                );
            }

            dry_l += (pad_l + hearth) * w20;
            dry_r += (pad_r + hearth) * w20;
            rev_l += pad_l * 0.95 * w20;
            rev_r += pad_r * 0.95 * w20;
        }

        // ---------------------------------------------------------------------
        // 21. Level Fun (=)): detuned warped birthday calliope + balloon squeak
        // ---------------------------------------------------------------------
        let w21 = self.weights[21];
        if w21 > 0.0004 {
            self.lfun_timer -= inv_sr;
            if self.lfun_timer <= 0.0 {
                self.lfun_timer = if self.lfun_idx == 5 || self.lfun_idx == 11 { 0.82 } else { 0.42 };
                self.lfun_idx = (self.lfun_idx + 1) % LFUN_NOTES.len();
                self.lfun_age = 0.0;
            }
            let warble = 1.0 + sine01(advance_phase(&mut self.lfun_warble, 1.9, inv_sr)) * (0.016 + 0.025 * sanity_stress);
            let f = LFUN_NOTES[self.lfun_idx] * warble;
            let env = (self.lfun_age * 45.0).min(1.0) * (-self.lfun_age * 2.8).exp();
            let raw = saw01(advance_phase(&mut self.lfun_p1, f, inv_sr)) * 0.25
                + saw01(advance_phase(&mut self.lfun_p2, f * 1.018, inv_sr)) * 0.22
                + pulse01(advance_phase(&mut self.lfun_p3, f * 2.008, inv_sr), 0.35) * 0.14;
            let calliope = self.lfun_lp.process(raw) * env * 0.24;
            self.lfun_age += inv_sr;

            self.lfun_squeak_timer -= inv_sr;
            if self.lfun_squeak_timer <= 0.0 {
                self.lfun_squeak_timer = self.noise.range_f32(2.4, 5.2);
                Self::spawn_micro_fx(&mut self.micro, sr, 
                    MicroFxKind::BalloonSqueak,
                    0.26,
                    self.noise.range_f32(2200.0, 2900.0),
                    self.noise.range_f32(3400.0, 4200.0),
                    self.noise.range_f32(-0.85, 0.85),
                    0.16 * w21,
                    0.60,
                );
            }

            let room = pink * 0.032;
            dry_l += (calliope + room) * w21;
            dry_r += (calliope * 0.94 + room) * w21;
            rev_l += calliope * 0.72 * w21;
            rev_r += calliope * 0.72 * w21;
        }

        // ---------------------------------------------------------------------
        // 22. Level ! (Run For Your Life!): crimson emergency siren + panic sub-bass
        // ---------------------------------------------------------------------
        let w22 = self.weights[22];
        if w22 > 0.0004 {
            // Urgent two-state sweeping hospital emergency klaxon.
            let sl = advance_phase(&mut self.lrun_siren_lfo, 1.45, inv_sr);
            let sweep = if sl < 0.5 { sl * 2.0 } else { 2.0 - sl * 2.0 };
            let siren_f = 640.0 + 300.0 * sweep;
            let siren_raw = saw01(advance_phase(&mut self.lrun_siren_p, siren_f, inv_sr)) * 0.35
                + sine01((self.lrun_siren_p * 1.0).fract()) * 0.35;
            if update_ctrl {
                self.lrun_siren_bp.set_params(880.0 + sweep * 420.0, 2.2, sr);
            }
            let siren = self.lrun_siren_bp.process_bp(siren_raw) * 0.145;

            // Racing 148 BPM panic sub-bass pulse!
            let bp = advance_phase(&mut self.lrun_bass_lfo, 2.466, inv_sr);
            let benv = (1.0 - bp).powf(2.8);
            let bf = 42.0 + 48.0 * benv * benv;
            let bass = sine01(advance_phase(&mut self.lrun_bass_p, bf, inv_sr)) * benv * 0.24;
            let rush = self.lrun_rush_bp.process_bp(brown * 0.6 + pink * 0.4) * (0.14 + 0.08 * benv);

            dry_l += (siren + bass + rush) * w22;
            dry_r += (siren * 0.92 + bass + rush * 1.08) * w22;
            rev_l += siren * 0.72 * w22;
            rev_r += siren * 0.72 * w22;
        }

        // ---------------------------------------------------------------------
        // 23. The End (601): eerie -6 dB near-silence + loud CRT fan/coil whine
        // ---------------------------------------------------------------------
        let w23 = self.weights[23];
        if w23 > 0.0004 {
            // Very hushed -6 dB library bed so the CRT terminal whine dominates eerily.
            let hush = self.lend_room_lp.process(pink) * 0.022;
            let fan_mod = 0.88 + 0.12 * sine01(advance_phase(&mut self.lend_fan_lfo, 0.7, inv_sr));
            let fan = self.lend_fan_lp.process(white * 0.35 + pink * 0.65) * 0.068 * fan_mod;
            let psu = saw01(advance_phase(&mut self.lend_psu_120, 120.0, inv_sr)) * 0.028;

            // Classic harsh CRT flyback coil whine (7.86 kHz + 11.79 kHz + optional 15.72 kHz NTSC).
            let c1 = sine01(advance_phase(&mut self.lend_coil_a, 7860.0, inv_sr)) * 0.022;
            let c2 = sine01(advance_phase(&mut self.lend_coil_b, 11790.0, inv_sr)) * 0.016;
            let c3 = if sr >= 36_000.0 {
                sine01(advance_phase(&mut self.lend_coil_c, 15720.0, inv_sr)) * 0.014
            } else {
                0.0
            };
            let coil = (c1 + c2 + c3) * (0.80 + 0.20 * sine01(self.lend_psu_120).abs());

            let out_e = (hush + fan + psu + coil) * w23;
            dry_l += out_e * 0.95;
            dry_r += out_e * 1.05;
            rev_l += (fan + psu) * 0.22 * w23;
            rev_r += (fan + psu) * 0.22 * w23;
        }

        // ---------------------------------------------------------------------
        // 24. Level 3999 (Neon Arcade): uplifting retro 1980s synth arpeggio
        // ---------------------------------------------------------------------
        let w24 = self.weights[24];
        if w24 > 0.0004 {
            self.l3999_step_timer -= inv_sr;
            if self.l3999_step_timer <= 0.0 {
                self.l3999_step_timer = 0.22; // ~136 BPM eighth notes
                self.l3999_step = (self.l3999_step + 1) % 32;
                self.l3999_arp_age = 0.0;
            }
            let chord_idx = (self.l3999_step / 8) % 4;
            let note_idx = self.l3999_step % 4;
            let chord = L3999_CHORDS[chord_idx];
            let arp_f = chord[note_idx] * 2.0;

            let arp_env = (self.l3999_arp_age * 110.0).min(1.0) * (-self.l3999_arp_age * 6.2).exp();
            let arp = (pulse01(advance_phase(&mut self.l3999_arp_p, arp_f, inv_sr), 0.25) * 0.42
                + tri01(self.l3999_arp_p) * 0.48)
                * arp_env
                * 0.095;
            self.l3999_arp_age += inv_sr;

            let pad_raw = saw01(advance_phase(&mut self.l3999_pad1, chord[0], inv_sr)) * 0.16
                + saw01(advance_phase(&mut self.l3999_pad2, chord[1] * 1.004, inv_sr)) * 0.14
                + saw01(advance_phase(&mut self.l3999_pad3, chord[2] * 0.996, inv_sr)) * 0.14;
            let pad = self.l3999_pad_lp.process(pad_raw) * 0.19;
            let bass = tri01(advance_phase(&mut self.l3999_bass, chord[0] * 0.5, inv_sr)) * 0.11;

            dry_l += (pad + bass + arp * 0.72) * w24;
            dry_r += (pad + bass + arp * 1.08) * w24;
            rev_l += (pad * 0.65 + arp * 0.85) * w24;
            rev_r += (pad * 0.65 + arp * 0.85) * w24;
        }

        // ---------------------------------------------------------------------
        // Micro-Event Transient Voice Pool (drips, zaps, rain taps, ticks, bells...)
        // ---------------------------------------------------------------------
        for fx in &mut self.micro {
            if !fx.active {
                continue;
            }
            let t = fx.age;
            let u = (t / fx.dur).clamp(0.0, 1.0);
            let s = match fx.kind {
                MicroFxKind::WaterDrip => {
                    let freq = fx.f0 + (fx.f1 - fx.f0) * u * u;
                    let env = (1.0 - u).powf(2.2) * (u * 35.0).min(1.0);
                    sine01(advance_phase(&mut fx.p1, freq, inv_sr)) * env
                }
                MicroFxKind::ArcZap => {
                    let env = (t * 250.0).min(1.0) * (1.0 - u).powf(1.5);
                    let sputter = (sine01(advance_phase(&mut fx.p1, 95.0 + 30.0 * white, inv_sr)).abs() > 0.35) as i32 as f32;
                    let crack = fx.svf.process_bp(white) * (0.4 + 0.6 * sputter);
                    let buzz = pulse01(advance_phase(&mut fx.p2, fx.f1, inv_sr), 0.18) * 0.28;
                    (crack + buzz) * env
                }
                MicroFxKind::RainTap => {
                    let env = (t * 600.0).min(1.0) * (-t * 110.0).exp();
                    (fx.svf.process_bp(white) * 0.65 + sine01(advance_phase(&mut fx.p1, fx.f0, inv_sr)) * 0.35) * env
                }
                MicroFxKind::VinylPop => {
                    let env = (-t * 420.0).exp();
                    fx.svf.process_bp(white) * env
                }
                MicroFxKind::ClockTick { is_tock } => {
                    let env = (t * 900.0).min(1.0) * (-t * if is_tock { 80.0 } else { 95.0 }).exp();
                    let body = sine01(advance_phase(&mut fx.p1, fx.f1, inv_sr)) * 0.35;
                    let click = fx.svf.process_bp(white) * 0.8;
                    (body + click) * env
                }
                MicroFxKind::PhantomScrape => {
                    let env = (u * std::f32::consts::PI).sin();
                    if ((t * sr) as u32 & 31) == 0 {
                        fx.svf.set_params(fx.f0 + (fx.f1 - fx.f0) * u, 4.8, sr);
                    }
                    fx.svf.process_bp(pink * 0.7 + white * 0.3) * env
                }
                MicroFxKind::InsectClick => {
                    let burst1 = (-((t - 0.01).max(0.0)) * 220.0).exp() * (t < 0.04) as i32 as f32;
                    let burst2 = (-((t - 0.065).max(0.0)) * 220.0).exp() * (t >= 0.065 && t < 0.095) as i32 as f32;
                    let burst3 = (-((t - 0.12).max(0.0)) * 220.0).exp() * (t >= 0.12) as i32 as f32;
                    fx.svf.process_bp(white) * (burst1 + burst2 * 0.8 + burst3 * 0.65)
                }
                MicroFxKind::SchoolBell => {
                    let env = (t * 140.0).min(1.0) * (-t * 2.2).exp();
                    let rattle = 0.68 + 0.32 * sine01(advance_phase(&mut fx.p2, 18.0, inv_sr)).abs();
                    let m1 = sine01(advance_phase(&mut fx.p1, fx.f0, inv_sr)) * 0.45;
                    let m2 = sine01((fx.p1 * 2.756).fract()) * 0.25;
                    let m3 = sine01((fx.p1 * 5.404).fract()) * 0.12;
                    (m1 + m2 + m3) * env * rattle
                }
                MicroFxKind::GlassKnock => {
                    let k1 = (t < 0.14) as i32 as f32 * (-t * 28.0).exp();
                    let k2_t = (t - 0.19).max(0.0);
                    let k2 = (t >= 0.19) as i32 as f32 * (-k2_t * 24.0).exp();
                    let e = k1 + k2 * 0.85;
                    (sine01(advance_phase(&mut fx.p1, fx.f0, inv_sr)) * 0.55
                        + sine01(advance_phase(&mut fx.p2, fx.f1, inv_sr)) * 0.45
                        + fx.svf.process_bp(pink) * 0.35)
                        * e
                }
                MicroFxKind::HearthPop => {
                    let env = (-t * 185.0).exp();
                    fx.svf.process_bp(white) * env
                }
                MicroFxKind::PageTurn => {
                    let env = (u * std::f32::consts::PI).sin().powf(1.2);
                    fx.svf.process_bp(pink * 0.55 + white * 0.45) * env
                }
                MicroFxKind::BalloonSqueak => {
                    let bend = fx.f0 + (fx.f1 - fx.f0) * (u * std::f32::consts::PI).sin();
                    let stutter = 0.65 + 0.35 * sine01(advance_phase(&mut fx.p2, 24.0, inv_sr));
                    let env = (u * 20.0).min(1.0) * (1.0 - u).powf(1.2);
                    sine01(advance_phase(&mut fx.p1, bend, inv_sr)) * stutter * env
                }
            };
            let out_s = flush_denormal(s * fx.gain);
            let sl = out_s * fx.pan_l;
            let sr_out = out_s * fx.pan_r;
            dry_l += sl;
            dry_r += sr_out;
            rev_l += sl * fx.rev_send;
            rev_r += sr_out * fx.rev_send;

            fx.age += inv_sr;
            if fx.age >= fx.dur {
                fx.active = false;
            }
        }

        // ---------------------------------------------------------------------
        // Dynamic Sanity & Horror Layer (heartbeat + whisper)
        // ---------------------------------------------------------------------
        let danger = self.entity_danger;
        let hb_strength = sanity_stress.max((danger - 0.15).max(0.0) * 1.15).clamp(0.0, 1.0);

        if hb_strength > 0.01 && active_playing {
            let bpm = 58.0 + 88.0 * (danger * 0.75 + sanity_stress * 0.25).clamp(0.0, 1.0);
            let period = 60.0 / bpm;

            self.hb_timer -= inv_sr;
            if self.hb_timer <= 0.0 {
                self.hb_timer = period;
                self.hb_env1 = 1.0;
                self.hb_p1 = 0.0;
                self.hb_dub_pending = true;
                self.hb_dub_timer = (period * 0.24).clamp(0.11, 0.26);
            }
            if self.hb_dub_pending {
                self.hb_dub_timer -= inv_sr;
                if self.hb_dub_timer <= 0.0 {
                    self.hb_dub_pending = false;
                    self.hb_env2 = 0.76;
                    self.hb_p2 = 0.0;
                }
            }

            let mut hb = 0.0;
            if self.hb_env1 > 0.001 {
                let f = 34.0 + 26.0 * self.hb_env1;
                hb += sine01(advance_phase(&mut self.hb_p1, f, inv_sr)) * self.hb_env1 * self.hb_env1;
                self.hb_env1 *= (-inv_sr * 11.5).exp();
            }
            if self.hb_env2 > 0.001 {
                let f = 30.0 + 20.0 * self.hb_env2;
                hb += sine01(advance_phase(&mut self.hb_p2, f, inv_sr)) * self.hb_env2 * self.hb_env2;
                self.hb_env2 *= (-inv_sr * 15.0).exp();
            }
            let hb_out = hb * hb_strength * 0.42;
            dry_l += hb_out;
            dry_r += hb_out;
        } else {
            self.hb_env1 *= (-inv_sr * 10.0).exp();
            self.hb_env2 *= (-inv_sr * 10.0).exp();
            self.hb_dub_pending = false;
        }

        if sanity_stress > 0.02 && active_playing {
            let w_lfo1 = sine01(advance_phase(&mut self.whisper_lfo1, 0.37, inv_sr));
            let w_lfo2 = sine01(advance_phase(&mut self.whisper_lfo2, 0.53, inv_sr));
            let mod_env = 0.35 + 0.65 * sine01(advance_phase(&mut self.whisper_mod_lfo, 0.23, inv_sr)).abs();
            if update_ctrl {
                self.whisper_bp_l.set_params(1150.0 + w_lfo1 * 620.0, 5.2, sr);
                self.whisper_bp_r.set_params(1850.0 + w_lfo2 * 780.0, 5.8, sr);
            }
            let w_gain = sanity_stress.powf(1.3) * 0.14 * mod_env;
            let wl = self.whisper_bp_l.process_bp(pink) * w_gain;
            let wr = self.whisper_bp_r.process_bp(pink * 0.7 + white * 0.3) * w_gain;
            dry_l += wl * 0.6;
            dry_r += wr * 0.6;
            rev_l += wl * 0.9;
            rev_r += wr * 0.9;
        }

        // ---------------------------------------------------------------------
        // Distant atmospheric cue scheduler (12-28s)
        // ---------------------------------------------------------------------
        let mut distant_cue = None;
        if active_playing {
            self.distant_timer -= inv_sr;
            if self.distant_timer <= 0.0 {
                self.distant_timer = self.noise.range_f32(12.0, 28.0);
                distant_cue = Some(match self.noise.range_u32(3) {
                    0 => DistantCue::MetalThud,
                    1 => DistantCue::DistantScrape,
                    _ => DistantCue::BallastPop,
                });
            }
        }

        let m = self.active_mix;
        AmbienceFrame {
            dry_l: flush_denormal(dry_l * m),
            dry_r: flush_denormal(dry_r * m),
            rev_l: flush_denormal(rev_l * m),
            rev_r: flush_denormal(rev_r * m),
            distant_cue,
        }
    }
}
