//! Look toward a side target, tap it and unfold a window at the contact point.
use super::{hands, Rig, Trs};
use crate::agent_task::{self, AgentTaskPhase, AgentTaskSnapshot, TaskMode};
use eframe::egui;
use glam::{Mat4, Quat, Vec3};
use std::sync::OnceLock;

/// Canonical optional clip names (`<package>/clips/<name>.json`) that can be loaded
/// through `Rig::acts` when present on an avatar package.
pub(crate) const CLIP_LISTEN: &str = "task_listen";
pub(crate) const CLIP_THINK: &str = "task_think";
pub(crate) const CLIP_LAUNCH_APP: &str = "task_launch_app";
pub(crate) const CLIP_WORK: &str = "task_work";
pub(crate) const CLIP_CODE: &str = "task_code";
pub(crate) const CLIP_DONE: &str = "task_done";
pub(crate) const CLIP_FAIL: &str = "task_fail";

/// Maps an `AgentTaskPhase` to its canonical optional clip name in `Rig::acts`.
pub(crate) fn clip_name(phase: &AgentTaskPhase) -> Option<&'static str> {
    match phase {
        AgentTaskPhase::Idle => None,
        AgentTaskPhase::Listening { .. } => Some(CLIP_LISTEN),
        AgentTaskPhase::Thinking {
            mode: TaskMode::Code,
        } => Some(CLIP_CODE),
        AgentTaskPhase::Thinking { .. } => Some(CLIP_THINK),
        AgentTaskPhase::LaunchingApp { .. } => Some(CLIP_LAUNCH_APP),
        AgentTaskPhase::UsingNotebook => None,
        AgentTaskPhase::RunningTool { .. } => Some(CLIP_WORK),
        AgentTaskPhase::Succeeded { .. } => Some(CLIP_DONE),
        AgentTaskPhase::Failed { .. } => Some(CLIP_FAIL),
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Motion {
    look: [f32; 4],
    scan: [f32; 4],
    eyes: [f32; 4],
    turn: [f32; 4],
    arm: [f32; 4],
    palm: [f32; 4],
    support: [f32; 4],
    upper_ready: [f32; 3],
    lower_ready: [f32; 3],
    finger_direction: [f32; 3],
    palm_normal: [f32; 3],
    styles: [Press; 2],
    notebook: super::notebook::Motion,
    welcome: super::intro::Welcome,
    avatar_change: super::super::avatar_change::Motion,
    back_turn: super::back_turn::Motion,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Press {
    gaze_down: f32,
    support_wrist: [f32; 3],
    support_fingers: [f32; 3],
    contacts: Vec<f32>,
    upper_touch: [f32; 3],
    lower_touch: [f32; 3],
    window: [f32; 3],
}

#[derive(Clone, Copy)]
pub(in crate::ui) struct WindowCue {
    pub at: Vec3,
    pub open: f32,
    pub(super) attention: f32,
    ring: f32,
}

pub(super) fn notebook_motion() -> &'static super::notebook::Motion {
    &motion().notebook
}

pub(super) fn welcome_motion() -> &'static super::intro::Welcome {
    &motion().welcome
}

pub(in crate::ui) fn avatar_change_motion() -> &'static super::super::avatar_change::Motion {
    &motion().avatar_change
}

pub(super) fn back_turn_motion() -> &'static super::back_turn::Motion {
    &motion().back_turn
}

fn motion() -> &'static Motion {
    static DATA: OnceLock<Motion> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("open_window.json")).expect("open-window clip")
    })
}

pub(in crate::ui) fn ease(t: f32, start: f32, end: f32) -> f32 {
    let x = ((t - start) / (end - start)).clamp(0., 1.);
    x * x * x * (x * (6. * x - 15.) + 10.)
}

pub(in crate::ui) fn envelope(t: f32, [a, b, c, d]: [f32; 4]) -> f32 {
    ease(t, a, b) * (1. - ease(t, c, d))
}

impl Press {
    fn reach(&self, t: f32, lag: f32) -> f32 {
        let first = self.contacts[0];
        let last = *self.contacts.last().unwrap();
        let mut travel = ease(t, 0.30 + lag, first) * (1. - ease(t, last, 2.45 + lag));
        if self.contacts.len() == 2 {
            let recoil = first + (last - first) * 0.48;
            travel -= 0.30 * envelope(t, [first, recoil, recoil, last]);
        }
        travel
    }
}

pub(in crate::ui) enum TaskFrame {
    Launch(f32, u8),
    Notebook(f32),
}

pub(in crate::ui) fn launch_time(task: &AgentTaskSnapshot) -> Option<f32> {
    task.launch_elapsed_sec.filter(|t| *t < motion().look[3])
}

pub(in crate::ui) fn frame() -> Option<TaskFrame> {
    let task = agent_task::hub().snapshot();
    if task.phase == AgentTaskPhase::UsingNotebook {
        return Some(TaskFrame::Notebook(task.elapsed_sec));
    }
    Some(TaskFrame::Launch(
        launch_time(&task)?,
        task.launch_variant,
    ))
}

pub(crate) fn needs_repaint(task: &AgentTaskSnapshot) -> bool {
    !task.phase.is_idle()
}

pub(super) fn apply_pose(
    rig: &Rig,
    local: &mut [Trs],
    world: &mut Vec<Mat4>,
    weights: &mut [Vec<f32>],
    t: f32,
    variant: u8,
) -> Option<WindowCue> {
    let m = motion();
    let press = &m.styles[(variant / 2) as usize];
    let impact = *press.contacts.last()?;
    let tap = press.reach(t, 0.12);
    let pressure = press.contacts.iter().map(|&at| {
        envelope(t - at, [-0.045, 0.018, 0.045, 0.145])
    }).fold(0_f32, f32::max);
    let [grow, fade, end] = press.window;
    let open = envelope(t, [impact, impact + grow, fade, end]);
    let ring = envelope(t, [0.40, 0.85, impact, impact + grow]) * (1. - 0.70 * tap);
    let cue = |point| {
        Some(WindowCue {
            at: rig.scaled(point),
            open,
            attention: envelope(t, m.eyes),
            ring,
        })
    };
    if let Some(clip) = rig.acts.get(CLIP_LAUNCH_APP) {
        clip.apply(rig, local, weights, t / m.look[3] * clip.seconds());
        rig.world_into(local, world);
        return cue(world[*rig.bones.get("leftHand")?].w_axis.truncate());
    }
    let body = rig.body(world)?;
    let (active, other, sign) = if rig.launch_left.unwrap_or(variant % 2 == 0) {
        ("left", "right", 1.)
    } else {
        ("right", "left", -1.)
    };
    let dir =
        |[x, y, z]: [f32; 3]| (body.side * x * sign + body.up * y + body.front * z).normalize();
    let node = |side: &str, part: &str| rig.bones.get(&format!("{side}{part}")).copied();
    let arm = node(active, "UpperArm")?;
    let elbow = node(active, "LowerArm")?;
    let wrist = node(active, "Hand")?;
    let hand = rig.hands.iter().find(|h| h.side == active);
    let pos = |i: usize| world[i].w_axis.truncate();
    let finger_length = hand
        .and_then(|h| h.index_tip(world))
        .map_or(0., |p| p.distance(pos(wrist)));
    // Choose the target before the shoulder turns so the window doesn't follow the withdrawing hand.
    let point = pos(arm)
        + 0.93
            * (dir(press.upper_touch) * pos(arm).distance(pos(elbow))
                + dir(press.lower_touch) * pos(elbow).distance(pos(wrist)))
        + dir(m.finger_direction) * finger_length;
    let look = envelope(t, m.look);
    let turn = envelope(t, m.turn);
    let scan = envelope(t, m.scan);
    let eyes = envelope(t, m.eyes);
    let yaw_axis = body.front.cross(body.side).normalize() * sign;
    let pitch_axis = body.up.cross(body.front).normalize();
    let settle = envelope(t, [impact, impact + 0.26, impact + 0.26, 2.6]);
    let lead = press.reach(t, -0.06);
    let transfer = envelope(t, [0.12, press.contacts[0] - 0.08, impact + 0.07, 2.43]);
    if let Some(&hips) = rig.bones.get("hips").filter(|_| transfer > 0.) {
        let feet = ["left", "right"].map(|side| {
            let foot = world[node(side, "Foot")?];
            let toe = node(side, "Toes").map(|i| world[i].w_axis.truncate());
            Some((foot, toe))
        });
        let parent = rig.parents[hips].map_or(rig.basis, |p| world[p]);
        let shift = (body.side * (0.068 * sign) - body.up * 0.021 + body.front * 0.026)
            * (body.length * transfer);
        local[hips].t += parent.inverse().transform_vector3(shift);
        rig.world_into(local, world);
        for (side, planted) in ["left", "right"].into_iter().zip(feet) {
            let Some((planted, toe)) = planted else { continue };
            let [Some(a), Some(b), Some(c)] = ["UpperLeg", "LowerLeg", "Foot"].map(|part| node(side, part)) else { continue };
            let mut goal = planted.w_axis.truncate();
            let mut sole = hands::rotation(planted);
            if let Some(toe) = toe.filter(|_| side == other) {
                let roll = body.pitch(0.13 * transfer);
                goal = toe + roll * (goal - toe);
                sole = roll * sole;
            }
            let [hip, knee, foot] = [a,b,c].map(|i| world[i].w_axis.truncate());
            let (knee, ankle) = super::super::ik::solve_leg(hip, knee, foot, goal, body.front);
            rig.align_chain(local, world, [a,b,c], knee, ankle);
            hands::world_delta(rig, local, world, c, sole * hands::rotation(world[c]).inverse());
            rig.world_into(local, world);
        }
    }
    let eye_yaw = (0.32 * eyes - 0.22 * look).clamp(-rig.eye_limits[0], rig.eye_limits[0]);
    for (name, yaw, pitch, lean) in [
        ("spine", 0.085 * turn, 0.055 * lead, -0.07 * lead),
        (
            "chest",
            0.17 * turn + 0.07 * lead,
            0.045 * lead - 0.035 * settle,
            -0.035 * lead,
        ),
        (
            "neck",
            0.12 * look,
            0.30 * look * press.gaze_down,
            0.025 * turn,
        ),
        (
            "head",
            0.32 * look - 0.085 * scan,
            0.70 * look * press.gaze_down - 0.08 * settle,
            0.04 * settle,
        ),
        ("leftEye", eye_yaw, -0.10 * open, 0.),
        ("rightEye", eye_yaw, -0.10 * open, 0.),
    ] {
        if let Some(&i) = rig.bones.get(name) {
            let delta = Quat::from_axis_angle(yaw_axis, yaw)
                * Quat::from_axis_angle(pitch_axis, pitch)
                * Quat::from_axis_angle(body.front, lean * sign);
            hands::world_delta(rig, local, world, i, delta);
            rig.world_into(local, world);
        }
    }

    let aim = |local: &mut [Trs],
               world: &mut Vec<Mat4>,
               joint: usize,
               tip: usize,
               direction: Vec3,
               weight: f32| {
        if let Some(axis) = (world[tip].w_axis - world[joint].w_axis)
            .truncate()
            .try_normalize()
        {
            hands::world_delta(
                rig,
                local,
                world,
                joint,
                Quat::IDENTITY.slerp(Quat::from_rotation_arc(axis, direction), weight),
            );
            rig.world_into(local, world);
        }
    };
    let support = envelope(t, m.support);
    if let [Some(a), Some(b), Some(c)] = ["UpperArm", "LowerArm", "Hand"].map(|part| node(other, part)) {
        if support > 0. {
            let [shoulder, elbow, wrist] = [a, b, c].map(|i| world[i].w_axis.truncate());
            let arm_length = shoulder.distance(elbow) + elbow.distance(wrist);
            let outward = -sign * body.side;
            let offset = |[x, y, z]: [f32; 3]| outward * x + body.up * y + body.front * z;
            let goal = body.center + offset(press.support_wrist) * arm_length;
            let pole = outward - body.front * 0.7;
            let initial = [local[a].r, local[b].r];
            rig.solve_end_pole(local, world, [a, b, c], goal, pole, 1.);
            for (joint, from) in [a, b].into_iter().zip(initial) {
                local[joint].r = from.slerp(local[joint].r, support);
            }
            rig.world_into(local, world);
            if let Some(hand) = rig.hands.iter().find(|h| h.side == other) {
                hand.orient(rig, local, world, offset(press.support_fingers).normalize(), -outward, support);
            }
        }
    }
    for (a, b, ready, touch, lag, arc) in [
        (arm, elbow, m.upper_ready, press.upper_touch, -0.06, 0.18),
        (elbow, wrist, m.lower_ready, press.lower_touch, 0.06, 0.10),
    ] {
        let travel = press.reach(t, lag);
        let swing = (std::f32::consts::PI * travel).sin();
        let path = dir(ready).lerp(dir(touch), travel)
            + body.up * (arc * swing)
            + body.front * (0.08 * swing);
        aim(
            local,
            world,
            a,
            b,
            path.normalize(),
            envelope(t - lag * 0.5, m.arm),
        );
    }
    let shape = envelope(t, m.palm);
    if let Some(hand) = hand {
        let follow = envelope(t - impact, [0.06, 0.26, 0.34, 0.79]);
        hand.orient(
            rig,
            local,
            world,
            (dir(m.finger_direction) + body.up * (0.28 * (1. - tap) - 0.12 * follow)).normalize(),
            dir(m.palm_normal),
            shape,
        );
        hand.point(rig, local, shape, tap, pressure);
        rig.world_into(local, world);
        if let Some(tip) = hand.index_tip(world) {
            // Correct the small residual at contact without changing the posed finger orientation.
            let lock = ease(tap, 0.64, 1.);
            if lock > 0. {
                let rotation = hands::rotation(world[wrist]);
                let push = dir(m.finger_direction) * (0.009 * body.length * pressure);
                let goal = world[wrist].w_axis.truncate() + (point + push - tip) * lock;
                rig.solve_end(local, world, [arm, elbow, wrist], goal, -body.up);
                let delta = rotation * hands::rotation(world[wrist]).inverse();
                hands::world_delta(rig, local, world, wrist, delta);
                rig.world_into(local, world);
            }
        }
    }
    cue(point)
}

pub(in crate::ui) fn paint_overlay(
    painter: &egui::Painter,
    cue: WindowCue,
    bottom: egui::Pos2,
    metre: f32,
) {
    if cue.ring > 0.01 {
        let stroke = egui::Stroke::new(
            (metre * 0.004).clamp(1., 3.),
            egui::Color32::from_rgb(127, 249, 218).gamma_multiply(cue.ring.sqrt()),
        );
        painter.circle_stroke(bottom, metre * (0.012 + 0.022 * cue.ring), stroke);
    }
    let open = cue.open;
    if open < 0.01 {
        return;
    }
    let size = egui::vec2(0.32, 0.20) * (metre * open);
    let rect = egui::Rect::from_center_size(bottom - egui::vec2(0., size.y / 2.), size);
    let ink = egui::Color32::from_rgb(127, 249, 218).gamma_multiply(open);
    let stroke = egui::Stroke::new((metre * 0.004).clamp(1., 3.), ink);
    painter.rect_filled(
        rect,
        3.,
        egui::Color32::from_black_alpha((145. * open) as u8),
    );
    painter.rect_stroke(rect, 3., stroke, egui::StrokeKind::Inside);
    let bar = rect.top() + size.y * 0.27;
    painter.line_segment(
        [egui::pos2(rect.left(), bar), egui::pos2(rect.right(), bar)],
        stroke,
    );
    painter.circle_filled(
        rect.min + egui::vec2(size.x * 0.10, size.y * 0.14),
        stroke.width,
        ink,
    );
}
