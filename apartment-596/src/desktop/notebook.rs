//! The left hand supports the notebook while a floating pen traces the ink.
use super::{
    hands::{rotation, world_delta},
    task_anim::{ease, envelope, notebook_motion},
    Face, Model, Rig, Trs,
};
use eframe::egui::Color32;
use glam::{Mat3, Mat4, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const PEN_HEIGHT: f32 = 0.32;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Motion {
    look: [f32; 4],
    hold: [f32; 4],
    hover: [f32; 4],
    hover_gap: f32,
    cover_clearance: f32,
    book: [f32; 4],
    pen: [f32; 4],
    start: f32,
    period: f32,
    words: [[f32; 3]; 4],
}

fn stroke([start, end, row]: [f32; 3], u: f32) -> Vec2 {
    let a = TAU * 3. * u;
    Vec2::new(
        start + (end - start) * u + 0.003 * a.sin(),
        row + 0.009 * a.sin() + 0.003 * (2. * a).sin(),
    )
}

#[derive(Clone, Copy)]
pub(in crate::ui) struct Notebook {
    pub(super) attention: f32,
    spine: Vec3,
    nib_uv: Vec2,
    nib_lift: f32,
    across: Vec3,
    away: Vec3,
    normal: Vec3,
    pen_axis: Vec3,
    book_size: f32,
    pen_size: f32,
    progress: f32,
}

impl Notebook {
    fn page(&self, uv: Vec2) -> Vec3 {
        self.spine
            + (self.across * uv.x + self.away * uv.y + self.normal * (0.09 * uv.x.abs()))
                * self.book_size
    }

    fn nib(&self) -> Vec3 {
        self.page(self.nib_uv) + self.normal * (self.nib_lift + 0.0015 * self.book_size)
    }

    pub(super) fn attach(mut self, rig: &Rig, world: &[Mat4]) -> Option<Self> {
        let palm = *rig
            .bones
            .get("leftMiddleProximal")
            .or_else(|| rig.bones.get("leftIndexProximal"))?;
        let hand = rig.hands.iter().find(|h| h.side == "left")?;
        self.book_size *= rig.scale;
        self.pen_size *= rig.scale;
        self.nib_lift *= rig.scale;
        self.spine = rig.scaled(world[palm].w_axis.truncate())
            + (self.across * 0.10 + self.away * 0.07) * self.book_size;
        let highest = hand
            .finger_points(world)
            .map(|p| rig.scaled(p).dot(self.normal))
            .fold(self.spine.dot(self.normal), f32::max);
        self.clear_cover(highest + 0.09 * hand.length);
        Some(self)
    }

    fn clear_cover(&mut self, top: f32) {
        // The cover extends below the page plane, including at the gutter.
        let clearance = notebook_motion().cover_clearance * self.book_size;
        self.spine += self.normal * (top + clearance - self.spine.dot(self.normal)).max(0.);
    }

    pub(super) fn clear_hand_surface(
        &mut self,
        points: &[Vec3],
        targets: &[Option<crate::Target>],
    ) {
        if self.book_size > 0. {
            let top = points
                .iter()
                .zip(targets)
                .filter_map(|(p, target)| {
                    (*target == Some(crate::Target::LeftHand)).then(|| p.dot(self.normal))
                })
                .reduce(f32::max);
            if let Some(top) = top {
                self.clear_cover(top);
            }
        }
    }

    pub(in crate::ui) fn draw(&self, model: &mut Model) {
        let cover = Color32::from_rgb(43, 74, 79);
        let paper = Color32::from_rgb(252, 239, 209);
        let ink = Color32::from_rgb(44, 58, 80);
        if self.book_size > 1e-5 {
            for sign in [-1., 1.] {
                let x = (self.across + self.normal * (sign * 0.09)).normalize();
                let n = (self.normal - self.across * (sign * 0.09)).normalize();
                let rot = Quat::from_mat3(&Mat3::from_cols(x, n, x.cross(n)));
                let center = self.page(Vec2::new(sign * 0.135, 0.));
                for (offset, width, thick, depth, color) in [
                    (0.025, 0.280, 0.010, 0.374, cover),
                    (0.010, 0.271, 0.020, 0.358, paper),
                ] {
                    model.block(
                        center - n * (offset * self.book_size),
                        rot,
                        Vec3::new(width, thick, depth) * self.book_size,
                        color,
                    );
                }
            }
            // Flat ribbons keep submillimetre ink on the page even when the camera orbits.
            for (i, &word) in notebook_motion().words.iter().enumerate() {
                let drawn = ease(self.progress - i as f32, 0., 0.76);
                for k in 0..24 {
                    let u = k as f32 / 24.;
                    if u >= drawn {
                        break;
                    }
                    let v = drawn.min((k + 1) as f32 / 24.);
                    let bias = self.normal * (0.0015 * self.book_size);
                    let edge = self.away * (0.0026 * self.book_size);
                    let a = self.page(stroke(word, u)) + bias;
                    let b = self.page(stroke(word, v)) + bias;
                    for mut vertices in [
                        [a - edge, a + edge, b + edge],
                        [a - edge, b + edge, b - edge],
                    ] {
                        if self.away.cross(self.across).dot(self.normal) < 0. {
                            vertices.swap(1, 2);
                        }
                        model.faces.push(Face {
                            vertices,
                            color: ink,
                            target: None,
                        });
                    }
                }
            }
        }
        let s = self.pen_size;
        if s > 1e-5 {
            let rot = Quat::from_rotation_arc(Vec3::Y, self.pen_axis);
            let nib = self.nib();
            let gold = Color32::from_rgb(223, 176, 97);
            model.lathe(
                nib,
                rot,
                &[
                    (0., PEN_HEIGHT * s),
                    (0.009 * s, 0.315 * s),
                    (0.009 * s, 0.035 * s),
                ],
                ink,
            );
            model.lathe(
                nib,
                rot,
                &[(0.009 * s, 0.035 * s), (0.002 * s, 0.004 * s), (0., 0.)],
                gold,
            );
            model.lathe(
                nib,
                rot,
                &[(0.010 * s, 0.28 * s), (0.010 * s, 0.267 * s)],
                gold,
            );
        }
    }
}

pub(super) fn pose(
    rig: &Rig,
    local: &mut [Trs],
    world: &mut Vec<Mat4>,
    t: f32,
) -> Option<Notebook> {
    let m = notebook_motion();
    let body = rig.body(world)?;
    let chain = |s: &str| {
        Some([
            *rig.bones.get(&format!("{s}UpperArm"))?,
            *rig.bones.get(&format!("{s}LowerArm"))?,
            *rig.bones.get(&format!("{s}Hand"))?,
        ])
    };
    let left = chain("left")?;
    let right = chain("right")?;
    let support = rig.hands.iter().find(|h| h.side == "left")?;
    let guide = rig.hands.iter().find(|h| h.side == "right")?;
    let knuckle = *rig
        .bones
        .get("rightMiddleProximal")
        .or_else(|| rig.bones.get("rightIndexProximal"))?;
    let across = -body.side;
    let away = (body.front - body.up * 0.27).normalize();
    let normal = (body.up + body.front * 0.27).normalize();
    let sway = (3.4 * t).sin();
    let attention = envelope(t, m.look);
    let elapsed = ((t - m.start) / m.period).clamp(0., m.words.len() as f32);
    let i = (elapsed as usize).min(m.words.len() - 1);
    let u = elapsed - i as f32;
    let next = (i + 1).min(m.words.len() - 1);
    let hop = if next == i { 0. } else { ease(u, 0.76, 1.) };
    let uv = stroke(m.words[i], ease(u, 0., 0.76)).lerp(stroke(m.words[next], 0.), hop);
    let lift = 0.043 * (PI * hop).sin().powi(2)
        + 0.075 * (1. - ease(t, 0.90, m.start) + ease(t, 3.64, 3.96));
    let pitch = body.up.cross(body.front).normalize();
    let follow = (uv.x - 0.12) * attention;
    for (name, tilt, track) in [
        ("chest", 0.075, 0.08),
        ("neck", 0.16, 0.16),
        ("head", 0.33, 0.4),
        ("leftEye", 0.14, 0.75),
        ("rightEye", 0.14, 0.75),
    ] {
        if let Some(&j) = rig.bones.get(name) {
            let delta = Quat::from_axis_angle(body.front.cross(across).normalize(), follow * track)
                * Quat::from_axis_angle(pitch, tilt * attention);
            world_delta(rig, local, world, j, delta);
            rig.world_into(local, world);
        }
    }
    let pos = |j: usize| world[j].w_axis.truncate();
    let size = pos(left[0]).distance(pos(left[1])) + pos(left[1]).distance(pos(left[2]));
    let shoulders = (pos(left[0]) + pos(right[0])) * 0.5;
    let support_goal = shoulders + (body.side * 0.27 - body.up * 0.48 + body.front * 0.55) * size;
    let place =
        |local: &mut [Trs], world: &mut Vec<Mat4>, chain: [usize; 3], goal, pole, weight| {
            let [a, b, _] = chain;
            let before = [local[a].r, local[b].r];
            rig.solve_end_pole(local, world, chain, goal, pole, 1.);
            for (j, q) in [a, b].into_iter().zip(before) {
                local[j].r = q.slerp(local[j].r, weight);
            }
            rig.world_into(local, world);
        };
    let hold = envelope(t, m.hold);
    place(
        local,
        world,
        left,
        support_goal,
        body.side - body.up * 0.6 - body.front * 0.4,
        hold,
    );
    support.orient(rig, local, world, across * 0.8 + away * 0.6, normal, hold);
    support.relax_fingers(rig, local, hold);
    rig.world_into(local, world);

    let book = Notebook {
        attention,
        spine: Vec3::ZERO,
        nib_uv: uv,
        nib_lift: lift * size,
        across,
        away,
        normal,
        pen_axis: (normal + across * (0.26 + 0.06 * sway) - away * 0.20).normalize(),
        book_size: size * envelope(t, m.book),
        pen_size: size * envelope(t, m.pen),
        progress: elapsed,
    };
    let hover = envelope(t, m.hover);
    if hover > 0. {
        let placed = book.attach(rig, world)?;
        let cap = rig.unscaled(placed.nib() + placed.pen_axis * (PEN_HEIGHT * placed.pen_size));
        let palm_goal = cap + Vec3::Y * ((m.hover_gap + 0.014 * sway) * size);
        let along = (away * 0.80 - across * 0.45 - normal * (0.18 + 0.08 * sway)).normalize();
        let [upper, lower, wrist] = right;
        let before = right.map(|i| local[i].r);
        let half_palm = 0.5 * world[wrist].w_axis.truncate().distance(world[knuckle].w_axis.truncate());
        let pole = across - body.up * 0.65;
        rig.solve_end_pole(local, world, right, palm_goal - along * half_palm, pole, 1.);
        guide.orient(rig, local, world, along, -normal, 1.);

        // Align the centre of the posed palm while keeping the open hand's rotation.
        let wrist_position = world[wrist].w_axis.truncate();
        let palm_offset = (world[knuckle].w_axis.truncate() - wrist_position) * 0.5;
        let orientation = rotation(world[wrist]);
        rig.solve_end(local, world, right, palm_goal - palm_offset, pole);
        let delta = orientation * rotation(world[wrist]).inverse();
        world_delta(rig, local, world, wrist, delta);
        for (i, start) in [upper, lower, wrist].into_iter().zip(before) {
            local[i].r = start.slerp(local[i].r, hover);
        }
        guide.relax_fingers(rig, local, hover);
        rig.world_into(local, world);
    }
    Some(book)
}
