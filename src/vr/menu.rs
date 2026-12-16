//! Optical menu interaction. Panel transforms stay in room coordinates after release.
use super::{egui, vec3, Input, Mat4, Pad, Vec3};
use egui::{vec2, Vec2};

use super::super::radial::Ring;
pub(super) const SCALE: f32 = 0.00072;
pub(super) const CANVAS: Vec2 = Vec2::new(960., 720.);
pub(super) const QUICK: Ring = Ring {
    inner: 108.,
    outer: 196.,
    scale: 1.,
};

impl Ring {
    pub(in crate::ui::game::vr) fn touch_hit(self, metres: f32) -> bool {
        (self.inner * SCALE..self.outer * SCALE * 1.065).contains(&metres)
    }
    pub(in crate::ui::game::vr) fn ray_hit(self, metres: f32) -> bool {
        (self.inner * SCALE * 0.70..self.outer * SCALE * 1.17).contains(&metres)
    }
}
impl super::Room {
    pub(super) fn vr_ring(&self) -> Ring {
        if self.vr.quick || self.wheel.is_none() {
            QUICK
        } else {
            Ring::actions(CANVAS, self.settings.wheel.scale, 1.)
        }
    }
}

#[derive(Default)]
pub(super) struct Stick {
    armed: bool,
    pending: Option<(usize, Vec2)>,
}

impl Stick {
    pub fn update(&mut self, input: Input) -> Option<(Vec2, bool)> {
        let value = |i: usize| input.pads[i].stick;
        if let Some((i, dir)) = self.pending {
            if input.pads[i].grip.is_none() || input.pads[i].joints.is_some() {
                *self = Self::default();
                return None;
            }
            if value(i).length() < 0.28 {
                *self = Self::default();
                return Some((dir, true));
            }
            let dir = if value(i).length() > 0.55 {
                value(i)
            } else {
                dir
            };
            self.pending = Some((i, dir));
            return Some((dir, false));
        }
        if input.pads.iter().all(|p| p.stick.length() < 0.28) {
            self.armed = true;
        }
        if self.armed {
            for i in [1, 0] {
                if value(i).length() > 0.6
                    && input.pads[i].grip.is_some()
                    && input.pads[i].joints.is_none()
                {
                    self.pending = Some((i, value(i)));
                    return Some((value(i), false));
                }
            }
        }
        None
    }
}

#[derive(Default)]
pub(super) struct Menu {
    pub anchor: Option<Mat4>,
    pub preview: bool,
    pub close_hover: bool,
    cursors: [Option<Vec2>; 2],
    owner: Option<usize>,
    ready: bool,
}

#[derive(PartialEq, Debug)]
pub(super) enum Placement {
    None,
    Moving,
    Dropped,
    Lost,
}

fn facing(head: Mat4, point: Vec3) -> Mat4 {
    let eye = head.w_axis.truncate();
    let dir = (point - eye)
        .try_normalize()
        .unwrap_or(-head.z_axis.truncate());
    let up = if dir.y.abs() > 0.97 {
        head.y_axis.truncate()
    } else {
        Vec3::Y
    };
    Mat4::look_at_rh(point, point + dir, up).inverse()
}

impl Menu {
    pub(super) fn controller(head: Mat4, left: Option<Mat4>, depth: f32) -> Mat4 {
        let mut center = vec3(0., -0.045, -depth);
        if let Some(grip) = left {
            let hand = head.inverse().transform_point3(grip.w_axis.truncate());
            // Project the hand onto the chosen depth plane. Raising it towards
            // the face must not pull the menu closer or move it out of view.
            if hand.z < -0.18
                && hand.x.abs() < -hand.z * 0.75
                && (hand.y + 0.18).abs() < -hand.z * 0.65
            {
                let k = depth / -hand.z;
                center.x = (hand.x * k).clamp(-0.45 * depth, 0.45 * depth);
                center.y = (hand.y * k + 0.18).clamp(-0.32 * depth, 0.32 * depth);
            }
        }
        facing(head, head.transform_point3(center))
    }
    // Project the selected object onto the preferred reading plane once.
    // Keep the whole transform in room space, including the opening orientation.
    pub(super) fn pin_object(&mut self, head: Mat4, hit: Option<Vec3>, depth: f32) {
        let local = hit
            .map(|p| head.inverse().transform_point3(p))
            .filter(|p| p.is_finite() && p.z < -0.08);
        let panel = if let Some(p) = local {
            let k = depth / -p.z;
            let center = vec3(
                (p.x * k).clamp(-0.45 * depth, 0.45 * depth),
                (p.y * k).clamp(-0.32 * depth, 0.32 * depth),
                -depth,
            );
            facing(head, head.transform_point3(center))
        } else {
            Self::controller(head, None, depth)
        };
        *self = Self {
            anchor: Some(panel),
            ..Default::default()
        };
    }

    pub fn in_front(&mut self, head: Mat4, depth: f32) {
        *self = Self {
            anchor: Some(Self::controller(head, None, depth)),
            ..Default::default()
        };
    }

    pub fn placement(&mut self, head: Mat4, right: Pad, dt: f32, panel_depth: f32) -> Placement {
        let (Some(j), Some(grip)) = (right.joints, right.grip) else {
            if self.preview {
                *self = Self::default();
                return Placement::Lost;
            }
            return Placement::None;
        };
        let eye = head.w_axis.truncate();
        let palm = grip.w_axis.truncate();
        let to_hand = (palm - eye).normalize_or_zero();
        let distance = j[4].distance(j[24]);
        if self.preview {
            // Commit the last preview, not the thumb's position after opening.
            if distance > 0.042 {
                self.preview = false;
                self.ready = false;
                return Placement::Dropped;
            }
        } else {
            // Right grip +X points out of the back of the hand. Require a
            // facing palm in the central field of view, not just a closed fist.
            if distance > 0.027
                || right.press
                || right.squeezing()
                || to_hand.dot(-head.z_axis.truncate()) < 0.72
                || to_hand.dot(grip.x_axis.truncate()) < 0.32
                || j[9].distance(j[0]) < 0.105
            {
                return Placement::None;
            }
            eprintln!("OpenXR: menu preview");
            *self = Self {
                preview: true,
                ..Default::default()
            };
        }
        // Keep the right palm outside the disc in the headset's view.
        // The gesture controls lateral placement. Depth comes from VR preferences.
        let forward = -head.z_axis.truncate();
        let depth = (palm - eye).dot(forward);

        if depth < 0.12 {
            *self = Self::default();
            return Placement::Lost;
        }
        let projected = eye + (palm - eye) * (panel_depth / depth);
        let target = projected - head.x_axis.truncate() * (QUICK.outer * SCALE + 0.065);
        let point = self.anchor.map_or(target, |m| {
            m.w_axis.truncate().lerp(target, 1. - (-24. * dt).exp())
        });
        // Smooth lateral motion only. Leaning forward during preview must not shrink depth.
        let point = point + forward * (panel_depth - (point - eye).dot(forward));
        self.anchor = Some(facing(head, point));
        Placement::Moving
    }

    // Aim along the extended index. Keep the last hover during pinch closure
    // because the fingertip moves towards the thumb when confirming.
    fn project(panel: Mat4, pad: Pad) -> Option<Vec2> {
        let joints = pad.joints?;
        let local = panel.inverse();
        let base = local.transform_point3(joints[6]);
        let tip = local.transform_point3(joints[9]);
        if base.z < -0.02 || tip.z < -0.045 {
            return None;
        }
        let hit = if tip.z < 0.055 {
            tip
        } else {
            let d = tip - base;
            if d.z >= -0.012 {
                return None;
            }
            base - d * (base.z / d.z)
        };
        let point = vec2(hit.x, hit.y);
        (point.length() < 0.20).then_some(point)
    }

    pub fn point(
        &mut self,
        input: Input,
        previous: Input,
        dt: f32,
        radius: f32,
    ) -> (Vec2, bool, bool, Option<Vec3>) {
        let Some(panel) = self.anchor else {
            return (Vec2::ZERO, false, false, None);
        };
        let mut clicked = None;
        let mut next = None;
        let mut best = f32::INFINITY;
        if input.pads.iter().all(|p| !p.press) {
            self.ready = true;
        }
        for (i, pad) in input.pads.into_iter().enumerate() {
            let Some(j) = pad.joints else {
                self.cursors[i] = None;
                continue;
            };
            let before = self.cursors[i];
            let hit = Self::project(panel, pad);
            self.cursors[i] = if pad.press || (j[4].distance(j[9]) < 0.038 && before.is_some()) {
                before.or(hit)
            } else {
                hit.map(|p| before.map_or(p, |last| last + (p - last) * (1. - (-34. * dt).exp())))
            };
            let Some(cursor) = self.cursors[i] else {
                continue;
            };
            if self.ready
                && pad.press
                && !previous.pads[i].press
                && previous.pads[i].joints.is_some()
                && before.is_some()
            {
                clicked = Some(i);
            }
            let score = (cursor.length() - radius * 0.76).abs()
                - if self.owner == Some(i) { 0.025 } else { 0. };
            if score < best {
                best = score;
                next = Some(i);
            }
        }
        self.owner = clicked.or(next);
        self.close_hover = false;
        let Some(p) = self.owner.and_then(|i| self.cursors[i]) else {
            return (Vec2::ZERO, false, false, None);
        };
        let pointer = Some(panel.transform_point3(vec3(p.x, p.y, 0.)));
        self.close_hover = p.length() < radius * 0.44;
        if clicked.is_some() {
            self.ready = false;
        }
        if p.length() < radius * 0.5 || p.length() > radius * 1.14 {
            return (
                Vec2::ZERO,
                false,
                self.close_hover && clicked.is_some(),
                pointer,
            );
        }
        (p.normalized(), clicked.is_some(), false, pointer)
    }

    pub fn paint(&self, p: &egui::Painter, c: egui::Pos2, ru: bool) {
        use egui::{Align2, Color32 as C, FontId, Stroke};
        let mint = C::from_rgb(125, 245, 210);
        let dark = C::from_rgb(18, 25, 36);
        if self.preview {
            p.circle_filled(c, QUICK.outer, C::from_rgba_unmultiplied(15, 35, 48, 140));
            p.circle_stroke(c, QUICK.outer, Stroke::new(3.0_f32, mint));
            p.circle_stroke(
                c,
                QUICK.inner,
                Stroke::new(2.0_f32, C::from_white_alpha(170)),
            );
            for i in 0..4 {
                let d = Vec2::angled((i as f32 + 0.5) * std::f32::consts::FRAC_PI_2);
                p.line_segment(
                    [c + d * QUICK.inner, c + d * QUICK.outer],
                    Stroke::new(2.0_f32, C::from_white_alpha(160)),
                );
            }
            p.text(
                c,
                Align2::CENTER_CENTER,
                if ru {
                    "Разожми пальцы\nдля установки"
                } else {
                    "Release to\nplace menu"
                },
                FontId::proportional(20.),
                C::WHITE,
            );
        } else {
            p.circle(
                c,
                74.,
                if self.close_hover { mint } else { dark },
                Stroke::new(2.0_f32, mint),
            );
            let ink = if self.close_hover { dark } else { mint };
            for s in [-1.0_f32, 1.] {
                let d = vec2(11., s * 11.);
                p.line_segment(
                    [c - vec2(0., 15.) - d, c - vec2(0., 15.) + d],
                    Stroke::new(3.0_f32, ink),
                );
            }
            p.text(
                c + vec2(0., 20.),
                Align2::CENTER_CENTER,
                if ru { "Закрыть" } else { "Close" },
                FontId::proportional(20.),
                ink,
            );
            if let Some(pos) = self.owner.and_then(|i| self.cursors[i]) {
                let at = c + vec2(pos.x, -pos.y) / SCALE;
                p.circle(at, 8., C::WHITE, Stroke::new(3.0_f32, dark));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hand() -> Pad {
        let mut j = [vec3(0., 0., -0.4); 25];
        j[6] = vec3(0.1, 0., -0.4);
        j[9] = vec3(0.1, 0., -0.49);
        Pad {
            grip: Some(
                Mat4::from_translation(j[0]) * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ),
            joints: Some(j),
            ..Default::default()
        }
    }
    #[test]
    fn radial_depth_survives_close_controllers_and_head_rotation() {
        let head = Mat4::from_translation(vec3(1., 1.65, 2.))
            * Mat4::from_rotation_y(0.7)
            * Mat4::from_rotation_x(-0.2);
        for depth in [0.5, 0.75, 1.] {
            for z in [None, Some(-0.12), Some(-0.34), Some(-0.82)] {
                let left = z.map(|z| head * Mat4::from_translation(vec3(-0.1, -0.18, z)));
                let panel = Menu::controller(head, left, depth);
                let centre = head.inverse().transform_point3(panel.w_axis.truncate());
                assert!((centre.z + depth).abs() < 0.0001);
                let target = panel.transform_point3(vec3(0.11, 0., 0.));
                let ray = Mat4::look_at_rh(
                    head.transform_point3(vec3(0.1, -0.15, -0.25)),
                    target,
                    Vec3::Y,
                )
                .inverse();
                let hit = super::super::intersect(ray, panel).unwrap();
                assert!(hit.abs_diff_eq(vec3(0.11, 0., 0.), 0.0001));
            }
            let mut menu = Menu::default();
            assert_eq!(
                menu.placement(Mat4::IDENTITY, hand(), 0.02, depth),
                Placement::Moving
            );
            assert!((menu.anchor.unwrap().w_axis.z + depth).abs() < 0.0001);
            menu.in_front(Mat4::IDENTITY, depth);
            assert!(Menu::project(menu.anchor.unwrap(), hand()).is_some());
        }
    }
    #[test]
    fn hit_areas_follow_the_visible_ring_at_every_scale() {
        for ring in [
            QUICK,
            Ring::actions(CANVAS, 0.55, 1.),
            Ring::actions(CANVAS, 1.5, 1.),
        ] {
            let middle = (ring.inner + ring.outer) * 0.5 * SCALE;
            assert!(ring.touch_hit(middle) && ring.ray_hit(middle));
            for miss in [0., ring.outer * SCALE * 1.20] {
                assert!(!ring.touch_hit(miss) && !ring.ray_hit(miss));
            }
        }
    }
    #[test]
    fn preview_clears_the_right_palm_in_head_space() {
        let head = Mat4::from_translation(vec3(2., 1.6, 3.)) * Mat4::from_rotation_y(1.);
        let mut p = hand();
        p.grip = Some(
            head * Mat4::from_translation(vec3(0.2, 0., -0.5))
                * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2),
        );
        let mut m = Menu::default();
        assert_eq!(m.placement(head, p, 0.02, 0.75), Placement::Moving);
        let center = head
            .inverse()
            .transform_point3(m.anchor.unwrap().w_axis.truncate());
        assert!((center.z + 0.75).abs() < 0.001);
        assert!(center.x.abs() < 0.11);
        assert!(center.x + QUICK.outer * SCALE < 0.2 * 0.75 / 0.5);
    }

    #[test]
    fn both_sticks_confirm_once_after_return_to_center() {
        for i in 0..2 {
            let mut s = Stick::default();
            let mut input = Input::default();
            input.pads[i].grip = Some(Mat4::IDENTITY);
            assert!(s.update(input).is_none());
            input.pads[i].stick = Vec2::X;
            assert_eq!(s.update(input), Some((Vec2::X, false)));
            input.pads[i].stick = Vec2::ZERO;
            assert_eq!(s.update(input), Some((Vec2::X, true)));
            assert!(s.update(input).is_none());
        }
    }
    #[test]
    fn release_locks_position_and_loss_cancels() {
        let mut m = Menu::default();
        let mut p = hand();
        assert_eq!(
            m.placement(Mat4::IDENTITY, p, 0.02, 0.75),
            Placement::Moving
        );
        let anchor = m.anchor;
        p.joints.as_mut().unwrap()[24].x = 0.06;
        assert_eq!(
            m.placement(Mat4::IDENTITY, p, 0.02, 0.75),
            Placement::Dropped
        );
        assert_eq!(m.anchor, anchor);
        assert_eq!(
            m.placement(Mat4::IDENTITY, hand(), 0.02, 0.75),
            Placement::Moving
        );
        assert_eq!(
            m.placement(Mat4::IDENTITY, Pad::default(), 0.02, 0.75),
            Placement::Lost
        );
        assert!(m.anchor.is_none());
    }
    #[test]
    fn palm_away_and_fist_do_not_open_menu() {
        let mut m = Menu::default();
        let mut p = hand();
        p.grip = Some(Mat4::from_translation(vec3(0., 0., -0.4)));
        assert_eq!(m.placement(Mat4::IDENTITY, p, 0.02, 0.75), Placement::None);
        let mut fist = hand();
        fist.joints.as_mut().unwrap()[9] = vec3(0., 0., -0.42);
        assert_eq!(
            m.placement(Mat4::IDENTITY, fist, 0.02, 0.75),
            Placement::None
        );
    }

    #[test]
    fn center_requires_a_fresh_pinch_after_opening() {
        let mut m = Menu::default();
        m.anchor = Some(Mat4::from_translation(vec3(0.1, 0., -0.6)));
        let mut open = Input::default();
        open.pads[1] = hand();
        let mut held = open;
        held.pads[1].press = true;
        assert!(!m.point(held, open, 0.02, 0.14).2);
        assert!(!m.point(open, held, 0.02, 0.14).2);
        assert!(m.close_hover);
        assert!(m.point(held, open, 0.02, 0.14).2);
    }

    #[test]
    fn either_hand_selects_once_and_only_with_a_pinch() {
        for i in 0..2 {
            let mut m = Menu::default();
            m.anchor = Some(Mat4::from_translation(vec3(0., 0., -0.6)));
            let mut input = Input::default();
            input.pads[i] = hand();
            let hover = m.point(input, input, 0.02, 0.14);
            assert!(hover.0.x > 0.99 && !hover.1);
            let old = input;
            input.pads[i].press = true;
            assert!(m.point(input, old, 0.02, 0.14).1);
            assert!(!m.point(input, input, 0.02, 0.14).1);
            assert_eq!(m.point(Input::default(), input, 0.02, 0.14).3, None);
        }
    }
}
