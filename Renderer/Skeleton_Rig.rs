//! Hierarchical skeletal rigging & procedural/keyframed animation clip evaluator.
//!
//! Coordinate convention matching `backrooms_core::math::Mat4`:
//! - Character local forward is `-Z`, right is `+X`, up is `+Y`.
//! - `rotate_x(+θ)`: tilts an upward (`+Y`) bone BACKWARD (`+Z`) and swings a hanging (`-Y`) bone FORWARD (`-Z`).
//! - `rotate_x(-θ)`: leans an upward (`+Y`) bone FORWARD (`-Z`) and bends a knee (`-Y`) BACKWARD (`+Z`).
//! - `rotate_z(+θ)`: tilts `+Y` toward `-X` and abducts hanging `-Y` toward `+X`.

use backrooms_core::math::Mat4;
use backrooms_core::proto::EntityAiState;
use std::f32::consts::{PI, TAU};

/// Right-handed Z-axis rotation matrix (column-major).
#[inline]
pub fn rotate_z(rad: f32) -> Mat4 {
    let c = rad.cos();
    let s = rad.sin();
    Mat4([
        c, s, 0.0, 0.0, //
        -s, c, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0, //
    ])
}

#[inline]
pub fn trs(pos: [f32; 3], rot: [f32; 3], scale: [f32; 3]) -> Mat4 {
    Mat4::translation(pos[0], pos[1], pos[2])
        .mul(Mat4::rotate_y(rot[1]))
        .mul(Mat4::rotate_x(rot[0]))
        .mul(rotate_z(rot[2]))
        .mul(Mat4::scale(scale[0], scale[1], scale[2]))
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerpf(a[0], b[0], t), lerpf(a[1], b[1], t), lerpf(a[2], b[2], t)]
}

/// Local TRS transform relative to a bone's parent joint.
#[derive(Clone, Copy, Debug)]
pub struct JointTransform {
    pub pos: [f32; 3],
    pub rot: [f32; 3], // Euler XYZ applied as Y * X * Z
    pub scale: [f32; 3],
}

impl Default for JointTransform {
    fn default() -> Self {
        Self {
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        }
    }
}

impl JointTransform {
    pub fn from_pos_rot(pos: [f32; 3], rot: [f32; 3]) -> Self {
        Self {
            pos,
            rot,
            scale: [1.0, 1.0, 1.0],
        }
    }

    pub fn blend(a: Self, b: Self, t: f32) -> Self {
        let w = smoothstep(0.0, 1.0, t);
        Self {
            pos: lerp3(a.pos, b.pos, w),
            rot: lerp3(a.rot, b.rot, w),
            scale: lerp3(a.scale, b.scale, w),
        }
    }

    #[inline]
    pub fn to_matrix(self) -> Mat4 {
        trs(self.pos, self.rot, self.scale)
    }
}

/// Generic parent-indexed bone node inside a `Skeleton`.
#[derive(Clone, Debug)]
pub struct RigNode {
    pub name: &'static str,
    pub parent: Option<usize>,
    pub rest: JointTransform,
}

/// Generic hierarchical skeleton evaluator (Root -> Pelvis -> Spine -> ...).
#[derive(Clone, Debug)]
pub struct Skeleton {
    pub nodes: Vec<RigNode>,
}

impl Skeleton {
    pub fn new(nodes: Vec<RigNode>) -> Self {
        Self { nodes }
    }

    /// Evaluates world-space transforms for every node in parent-before-child topological order.
    pub fn evaluate(&self, deltas: &[JointTransform], world_root: Mat4) -> Vec<Mat4> {
        let mut out: Vec<Mat4> = Vec::with_capacity(self.nodes.len());
        for (i, node) in self.nodes.iter().enumerate() {
            let d = deltas.get(i).copied().unwrap_or_default();
            let local = JointTransform {
                pos: [
                    node.rest.pos[0] + d.pos[0],
                    node.rest.pos[1] + d.pos[1],
                    node.rest.pos[2] + d.pos[2],
                ],
                rot: [
                    node.rest.rot[0] + d.rot[0],
                    node.rest.rot[1] + d.rot[1],
                    node.rest.rot[2] + d.rot[2],
                ],
                scale: [
                    node.rest.scale[0] * d.scale[0],
                    node.rest.scale[1] * d.scale[1],
                    node.rest.scale[2] * d.scale[2],
                ],
            };
            let mat = local.to_matrix();
            let world = match node.parent {
                Some(p) if p < out.len() => out[p].mul(mat),
                _ => world_root.mul(mat),
            };
            out.push(world);
        }
        out
    }
}

/// Canonical animation clip identifiers shared by players & entities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimClip {
    Idle,
    Walk,
    Sprint,
    Crouch,
    Jump,
    Fall,
    Land,
    Stalk,
    Chase,
    Retreat,
    Downed,
}

impl AnimClip {
    pub fn from_ai_state(state: EntityAiState) -> Self {
        match state {
            EntityAiState::Patrol | EntityAiState::Search => AnimClip::Walk,
            EntityAiState::Investigate | EntityAiState::Stalk => AnimClip::Stalk,
            EntityAiState::Chase => AnimClip::Chase,
            EntityAiState::Retreat => AnimClip::Retreat,
        }
    }
}

/// Pose parameters describing a humanoid skeleton before matrix evaluation.
#[derive(Clone, Copy, Debug, Default)]
pub struct HumanoidPose {
    pub pelvis_pos: [f32; 3],
    pub pelvis_rot: [f32; 3],
    pub spine_rot: [f32; 3],
    pub chest_rot: [f32; 3],
    pub neck_rot: [f32; 3],
    pub head_rot: [f32; 3],
    pub l_clavicle_rot: [f32; 3],
    pub r_clavicle_rot: [f32; 3],
    pub l_arm_rot: [f32; 3],
    pub l_forearm_rot: [f32; 3],
    pub l_hand_rot: [f32; 3],
    pub r_arm_rot: [f32; 3],
    pub r_forearm_rot: [f32; 3],
    pub r_hand_rot: [f32; 3],
    pub l_thigh_rot: [f32; 3],
    pub l_shin_rot: [f32; 3],
    pub l_foot_rot: [f32; 3],
    pub r_thigh_rot: [f32; 3],
    pub r_shin_rot: [f32; 3],
    pub r_foot_rot: [f32; 3],
}

impl HumanoidPose {
    pub fn blend(a: Self, b: Self, t: f32) -> Self {
        let w = smoothstep(0.0, 1.0, t);
        Self {
            pelvis_pos: lerp3(a.pelvis_pos, b.pelvis_pos, w),
            pelvis_rot: lerp3(a.pelvis_rot, b.pelvis_rot, w),
            spine_rot: lerp3(a.spine_rot, b.spine_rot, w),
            chest_rot: lerp3(a.chest_rot, b.chest_rot, w),
            neck_rot: lerp3(a.neck_rot, b.neck_rot, w),
            head_rot: lerp3(a.head_rot, b.head_rot, w),
            l_clavicle_rot: lerp3(a.l_clavicle_rot, b.l_clavicle_rot, w),
            r_clavicle_rot: lerp3(a.r_clavicle_rot, b.r_clavicle_rot, w),
            l_arm_rot: lerp3(a.l_arm_rot, b.l_arm_rot, w),
            l_forearm_rot: lerp3(a.l_forearm_rot, b.l_forearm_rot, w),
            l_hand_rot: lerp3(a.l_hand_rot, b.l_hand_rot, w),
            r_arm_rot: lerp3(a.r_arm_rot, b.r_arm_rot, w),
            r_forearm_rot: lerp3(a.r_forearm_rot, b.r_forearm_rot, w),
            r_hand_rot: lerp3(a.r_hand_rot, b.r_hand_rot, w),
            l_thigh_rot: lerp3(a.l_thigh_rot, b.l_thigh_rot, w),
            l_shin_rot: lerp3(a.l_shin_rot, b.l_shin_rot, w),
            l_foot_rot: lerp3(a.l_foot_rot, b.l_foot_rot, w),
            r_thigh_rot: lerp3(a.r_thigh_rot, b.r_thigh_rot, w),
            r_shin_rot: lerp3(a.r_shin_rot, b.r_shin_rot, w),
            r_foot_rot: lerp3(a.r_foot_rot, b.r_foot_rot, w),
        }
    }
}

/// Evaluate a smooth procedural + keyframed humanoid animation clip.
/// `phase` is stride/cycle radians; `time_sec` drives subtle secondary breathing & look drift.
pub fn sample_humanoid_clip(clip: AnimClip, phase: f32, time_sec: f32, seed: f32) -> HumanoidPose {
    let breath = (time_sec * 1.65 + seed).sin();
    let look_y = (time_sec * 0.55 + seed * 1.7).sin() * 0.14;
    let look_x = (time_sec * 0.37 + seed * 2.3).cos() * 0.05;
    let s = phase.sin();
    let c = phase.cos();
    let s2 = (phase * 2.0).sin();
    let l_lift = (s.max(0.0)).powf(0.8);
    let r_lift = ((-s).max(0.0)).powf(0.8);

    match clip {
        AnimClip::Idle => HumanoidPose {
            pelvis_pos: [(time_sec * 0.7 + seed).sin() * 0.015, breath * 0.008, 0.0],
            pelvis_rot: [0.0, (time_sec * 0.7 + seed).sin() * 0.03, (time_sec * 0.6 + seed).cos() * 0.02],
            spine_rot: [-0.03 + breath * 0.018, 0.0, 0.0],
            chest_rot: [-0.02 + breath * 0.025, -look_y * 0.25, 0.0],
            neck_rot: [0.03 + look_x * 0.4, look_y * 0.45, 0.0],
            head_rot: [look_x, look_y * 0.55, (time_sec * 0.45 + seed).sin() * 0.03],
            l_clavicle_rot: [0.0, 0.0, -breath * 0.03],
            r_clavicle_rot: [0.0, 0.0, breath * 0.03],
            l_arm_rot: [0.04 + breath * 0.02, 0.0, -0.09],
            l_forearm_rot: [0.18 + breath * 0.03, 0.0, 0.0],
            l_hand_rot: [0.0, 0.0, 0.04],
            r_arm_rot: [0.04 - breath * 0.02, 0.0, 0.09],
            r_forearm_rot: [0.18 + breath * 0.03, 0.0, 0.0],
            r_hand_rot: [0.0, 0.0, -0.04],
            l_thigh_rot: [0.02, 0.0, -0.02],
            l_shin_rot: [-0.04, 0.0, 0.0],
            l_foot_rot: [0.02, 0.0, 0.0],
            r_thigh_rot: [-0.02, 0.0, 0.02],
            r_shin_rot: [-0.04, 0.0, 0.0],
            r_foot_rot: [0.04, 0.0, 0.0],
        },
        AnimClip::Walk => {
            let stride = 0.52;
            HumanoidPose {
                pelvis_pos: [s * 0.022, s2.abs() * 0.036, 0.0],
                pelvis_rot: [-0.02, s * 0.09, c * 0.035],
                spine_rot: [-0.05, -s * 0.06, -c * 0.025],
                chest_rot: [-0.03 + breath * 0.015, -s * 0.11, -c * 0.018],
                neck_rot: [0.03, s * 0.07, 0.0],
                head_rot: [0.02 + look_x * 0.4, s * 0.06 + look_y * 0.4, 0.0],
                l_clavicle_rot: [0.0, s * 0.05, 0.0],
                r_clavicle_rot: [0.0, s * 0.05, 0.0],
                l_arm_rot: [-s * 0.44, 0.0, -0.09],
                l_forearm_rot: [0.22 + (-s).max(0.0) * 0.34, 0.0, 0.0],
                l_hand_rot: [0.04, 0.0, 0.0],
                r_arm_rot: [s * 0.44, 0.0, 0.09],
                r_forearm_rot: [0.22 + s.max(0.0) * 0.34, 0.0, 0.0],
                r_hand_rot: [0.04, 0.0, 0.0],
                l_thigh_rot: [s * stride, 0.0, -0.02],
                l_shin_rot: [-0.06 - l_lift * 0.58 - (c.max(0.0)) * 0.14, 0.0, 0.0],
                l_foot_rot: [0.16 * l_lift - 0.10 * r_lift, 0.0, 0.0],
                r_thigh_rot: [-s * stride, 0.0, 0.02],
                r_shin_rot: [-0.06 - r_lift * 0.58 - ((-c).max(0.0)) * 0.14, 0.0, 0.0],
                r_foot_rot: [0.16 * r_lift - 0.10 * l_lift, 0.0, 0.0],
            }
        }
        AnimClip::Sprint => {
            let stride = 0.86;
            HumanoidPose {
                pelvis_pos: [s * 0.03, (s2).sin().abs() * 0.075 - 0.03, -0.04],
                pelvis_rot: [-0.14, s * 0.15, c * 0.055],
                spine_rot: [-0.16, -s * 0.12, -c * 0.03],
                chest_rot: [-0.12, -s * 0.18, -c * 0.02],
                neck_rot: [0.16, s * 0.08, 0.0],
                head_rot: [0.14, s * 0.06, 0.0],
                l_clavicle_rot: [0.0, s * 0.09, -0.04],
                r_clavicle_rot: [0.0, s * 0.09, 0.04],
                l_arm_rot: [-s * 0.92 + 0.12, 0.0, -0.14],
                l_forearm_rot: [1.18 + (-s).max(0.0) * 0.25, 0.0, 0.0],
                l_hand_rot: [0.10, 0.0, 0.0],
                r_arm_rot: [s * 0.92 + 0.12, 0.0, 0.14],
                r_forearm_rot: [1.18 + s.max(0.0) * 0.25, 0.0, 0.0],
                r_hand_rot: [0.10, 0.0, 0.0],
                l_thigh_rot: [s * stride + 0.18, 0.0, -0.02],
                l_shin_rot: [-0.12 - l_lift * 1.05, 0.0, 0.0],
                l_foot_rot: [0.22 * l_lift - 0.24 * r_lift, 0.0, 0.0],
                r_thigh_rot: [-s * stride + 0.18, 0.0, 0.02],
                r_shin_rot: [-0.12 - r_lift * 1.05, 0.0, 0.0],
                r_foot_rot: [0.22 * r_lift - 0.24 * l_lift, 0.0, 0.0],
            }
        }
        AnimClip::Crouch => {
            let cs = s * 0.5;
            HumanoidPose {
                pelvis_pos: [cs * 0.02, -0.26 + (phase * 2.0).sin().abs() * 0.02, 0.06],
                pelvis_rot: [-0.18, cs * 0.08, c * 0.03],
                spine_rot: [-0.22 + breath * 0.02, -cs * 0.06, 0.0],
                chest_rot: [-0.18, -cs * 0.08, 0.0],
                neck_rot: [0.24, look_y * 0.5, 0.0],
                head_rot: [0.20 + look_x * 0.6, look_y * 0.6, 0.06 * (time_sec * 0.8 + seed).sin()],
                l_clavicle_rot: [0.0, 0.0, -0.05],
                r_clavicle_rot: [0.0, 0.0, 0.05],
                l_arm_rot: [0.28 - cs * 0.35, 0.0, -0.18],
                l_forearm_rot: [0.72, 0.0, 0.0],
                l_hand_rot: [0.0, 0.0, 0.0],
                r_arm_rot: [0.28 + cs * 0.35, 0.0, 0.18],
                r_forearm_rot: [0.72, 0.0, 0.0],
                r_hand_rot: [0.0, 0.0, 0.0],
                l_thigh_rot: [0.58 + cs * 0.45, 0.0, -0.04],
                l_shin_rot: [-0.95 - l_lift * 0.25, 0.0, 0.0],
                l_foot_rot: [0.38, 0.0, 0.0],
                r_thigh_rot: [0.58 - cs * 0.45, 0.0, 0.04],
                r_shin_rot: [-0.95 - r_lift * 0.25, 0.0, 0.0],
                r_foot_rot: [0.38, 0.0, 0.0],
            }
        }
        AnimClip::Jump => HumanoidPose {
            pelvis_pos: [0.0, 0.04, -0.02],
            pelvis_rot: [-0.08, 0.0, 0.0],
            spine_rot: [-0.10 + breath * 0.015, 0.0, 0.0],
            chest_rot: [-0.08, 0.0, 0.0],
            neck_rot: [0.08, look_y * 0.25, 0.0],
            head_rot: [0.10, look_y * 0.25, 0.0],
            l_clavicle_rot: [0.0, 0.0, 0.14],
            r_clavicle_rot: [0.0, 0.0, -0.14],
            l_arm_rot: [1.42 + breath * 0.04, 0.0, -0.34],
            l_forearm_rot: [0.68, 0.0, 0.0],
            l_hand_rot: [0.08, 0.0, 0.0],
            r_arm_rot: [1.28 - breath * 0.04, 0.0, 0.34],
            r_forearm_rot: [0.72, 0.0, 0.0],
            r_hand_rot: [0.08, 0.0, 0.0],
            l_thigh_rot: [0.68, 0.0, -0.06],
            l_shin_rot: [-0.96, 0.0, 0.0],
            l_foot_rot: [0.36, 0.0, 0.0],
            r_thigh_rot: [0.24, 0.0, 0.06],
            r_shin_rot: [-0.62, 0.0, 0.0],
            r_foot_rot: [-0.18, 0.0, 0.0],
        },
        AnimClip::Fall => {
            let fl = (time_sec * 8.5 + seed).sin();
            HumanoidPose {
                pelvis_pos: [fl * 0.015, -0.04, 0.02],
                pelvis_rot: [-0.12, fl * 0.03, fl * 0.02],
                spine_rot: [-0.14, 0.0, -fl * 0.02],
                chest_rot: [-0.10, 0.0, 0.0],
                neck_rot: [0.12, 0.0, 0.0],
                head_rot: [-0.10, look_y * 0.30, 0.0],
                l_clavicle_rot: [0.0, 0.0, 0.16],
                r_clavicle_rot: [0.0, 0.0, -0.16],
                l_arm_rot: [0.76 + fl * 0.08, 0.0, -0.82],
                l_forearm_rot: [0.54, 0.0, 0.0],
                l_hand_rot: [-0.06, 0.0, 0.0],
                r_arm_rot: [0.72 - fl * 0.08, 0.0, 0.82],
                r_forearm_rot: [0.58, 0.0, 0.0],
                r_hand_rot: [-0.06, 0.0, 0.0],
                l_thigh_rot: [0.34, 0.0, -0.09],
                l_shin_rot: [-0.42, 0.0, 0.0],
                l_foot_rot: [-0.12, 0.0, 0.0],
                r_thigh_rot: [0.18, 0.0, 0.09],
                r_shin_rot: [-0.30, 0.0, 0.0],
                r_foot_rot: [-0.16, 0.0, 0.0],
            }
        }
        AnimClip::Land => HumanoidPose {
            pelvis_pos: [0.0, -0.28, 0.05],
            pelvis_rot: [-0.20, 0.0, 0.0],
            spine_rot: [-0.26, 0.0, 0.0],
            chest_rot: [-0.20, 0.0, 0.0],
            neck_rot: [0.24, 0.0, 0.0],
            head_rot: [0.22, 0.0, 0.0],
            l_clavicle_rot: [0.0, 0.0, -0.06],
            r_clavicle_rot: [0.0, 0.0, 0.06],
            l_arm_rot: [0.42, 0.0, -0.34],
            l_forearm_rot: [0.64, 0.0, 0.0],
            l_hand_rot: [0.0, 0.0, 0.0],
            r_arm_rot: [0.42, 0.0, 0.34],
            r_forearm_rot: [0.64, 0.0, 0.0],
            r_hand_rot: [0.0, 0.0, 0.0],
            l_thigh_rot: [0.68, 0.0, -0.06],
            l_shin_rot: [-1.10, 0.0, 0.0],
            l_foot_rot: [0.42, 0.0, 0.0],
            r_thigh_rot: [0.64, 0.0, 0.06],
            r_shin_rot: [-1.06, 0.0, 0.0],
            r_foot_rot: [0.42, 0.0, 0.0],
        },
        AnimClip::Stalk => {
            let twitch = (time_sec * 7.4 + seed * 3.1).sin() * (time_sec * 11.3 + seed).cos();
            HumanoidPose {
                pelvis_pos: [s * 0.03, -0.10 + s2.abs() * 0.03, 0.0],
                pelvis_rot: [-0.12, s * 0.12, c * 0.04],
                spine_rot: [-0.20, -s * 0.10, twitch * 0.05],
                chest_rot: [-0.16, -s * 0.14, 0.06],
                neck_rot: [0.16, look_y * 0.6, -0.14 + twitch * 0.16],
                head_rot: [0.12 + twitch * 0.08, twitch * 0.12, -0.18],
                l_clavicle_rot: [0.0, 0.12, -0.10],
                r_clavicle_rot: [0.0, -0.12, 0.10],
                l_arm_rot: [0.58 - s * 0.28, 0.0, -0.34],
                l_forearm_rot: [0.48 + (-s).max(0.0) * 0.22, 0.0, 0.0],
                l_hand_rot: [0.22, 0.0, 0.0],
                r_arm_rot: [0.58 + s * 0.28, 0.0, 0.34],
                r_forearm_rot: [0.48 + s.max(0.0) * 0.22, 0.0, 0.0],
                r_hand_rot: [0.22, 0.0, 0.0],
                l_thigh_rot: [0.28 + s * 0.44, 0.0, -0.05],
                l_shin_rot: [-0.46 - l_lift * 0.45, 0.0, 0.0],
                l_foot_rot: [0.18, 0.0, 0.0],
                r_thigh_rot: [0.28 - s * 0.44, 0.0, 0.05],
                r_shin_rot: [-0.46 - r_lift * 0.45, 0.0, 0.0],
                r_foot_rot: [0.18, 0.0, 0.0],
            }
        }
        AnimClip::Chase => {
            let tw1 = (time_sec * 16.5 + seed * 5.7).sin();
            let tw2 = (time_sec * 23.1 + seed * 1.9).cos();
            HumanoidPose {
                pelvis_pos: [s * 0.05, -0.06 + s2.abs() * 0.09, -0.05],
                pelvis_rot: [-0.22, s * 0.20, c * 0.09],
                spine_rot: [-0.26, -s * 0.16, tw1 * 0.07],
                chest_rot: [-0.18, -s * 0.22, tw2 * 0.06],
                neck_rot: [0.22, tw2 * 0.14, tw1 * 0.22],
                head_rot: [0.18 + tw1 * 0.12, tw2 * 0.16, -0.22 + tw1 * 0.18],
                l_clavicle_rot: [0.0, 0.18, -0.14],
                r_clavicle_rot: [0.0, -0.18, 0.14],
                l_arm_rot: [1.05 - s * 0.56, 0.14, -0.44 + tw1 * 0.10],
                l_forearm_rot: [0.42 + (-s).max(0.0) * 0.35, 0.0, 0.0],
                l_hand_rot: [0.32, 0.0, 0.0],
                r_arm_rot: [1.05 + s * 0.56, -0.14, 0.44 + tw2 * 0.10],
                r_forearm_rot: [0.42 + s.max(0.0) * 0.35, 0.0, 0.0],
                r_hand_rot: [0.32, 0.0, 0.0],
                l_thigh_rot: [0.36 + s * 0.78, 0.0, -0.06],
                l_shin_rot: [-0.36 - l_lift * 0.88, 0.0, 0.0],
                l_foot_rot: [0.20 * l_lift - 0.18 * r_lift, 0.0, 0.0],
                r_thigh_rot: [0.36 - s * 0.78, 0.0, 0.06],
                r_shin_rot: [-0.36 - r_lift * 0.88, 0.0, 0.0],
                r_foot_rot: [0.20 * r_lift - 0.18 * l_lift, 0.0, 0.0],
            }
        }
        AnimClip::Retreat => HumanoidPose {
            pelvis_pos: [0.0, -0.10 + s2.abs() * 0.03, 0.05],
            pelvis_rot: [0.10, -s * 0.10, 0.0],
            spine_rot: [0.16, s * 0.08, 0.0],
            chest_rot: [0.12, 0.12, 0.0],
            neck_rot: [-0.10, -0.14, 0.08],
            head_rot: [-0.08, -0.18, 0.10],
            l_clavicle_rot: [0.0, -0.12, 0.0],
            r_clavicle_rot: [0.0, 0.12, 0.0],
            l_arm_rot: [1.32, 0.38, 0.12],
            l_forearm_rot: [1.22, 0.0, -0.25],
            l_hand_rot: [-0.25, 0.0, 0.0],
            r_arm_rot: [1.28, -0.38, -0.12],
            r_forearm_rot: [1.18, 0.0, 0.25],
            r_hand_rot: [-0.25, 0.0, 0.0],
            l_thigh_rot: [-s * 0.42, 0.0, -0.05],
            l_shin_rot: [-0.22 - r_lift * 0.4, 0.0, 0.0],
            l_foot_rot: [0.12, 0.0, 0.0],
            r_thigh_rot: [s * 0.42, 0.0, 0.05],
            r_shin_rot: [-0.22 - l_lift * 0.4, 0.0, 0.0],
            r_foot_rot: [0.12, 0.0, 0.0],
        },
        AnimClip::Downed => {
            let heave = (time_sec * 1.15 + seed).sin();
            HumanoidPose {
                pelvis_pos: [0.0, 0.16, 0.0],
                pelvis_rot: [-1.46, 0.0, 0.10],
                spine_rot: [0.08 + heave * 0.035, 0.0, -0.08],
                chest_rot: [0.10 + heave * 0.045, 0.0, -0.04],
                neck_rot: [0.22, 0.28, 0.0],
                head_rot: [0.14 + heave * 0.03, 0.34, 0.16],
                l_clavicle_rot: [0.0, 0.0, 0.0],
                r_clavicle_rot: [0.0, 0.0, 0.0],
                l_arm_rot: [0.42, 0.0, -0.52],
                l_forearm_rot: [0.35, 0.0, 0.0],
                l_hand_rot: [0.0, 0.0, 0.0],
                r_arm_rot: [0.68, 0.0, 0.64],
                r_forearm_rot: [0.28, 0.0, 0.0],
                r_hand_rot: [0.0, 0.0, 0.0],
                l_thigh_rot: [0.16, 0.0, -0.14],
                l_shin_rot: [-0.28, 0.0, 0.0],
                l_foot_rot: [0.12, 0.0, 0.0],
                r_thigh_rot: [0.32, 0.0, 0.22],
                r_shin_rot: [-0.52, 0.0, 0.0],
                r_foot_rot: [0.20, 0.0, 0.0],
            }
        }
    }
}

/// Smoothly cross-blends Hazmat Explorer locomotion across Idle, Walk, Sprint, Crouch,
/// Jump/Fall airtime, Landing compression dip, and Downed override.
#[allow(clippy::too_many_arguments)]
pub fn sample_hazmat_locomotion(
    phase: f32,
    speed: f32,
    sprinting: bool,
    crouch_blend: f32,
    air_factor: f32,
    vy: f32,
    land_dip: f32,
    downed: bool,
    time_sec: f32,
    seed: f32,
) -> HumanoidPose {
    if downed {
        return sample_humanoid_clip(AnimClip::Downed, phase, time_sec, seed);
    }

    let walk_w = smoothstep(0.12, 2.35, speed);
    let sprint_w = if sprinting {
        smoothstep(2.0, 4.3, speed)
    } else {
        0.0
    };
    let idle_pose = sample_humanoid_clip(AnimClip::Idle, phase, time_sec, seed);
    let walk_pose = sample_humanoid_clip(AnimClip::Walk, phase, time_sec, seed);
    let sprint_pose = sample_humanoid_clip(AnimClip::Sprint, phase, time_sec, seed);
    let mut pose = HumanoidPose::blend(idle_pose, walk_pose, walk_w);
    if sprint_w > 0.001 {
        pose = HumanoidPose::blend(pose, sprint_pose, sprint_w);
    }

    let crouch_w = crouch_blend.clamp(0.0, 1.0);
    if crouch_w > 0.001 {
        let crouch_pose = sample_humanoid_clip(AnimClip::Crouch, phase, time_sec, seed);
        pose = HumanoidPose::blend(pose, crouch_pose, crouch_w);
    }

    let land_w = land_dip.clamp(0.0, 1.0);
    if land_w > 0.001 {
        let land_pose = sample_humanoid_clip(AnimClip::Land, phase, time_sec, seed);
        pose = HumanoidPose::blend(pose, land_pose, land_w * 0.85);
    }

    let air_w = air_factor.clamp(0.0, 1.0);
    if air_w > 0.001 {
        let jump_pose = sample_humanoid_clip(AnimClip::Jump, phase, time_sec, seed);
        let fall_pose = sample_humanoid_clip(AnimClip::Fall, phase, time_sec, seed);
        // Smooth transition across jump apex: rising vy >= +1.8 is Jump, descending vy <= -1.8 is Fall.
        let fall_t = 1.0 - smoothstep(-1.8, 1.8, vy);
        let air_pose = HumanoidPose::blend(jump_pose, fall_pose, fall_t);
        pose = HumanoidPose::blend(pose, air_pose, air_w);
    }

    pose
}

/// Bone proportions for a humanoid character rig (meters).
#[derive(Clone, Copy, Debug)]
pub struct HumanoidDimensions {
    pub hip_y: f32,
    pub hip_half_w: f32,
    pub thigh_len: f32,
    pub shin_len: f32,
    pub spine_len: f32,
    pub chest_len: f32,
    pub neck_len: f32,
    pub shoulder_half_w: f32,
    pub upper_arm_len: f32,
    pub forearm_len: f32,
}

impl HumanoidDimensions {
    pub const HAZMAT: Self = Self {
        hip_y: 0.90,
        hip_half_w: 0.13,
        thigh_len: 0.44,
        shin_len: 0.42,
        spine_len: 0.26,
        chest_len: 0.30,
        neck_len: 0.10,
        shoulder_half_w: 0.26,
        upper_arm_len: 0.30,
        forearm_len: 0.28,
    };

    pub const BACTERIA: Self = Self {
        hip_y: 1.54,
        hip_half_w: 0.17,
        thigh_len: 0.78,
        shin_len: 0.76,
        spine_len: 0.40,
        chest_len: 0.46,
        neck_len: 0.14,
        shoulder_half_w: 0.30,
        upper_arm_len: 0.76,
        forearm_len: 0.90,
    };

    pub const PARTYGOER: Self = Self {
        hip_y: 1.02,
        hip_half_w: 0.14,
        thigh_len: 0.52,
        shin_len: 0.48,
        spine_len: 0.30,
        chest_len: 0.34,
        neck_len: 0.13,
        shoulder_half_w: 0.26,
        upper_arm_len: 0.46,
        forearm_len: 0.44,
    };

    pub const SKIN_STEALER: Self = Self {
        hip_y: 0.96,
        hip_half_w: 0.16,
        thigh_len: 0.48,
        shin_len: 0.46,
        spine_len: 0.30,
        chest_len: 0.36,
        neck_len: 0.11,
        shoulder_half_w: 0.31,
        upper_arm_len: 0.40,
        forearm_len: 0.42,
    };
}

/// World-space evaluated hierarchical bone transforms for a humanoid rig.
#[derive(Clone, Copy, Debug)]
pub struct HumanoidWorldRig {
    pub root: Mat4,
    pub pelvis: Mat4,
    pub spine: Mat4,
    pub chest: Mat4,
    pub neck: Mat4,
    pub head: Mat4,
    pub l_clavicle: Mat4,
    pub l_upper_arm: Mat4,
    pub l_forearm: Mat4,
    pub l_hand: Mat4,
    pub r_clavicle: Mat4,
    pub r_upper_arm: Mat4,
    pub r_forearm: Mat4,
    pub r_hand: Mat4,
    pub l_thigh: Mat4,
    pub l_shin: Mat4,
    pub l_foot: Mat4,
    pub r_thigh: Mat4,
    pub r_shin: Mat4,
    pub r_foot: Mat4,
}

/// Evaluates `Root -> Pelvis -> Spine -> Chest -> Neck -> Head`, clavicles/arms/hands, and legs/feet.
pub fn eval_humanoid_rig(root: Mat4, dim: &HumanoidDimensions, pose: &HumanoidPose) -> HumanoidWorldRig {
    let pelvis = root.mul(trs(
        [pose.pelvis_pos[0], dim.hip_y + pose.pelvis_pos[1], pose.pelvis_pos[2]],
        pose.pelvis_rot,
        [1.0, 1.0, 1.0],
    ));
    let spine = pelvis.mul(trs([0.0, dim.spine_len, 0.0], pose.spine_rot, [1.0, 1.0, 1.0]));
    let chest = spine.mul(trs([0.0, dim.chest_len, 0.0], pose.chest_rot, [1.0, 1.0, 1.0]));
    let neck = chest.mul(trs([0.0, dim.neck_len, 0.0], pose.neck_rot, [1.0, 1.0, 1.0]));
    let head = neck.mul(trs([0.0, 0.09, 0.0], pose.head_rot, [1.0, 1.0, 1.0]));

    let l_clavicle = chest.mul(trs([-dim.shoulder_half_w * 0.45, -0.02, 0.0], pose.l_clavicle_rot, [1.0, 1.0, 1.0]));
    let l_upper_arm = l_clavicle.mul(trs([-dim.shoulder_half_w * 0.55, -0.03, 0.0], pose.l_arm_rot, [1.0, 1.0, 1.0]));
    let l_forearm = l_upper_arm.mul(trs([0.0, -dim.upper_arm_len, 0.0], pose.l_forearm_rot, [1.0, 1.0, 1.0]));
    let l_hand = l_forearm.mul(trs([0.0, -dim.forearm_len, 0.0], pose.l_hand_rot, [1.0, 1.0, 1.0]));

    let r_clavicle = chest.mul(trs([dim.shoulder_half_w * 0.45, -0.02, 0.0], pose.r_clavicle_rot, [1.0, 1.0, 1.0]));
    let r_upper_arm = r_clavicle.mul(trs([dim.shoulder_half_w * 0.55, -0.03, 0.0], pose.r_arm_rot, [1.0, 1.0, 1.0]));
    let r_forearm = r_upper_arm.mul(trs([0.0, -dim.upper_arm_len, 0.0], pose.r_forearm_rot, [1.0, 1.0, 1.0]));
    let r_hand = r_forearm.mul(trs([0.0, -dim.forearm_len, 0.0], pose.r_hand_rot, [1.0, 1.0, 1.0]));

    let l_thigh = pelvis.mul(trs([-dim.hip_half_w, 0.0, 0.0], pose.l_thigh_rot, [1.0, 1.0, 1.0]));
    let l_shin = l_thigh.mul(trs([0.0, -dim.thigh_len, 0.0], pose.l_shin_rot, [1.0, 1.0, 1.0]));
    let l_foot = l_shin.mul(trs([0.0, -dim.shin_len, 0.0], pose.l_foot_rot, [1.0, 1.0, 1.0]));

    let r_thigh = pelvis.mul(trs([dim.hip_half_w, 0.0, 0.0], pose.r_thigh_rot, [1.0, 1.0, 1.0]));
    let r_shin = r_thigh.mul(trs([0.0, -dim.thigh_len, 0.0], pose.r_shin_rot, [1.0, 1.0, 1.0]));
    let r_foot = r_shin.mul(trs([0.0, -dim.shin_len, 0.0], pose.r_foot_rot, [1.0, 1.0, 1.0]));

    HumanoidWorldRig {
        root,
        pelvis,
        spine,
        chest,
        neck,
        head,
        l_clavicle,
        l_upper_arm,
        l_forearm,
        l_hand,
        r_clavicle,
        r_upper_arm,
        r_forearm,
        r_hand,
        l_thigh,
        l_shin,
        l_foot,
        r_thigh,
        r_shin,
        r_foot,
    }
}

/// Evaluates a flexible secondary chain (tendrils, tails, balloon strings) with sinusoidal phase lag.
pub fn eval_secondary_chain<const N: usize>(
    anchor: Mat4,
    seg_len: f32,
    base_rx: f32,
    base_rz: f32,
    amp_x: f32,
    amp_z: f32,
    freq: f32,
    time_sec: f32,
    phase_offset: f32,
    grow_up: bool,
) -> [Mat4; N] {
    let dir = if grow_up { 1.0 } else { -1.0 };
    let mut out = [Mat4::identity(); N];
    let mut cur = anchor;
    for i in 0..N {
        let lag = i as f32 * 0.72;
        let rx = base_rx + (time_sec * freq + phase_offset - lag).sin() * amp_x * (0.65 + i as f32 * 0.25);
        let rz = base_rz + (time_sec * freq * 0.83 + phase_offset * 1.3 - lag).cos() * amp_z * (0.65 + i as f32 * 0.25);
        let step = trs([0.0, if i == 0 { 0.0 } else { seg_len * dir }, 0.0], [rx, 0.0, rz], [1.0, 1.0, 1.0]);
        cur = cur.mul(step);
        out[i] = cur;
    }
    out
}

/// Quadruped crouched predator rig transforms (used by The Hound).
#[derive(Clone, Copy, Debug)]
pub struct QuadrupedWorldRig {
    pub hips: Mat4,
    pub spine: Mat4,
    pub chest: Mat4,
    pub neck: Mat4,
    pub head: Mat4,
    pub fl_upper: Mat4,
    pub fl_lower: Mat4,
    pub fr_upper: Mat4,
    pub fr_lower: Mat4,
    pub bl_thigh: Mat4,
    pub bl_shin: Mat4,
    pub bl_hock: Mat4,
    pub br_thigh: Mat4,
    pub br_shin: Mat4,
    pub br_hock: Mat4,
}

/// Evaluate a crouching/galloping quadruped skeleton (Hound).
pub fn eval_quadruped_rig(root: Mat4, clip: AnimClip, phase: f32, time_sec: f32, seed: f32) -> QuadrupedWorldRig {
    let chase = matches!(clip, AnimClip::Chase);
    let stalk = matches!(clip, AnimClip::Stalk);
    let retreat = matches!(clip, AnimClip::Retreat);
    let amp = if chase { 1.0 } else if stalk { 0.45 } else { 0.65 };
    let gallop_s = phase.sin();
    let gallop_c = phase.cos();
    let breath = (time_sec * 3.1 + seed).sin();

    // Bounding gallop couples fore and hind pairs slightly out of phase
    let body_pitch = if chase {
        gallop_c * 0.16 - 0.08
    } else if stalk {
        0.10 + breath * 0.02
    } else {
        gallop_s * 0.04
    };
    let bounce = if chase { (phase).cos().abs() * 0.11 } else { (phase * 2.0).sin().abs() * 0.025 };
    let hip_y = (if stalk { 0.50 } else { 0.60 }) + bounce;

    let hips = root.mul(trs([0.0, hip_y, 0.34], [body_pitch, gallop_s * 0.04 * amp, 0.0], [1.0, 1.0, 1.0]));
    let spine = hips.mul(trs([0.0, 0.06, -0.34], [-body_pitch * 0.6 + 0.05, 0.0, 0.0], [1.0, 1.0, 1.0]));
    let chest = spine.mul(trs([0.0, 0.04, -0.36], [-body_pitch * 0.8 + if stalk { 0.14 } else { 0.0 }, 0.0, 0.0], [1.0, 1.0, 1.0]));
    let neck_rx = if chase { -0.18 } else if retreat { 0.25 } else { -0.04 + breath * 0.04 };
    let neck = chest.mul(trs([0.0, 0.12, -0.18], [neck_rx, (time_sec * 2.1 + seed).sin() * 0.10, 0.0], [1.0, 1.0, 1.0]));
    let head = neck.mul(trs([0.0, 0.08, -0.18], [if chase { 0.22 } else { 0.08 }, (time_sec * 3.7 + seed).cos() * 0.06, (time_sec * 1.9 + seed).sin() * 0.08], [1.0, 1.0, 1.0]));

    // Front limbs (paired bounce in gallop, alternating in walk/stalk)
    let fl_ang = if chase { -gallop_s * 0.68 } else { gallop_s * 0.44 * amp };
    let fr_ang = if chase { -(phase + 0.45).sin() * 0.68 } else { -gallop_s * 0.44 * amp };
    let fl_upper = chest.mul(trs([-0.20, -0.02, -0.04], [0.22 + fl_ang, 0.0, -0.08], [1.0, 1.0, 1.0]));
    let fl_lower = fl_upper.mul(trs([0.0, -0.34, 0.0], [-0.26 - fl_ang.max(0.0) * 0.55, 0.0, 0.0], [1.0, 1.0, 1.0]));
    let fr_upper = chest.mul(trs([0.20, -0.02, -0.04], [0.22 + fr_ang, 0.0, 0.08], [1.0, 1.0, 1.0]));
    let fr_lower = fr_upper.mul(trs([0.0, -0.34, 0.0], [-0.26 - fr_ang.max(0.0) * 0.55, 0.0, 0.0], [1.0, 1.0, 1.0]));

    // Digitigrade hind limbs (thigh -> shin -> hock)
    let bl_ang = if chase { (phase + PI * 0.85).sin() * 0.66 } else { -gallop_s * 0.42 * amp };
    let br_ang = if chase { (phase + PI * 0.85 + 0.40).sin() * 0.66 } else { gallop_s * 0.42 * amp };
    let bl_thigh = hips.mul(trs([-0.19, -0.02, 0.02], [0.35 + bl_ang, 0.0, -0.06], [1.0, 1.0, 1.0]));
    let bl_shin = bl_thigh.mul(trs([0.0, -0.28, 0.0], [-0.88 - bl_ang.max(0.0) * 0.25, 0.0, 0.0], [1.0, 1.0, 1.0]));
    let bl_hock = bl_shin.mul(trs([0.0, -0.26, 0.0], [0.68, 0.0, 0.0], [1.0, 1.0, 1.0]));

    let br_thigh = hips.mul(trs([0.19, -0.02, 0.02], [0.35 + br_ang, 0.0, 0.06], [1.0, 1.0, 1.0]));
    let br_shin = br_thigh.mul(trs([0.0, -0.28, 0.0], [-0.88 - br_ang.max(0.0) * 0.25, 0.0, 0.0], [1.0, 1.0, 1.0]));
    let br_hock = br_shin.mul(trs([0.0, -0.26, 0.0], [0.68, 0.0, 0.0], [1.0, 1.0, 1.0]));

    QuadrupedWorldRig {
        hips,
        spine,
        chest,
        neck,
        head,
        fl_upper,
        fl_lower,
        fr_upper,
        fr_lower,
        bl_thigh,
        bl_shin,
        bl_hock,
        br_thigh,
        br_shin,
        br_hock,
    }
}

/// Build a canonical 20-bone humanoid `Skeleton` for tooling/testing or generic skeletal playback.
pub fn build_humanoid_skeleton(dim: HumanoidDimensions) -> Skeleton {
    Skeleton::new(vec![
        RigNode { name: "root", parent: None, rest: JointTransform::default() },
        RigNode { name: "pelvis", parent: Some(0), rest: JointTransform::from_pos_rot([0.0, dim.hip_y, 0.0], [0.0; 3]) },
        RigNode { name: "spine", parent: Some(1), rest: JointTransform::from_pos_rot([0.0, dim.spine_len, 0.0], [0.0; 3]) },
        RigNode { name: "chest", parent: Some(2), rest: JointTransform::from_pos_rot([0.0, dim.chest_len, 0.0], [0.0; 3]) },
        RigNode { name: "neck", parent: Some(3), rest: JointTransform::from_pos_rot([0.0, dim.neck_len, 0.0], [0.0; 3]) },
        RigNode { name: "head", parent: Some(4), rest: JointTransform::from_pos_rot([0.0, 0.09, 0.0], [0.0; 3]) },
        RigNode { name: "l_clavicle", parent: Some(3), rest: JointTransform::from_pos_rot([-dim.shoulder_half_w * 0.45, -0.02, 0.0], [0.0; 3]) },
        RigNode { name: "l_upper_arm", parent: Some(6), rest: JointTransform::from_pos_rot([-dim.shoulder_half_w * 0.55, -0.03, 0.0], [0.0; 3]) },
        RigNode { name: "l_forearm", parent: Some(7), rest: JointTransform::from_pos_rot([0.0, -dim.upper_arm_len, 0.0], [0.0; 3]) },
        RigNode { name: "l_hand", parent: Some(8), rest: JointTransform::from_pos_rot([0.0, -dim.forearm_len, 0.0], [0.0; 3]) },
        RigNode { name: "r_clavicle", parent: Some(3), rest: JointTransform::from_pos_rot([dim.shoulder_half_w * 0.45, -0.02, 0.0], [0.0; 3]) },
        RigNode { name: "r_upper_arm", parent: Some(10), rest: JointTransform::from_pos_rot([dim.shoulder_half_w * 0.55, -0.03, 0.0], [0.0; 3]) },
        RigNode { name: "r_forearm", parent: Some(11), rest: JointTransform::from_pos_rot([0.0, -dim.upper_arm_len, 0.0], [0.0; 3]) },
        RigNode { name: "r_hand", parent: Some(12), rest: JointTransform::from_pos_rot([0.0, -dim.forearm_len, 0.0], [0.0; 3]) },
        RigNode { name: "l_thigh", parent: Some(1), rest: JointTransform::from_pos_rot([-dim.hip_half_w, 0.0, 0.0], [0.0; 3]) },
        RigNode { name: "l_shin", parent: Some(14), rest: JointTransform::from_pos_rot([0.0, -dim.thigh_len, 0.0], [0.0; 3]) },
        RigNode { name: "l_foot", parent: Some(15), rest: JointTransform::from_pos_rot([0.0, -dim.shin_len, 0.0], [0.0; 3]) },
        RigNode { name: "r_thigh", parent: Some(1), rest: JointTransform::from_pos_rot([dim.hip_half_w, 0.0, 0.0], [0.0; 3]) },
        RigNode { name: "r_shin", parent: Some(17), rest: JointTransform::from_pos_rot([0.0, -dim.thigh_len, 0.0], [0.0; 3]) },
        RigNode { name: "r_foot", parent: Some(18), rest: JointTransform::from_pos_rot([0.0, -dim.shin_len, 0.0], [0.0; 3]) },
    ])
}

/// Convert a smooth `HumanoidPose` into a 20-element delta array for `build_humanoid_skeleton`.
pub fn pose_to_deltas(p: &HumanoidPose) -> [JointTransform; 20] {
    [
        JointTransform::default(),
        JointTransform::from_pos_rot(p.pelvis_pos, p.pelvis_rot),
        JointTransform::from_pos_rot([0.0; 3], p.spine_rot),
        JointTransform::from_pos_rot([0.0; 3], p.chest_rot),
        JointTransform::from_pos_rot([0.0; 3], p.neck_rot),
        JointTransform::from_pos_rot([0.0; 3], p.head_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_clavicle_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_arm_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_forearm_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_hand_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_clavicle_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_arm_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_forearm_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_hand_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_thigh_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_shin_rot),
        JointTransform::from_pos_rot([0.0; 3], p.l_foot_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_thigh_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_shin_rot),
        JointTransform::from_pos_rot([0.0; 3], p.r_foot_rot),
    ]
}

/// Convenience phase accumulator helper wrapped safely into `[0, TAU)`.
#[inline]
pub fn wrap_phase(phase: f32) -> f32 {
    phase.rem_euclid(TAU)
}
