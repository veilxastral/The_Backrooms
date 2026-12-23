//! Zero-dependency CC0 1.0 studio sample bank (16 kHz mono 4-bit IMA-ADPCM).
//! Decoded once at [`SampleBank::new`] so audio rendering stays allocation-free.

pub const SAMPLE_RATE_HZ: f32 = 16_000.0;

const STEP_TABLE: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];

const INDEX_TABLE: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SampleId {
    FootstepCarpetOne = 0,
    FootstepCarpetTwo,
    FootstepCarpetThree,
    FootstepConcreteOne,
    FootstepConcreteTwo,
    FootstepConcreteThree,
    FootstepWoodOne,
    FootstepWoodTwo,
    FootstepWoodThree,
    FootstepGrassOne,
    FootstepGrassTwo,
    FootstepHardOne,
    FootstepHardTwo,
    ImpactMetalHeavy,
    ImpactMetalLight,
    ImpactGlass,
    LandSoft,
    LandWood,
    ClothRustleOne,
    ClothRustleTwo,
    CorridorCreakOne,
    CorridorCreakTwo,
    DoorOpen,
    DoorClose,
    FuseLatch,
    MetalClick,
    PageFlip,
    InterfaceClick,
    FlashlightSwitchOn,
    FlashlightSwitchOff,
    WaterDrop,
    CameraShutter,
}

const SAMPLE_COUNT: usize = 32;

const RAW_CLIPS: [&[u8]; SAMPLE_COUNT] = [
    include_bytes!("Assets/Footstep_Carpet_One.adpcm"),
    include_bytes!("Assets/Footstep_Carpet_Two.adpcm"),
    include_bytes!("Assets/Footstep_Carpet_Three.adpcm"),
    include_bytes!("Assets/Footstep_Concrete_One.adpcm"),
    include_bytes!("Assets/Footstep_Concrete_Two.adpcm"),
    include_bytes!("Assets/Footstep_Concrete_Three.adpcm"),
    include_bytes!("Assets/Footstep_Wood_One.adpcm"),
    include_bytes!("Assets/Footstep_Wood_Two.adpcm"),
    include_bytes!("Assets/Footstep_Wood_Three.adpcm"),
    include_bytes!("Assets/Footstep_Grass_One.adpcm"),
    include_bytes!("Assets/Footstep_Grass_Two.adpcm"),
    include_bytes!("Assets/Footstep_Hard_One.adpcm"),
    include_bytes!("Assets/Footstep_Hard_Two.adpcm"),
    include_bytes!("Assets/Impact_Metal_Heavy_One.adpcm"),
    include_bytes!("Assets/Impact_Metal_Light_One.adpcm"),
    include_bytes!("Assets/Impact_Glass_One.adpcm"),
    include_bytes!("Assets/Land_Soft_One.adpcm"),
    include_bytes!("Assets/Land_Wood_One.adpcm"),
    include_bytes!("Assets/Cloth_Rustle_One.adpcm"),
    include_bytes!("Assets/Cloth_Rustle_Two.adpcm"),
    include_bytes!("Assets/Corridor_Creak_One.adpcm"),
    include_bytes!("Assets/Corridor_Creak_Two.adpcm"),
    include_bytes!("Assets/Door_Open_One.adpcm"),
    include_bytes!("Assets/Door_Close_One.adpcm"),
    include_bytes!("Assets/Fuse_Latch_One.adpcm"),
    include_bytes!("Assets/Metal_Click_One.adpcm"),
    include_bytes!("Assets/Page_Flip_One.adpcm"),
    include_bytes!("Assets/Interface_Click_One.adpcm"),
    include_bytes!("Assets/Flashlight_Switch_On.adpcm"),
    include_bytes!("Assets/Flashlight_Switch_Off.adpcm"),
    include_bytes!("Assets/Water_Drop_One.adpcm"),
    include_bytes!("Assets/Camera_Shutter_One.adpcm"),
];

pub struct SampleBank {
    clips: Vec<Vec<f32>>,
}

impl SampleBank {
    pub fn load_embedded() -> Self {
        let clips = RAW_CLIPS.iter().map(|bytes| decode_ima_adpcm(bytes)).collect();
        Self { clips }
    }

    #[inline]
    pub fn sample_linear(&self, id: SampleId, pos: f32) -> f32 {
        let data = &self.clips[id as usize];
        if pos < 0.0 || data.is_empty() {
            return 0.0;
        }
        let idx = pos as usize;
        if idx >= data.len() {
            return 0.0;
        }
        let frac = pos - idx as f32;
        let s0 = data[idx];
        let s1 = data.get(idx + 1).copied().unwrap_or(0.0);
        s0 + (s1 - s0) * frac
    }

    #[inline]
    pub fn duration_sec(&self, id: SampleId) -> f32 {
        self.clips[id as usize].len() as f32 / SAMPLE_RATE_HZ
    }
}

fn decode_ima_adpcm(bytes: &[u8]) -> Vec<f32> {
    let mut out = Vec::with_capacity(bytes.len() * 2);
    let mut predictor: i32 = 0;
    let mut step_index: i32 = 0;

    for &b in bytes {
        for nibble in [b & 0x0F, (b >> 4) & 0x0F] {
            let step = STEP_TABLE[step_index as usize];
            let mut diff = step >> 3;
            if (nibble & 4) != 0 {
                diff += step;
            }
            if (nibble & 2) != 0 {
                diff += step >> 1;
            }
            if (nibble & 1) != 0 {
                diff += step >> 2;
            }
            if (nibble & 8) != 0 {
                predictor -= diff;
            } else {
                predictor += diff;
            }
            predictor = predictor.clamp(-32768, 32767);
            step_index = (step_index + INDEX_TABLE[nibble as usize]).clamp(0, 88);
            out.push(predictor as f32 / 32768.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_samples_decode_cleanly_without_nan() {
        let bank = SampleBank::load_embedded();
        assert_eq!(bank.clips.len(), SAMPLE_COUNT);
        for (i, clip) in bank.clips.iter().enumerate() {
            assert!(!clip.is_empty(), "clip {i} decoded empty");
            let max_abs = clip.iter().fold(0.0f32, |m, &x| {
                assert!(x.is_finite(), "clip {i} contains NaN/inf");
                m.max(x.abs())
            });
            assert!(max_abs > 0.10, "clip {i} peak too low: {max_abs}");
        }
    }
}
