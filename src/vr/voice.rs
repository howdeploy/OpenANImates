//! Push-to-talk. Only a deliberate opening of the same hand/button commits audio.
use super::{Input, Room};

#[derive(Default)]
pub(super) struct Voice {
    source: Option<usize>,
    elapsed: f32,
    armed: [bool; 2],
    signal: Option<bool>,
}
impl Voice {
    pub fn update(&mut self, sample: &mut Input, dt: f32) {
        let left = sample.pads[0];
        let button = sample
            .talk
            .filter(|_| sample.pads[1].joints.is_none() && sample.pads[1].grip.is_some());
        let ring = left.joints.and_then(|j| {
            let d = j[4].distance(j[19]);
            if left.holding() || left.press || left.middle || j[9].distance(j[0]) < 0.105 {
                return None;
            }
            Some(d < if self.source == Some(1) { 0.042 } else { 0.023 })
        });
        let keys = [button, ring];
        self.signal = Some(false);
        for (i, key) in keys.into_iter().enumerate() {
            if key != Some(true) {
                self.armed[i] = key == Some(false);
            }
        }
        if self.source.is_none() {
            self.source = (0..2).find(|&i| keys[i] == Some(true) && self.armed[i]);
            self.elapsed = 0.;
        }
        let Some(i) = self.source else {
            return;
        };
        match keys[i] {
            Some(true) => {
                self.elapsed += dt.clamp(0., 0.06);
                self.signal = Some(self.elapsed >= if i == 0 { 0.06 } else { 0.26 });
            }
            released => {
                self.signal = released;
                self.source = None;
                self.armed = [false; 2];
            }
        }
    }
}

impl Room {
    pub(in crate::ui) fn vr_talk(&mut self) -> Option<bool> {
        self.vr.voice.signal.take()
    }
    pub(in crate::ui) fn vr_mic(&mut self, state: super::Mic) {
        self.vr.mic = state;
    }
}

pub(super) fn meter(state: super::Mic, pos: super::egui::Pos2, size: f32) -> super::egui::Mesh {
    use super::{
        egui::{vec2, Color32, Mesh, Rect},
        Mic,
    };
    let mut mesh = Mesh::default();
    let (color, levels) = match state {
        Mic::Off => return mesh,
        Mic::Starting => (Color32::GRAY, [0.15; 5]),
        Mic::Recording(bands) => (Color32::from_rgb(240, 52, 68), bands),
        Mic::Processing => (
            Color32::from_rgb(80, 185, 255),
            [0.15, 0.5, 0.85, 0.5, 0.15],
        ),
        Mic::Sent => (Color32::from_rgb(93, 243, 156), [0.6; 5]),
        Mic::Retry => (
            Color32::from_rgb(255, 176, 49),
            [0.85, 0.1, 0.85, 0.1, 0.85],
        ),
    };
    mesh.add_colored_rect(
        Rect::from_center_size(pos, vec2(4.1, 2.1) * size),
        Color32::from_black_alpha(155),
    );
    for (i, level) in levels.into_iter().enumerate() {
        mesh.add_colored_rect(
            Rect::from_center_size(
                pos + vec2(i as f32 - 2., 0.) * (size * 0.72),
                vec2(0.48, 0.4 + 1.35 * level) * size,
            ),
            color,
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::super::{Mat4, Vec3};
    use super::*;
    #[test]
    fn button_release_sends_but_loss_cancels() {
        let mut v = Voice::default();
        let mut s = Input::default();
        s.pads[1].grip = Some(Mat4::IDENTITY);
        s.talk = Some(false);
        v.update(&mut s, 0.06);
        s.talk = Some(true);
        v.update(&mut s, 0.06);
        assert_eq!(v.signal, Some(true));
        s.talk = None;
        v.update(&mut s, 0.06);
        assert_eq!(v.signal, None);
        s.talk = Some(true);
        v.update(&mut s, 0.06);
        assert_eq!(v.signal, Some(false));
    }
    #[test]
    fn ring_requires_hold_and_opening() {
        let mut v = Voice::default();
        let mut s = Input::default();
        let mut j = [Vec3::ZERO; 25];
        j[9] = Vec3::Y * 0.15;
        j[19] = Vec3::Y * 0.12;
        s.pads[0].joints = Some(j);
        v.update(&mut s, 0.05);
        s.pads[0].joints.as_mut().unwrap()[19] = Vec3::ZERO;
        v.update(&mut s, 0.05);
        assert_eq!(v.signal, Some(false));
        for _ in 0..6 {
            v.update(&mut s, 0.05);
        }
        assert_eq!(v.signal, Some(true));
        s.pads[0].joints = Some(j);
        v.update(&mut s, 0.05);
        assert_eq!(v.signal, Some(false));
    }
}
