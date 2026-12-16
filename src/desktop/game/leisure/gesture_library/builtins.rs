//! Procedural room choreography. Axis-angle vectors are in degrees in the
//! humanoid's rest frame. The mixer retains ownership of support, gaze and IK.
use crate::ui::dance::{Motion, Track};
use glam::{Quat, Vec3};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

#[derive(Default)]
struct Pose(BTreeMap<&'static str, Vec3>);
impl Pose {
    fn joint(&mut self, bone: &'static str, x: f32, y: f32, z: f32) {
        self.0.insert(bone, Vec3::new(x, y, z));
    }
    fn rest(&mut self, breath: f32) {
        self.joint("spine", -2. + breath, 0., 0.);
        self.joint("chest", 2. - 2. * breath, 0., 0.);
        self.joint("neck", 3., 0., 0.);
        self.joint("head", -3., 0., 0.);
        self.joint("leftUpperArm", 4., -6., -77. + breath);
        self.joint("rightUpperArm", 4., 6., 77. - breath);
        self.joint("leftLowerArm", 0., -16., 0.);
        self.joint("rightLowerArm", 0., 16., 0.);
        self.joint("leftHand", 7., 0., 0.);
        self.joint("rightHand", 7., 0., 0.);
    }
    fn seat(&mut self, swing: f32, turn: f32) {
        self.joint("hips", -8., turn * 12., 0.);
        self.joint("leftUpperLeg", -82., 0., -5.);
        self.joint("rightUpperLeg", -82., 0., 5.);
        self.joint("leftLowerLeg", 65. + swing, 0., 0.);
        self.joint("rightLowerLeg", 65. - swing, 0., 0.);
        self.joint("leftFoot", 25. - swing * 0.5, 0., 0.);
        self.joint("rightFoot", 25. + swing * 0.5, 0., 0.);
        self.joint("spine", 11., turn * 9., 0.);
        self.joint("neck", 0., turn * 18., 0.);
        self.joint("head", 0., turn * 28., -turn * 4.);
        self.joint("leftUpperArm", 10., -18., -72.);
        self.joint("rightUpperArm", 10., 18., 72.);
        self.joint("leftLowerArm", 0., -57., 0.);
        self.joint("rightLowerArm", 0., 57., 0.);
    }
    fn folded(&mut self, breath: f32) {
        self.joint("leftUpperArm", 30., -57., -37.);
        self.joint("rightUpperArm", 39., 61., 30.);
        self.joint("leftLowerArm", 0., -104., 0.);
        self.joint("rightLowerArm", 0., 101., 0.);
        self.joint("leftHand", 0., 0., -18.);
        self.joint("rightHand", -15., 0., 20.);
        self.joint("head", -7. + breath, 16., -6.);
    }
    fn floor(&mut self, breath: f32) {
        self.joint("leftUpperLeg", -114., 75., -48.);
        self.joint("rightUpperLeg", -114., -75., 48.);
        self.joint("leftLowerLeg", 136., 0., 0.);
        self.joint("rightLowerLeg", 136., 0., 0.);
        self.joint("leftFoot", 42., -38., 55.);
        self.joint("rightFoot", 42., 38., -55.);
        self.joint("leftUpperArm", -12., -10., -68.);
        self.joint("rightUpperArm", -12., 10., 68.);
        self.joint("leftLowerArm", -60., -52., -37.);
        self.joint("rightLowerArm", -60., 52., 37.);
        self.joint("head", 5. - breath, 0., 0.);
    }
}

pub(super) fn motion(name: &str) -> Motion {
    let duration: f32 = match name {
        "angry" => 5.,
        "idle" => 8.,
        "look-around" => 10.,
        "texting" => 18.5,
        "meditate" => 1.5,
        "sitting" => 2.,
        "thanks" => 4.,
        "lounge" | "beside" | "beside-turn" | "beside-mirror" | "wall" => 1.,
        _ => unreachable!("unknown companion activity"),
    };
    let steps = if duration == 1. {
        1
    } else {
        (duration * 12.) as usize
    };
    let mut tracks = BTreeMap::new();
    for frame in 0..=steps {
        let phase = frame as f32 / steps as f32;
        let t = duration * phase;
        let wave = (TAU * phase).sin();
        let breath = if steps == 1 {
            0.
        } else {
            (TAU * phase * (duration / 4.).round().max(1.)).sin()
        };
        let mut p = Pose::default();
        p.rest(breath);
        match name {
            "idle" => p.joint("spine", -2. + breath, 3. * wave, 2. * wave),
            "look-around" => p.joint("head", 4. * breath, 43. * wave, 4. * wave),
            "angry" => p.folded(breath),
            "sitting" => p.seat(25. * wave, 0.),
            "beside" => p.seat(0., 0.),
            "beside-turn" => p.seat(0., -1.),
            "beside-mirror" => p.seat(0., 1.),
            "meditate" => p.floor(breath),
            "thanks" => {
                let bow = 0.5 - 0.5 * (TAU * phase).cos();
                p.joint("spine", 15. * bow, 0., 0.);
                p.joint("head", 13. * bow, 0., -8. * bow);
                p.joint("rightUpperArm", 20., 34., 52.);
                p.joint("rightLowerArm", 0., 115., 0.);
            }
            "texting" => {
                let tap = (TAU * 2. * t).sin();
                p.joint("head", 25., -9., 0.);
                p.joint("neck", 14., 0., 0.);
                p.joint("rightUpperArm", 23., 18., 56.);
                p.joint("rightLowerArm", 0., 107. + breath, 0.);
                p.joint("rightHand", -75., 7., 10.);
                p.joint("rightThumbProximal", 15. + 4. * tap, 20., -19.);
                p.joint("rightThumbIntermediate", 0., -40. + 6. * tap, 0.);
            }
            "wall" => {
                p.folded(0.);
                p.joint("rightUpperLeg", -35., 0., 0.);
                p.joint("rightLowerLeg", 85., 0., 0.);
                p.joint("rightFoot", 46., 0., 0.);
                p.joint("spine", 0., -7., -4.);
            }
            "lounge" => {
                p.joint("hips", 90., 0., 0.);
                p.joint("leftUpperLeg", -35., 0., -12.);
                p.joint("leftLowerLeg", 70., 0., 0.);
                p.joint("head", 8., 23., 0.);
            }
            _ => unreachable!(),
        }
        for (bone, angles) in p.0 {
            let track = tracks.entry(bone.to_owned()).or_insert_with(|| Track {
                times: Vec::new(),
                values: Vec::new(),
                step: false,
            });
            track.times.push(t);
            track
                .values
                .push(Quat::from_scaled_axis(angles * 1_f32.to_radians()).to_array());
        }
    }
    Motion::room_rotations(duration, tracks)
}
