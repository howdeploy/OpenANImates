use super::{rig, scene::{Model, Projected, View}, App, AvatarSelection};
use crate::Target;
use eframe::egui::{self, Color32, Rect};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Motion {
    crouch: [f32; 4],
    raise: [f32; 2],
    wrist_follow: [f32; 4],
    pub(super) reveal: [f32; 2],
    panel_width_scale: f32,
    pub(super) depth: f32,
    lean_degrees: f32,
    turn_degrees: f32,
}

impl Motion {
    fn arm_lift(&self, time: f32) -> f32 {
        rig::task_anim::ease(time, self.raise[0], self.raise[1])
    }

    fn panel_top(&self, time: f32, bounds: Rect, wrist_y: Option<f32>) -> f32 {
        let top = egui::lerp(bounds.bottom()..=bounds.top(), self.arm_lift(time));
        let Some(wrist_y) = wrist_y else { return top };
        let phase = (time - self.raise[0]) / (self.raise[1] - self.raise[0]);
        let follow = rig::task_anim::envelope(phase, self.wrist_follow);
        egui::lerp(top..=wrist_y.clamp(bounds.top(), bounds.bottom()), follow)
    }

    pub(super) fn torso_pitch(&self, dip: f32, raise: f32) -> f32 {
        self.lean_degrees.to_radians() * dip - 0.045 * raise
    }

    pub(super) fn pose(&self, time: f32) -> (f32, f32, f32) {
        // Cubic smoothstep follows the normalized pelvis height in Quaternius' crouch clips.
        let progress = |start: f32, end: f32| {
            let u = ((time - start) / (end - start)).clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let [start, bottom, push, standing] = self.crouch;
        let dip = progress(start, bottom) * (1. - progress(push, standing));
        let [show, clear] = self.reveal;
        let toss = rig::task_anim::envelope(time, [self.raise[1], show, show, show + 0.30]);
        let raise = self.arm_lift(time) * (1. - 0.24 * toss)
            * (1. - progress(clear - 0.12, clear + 0.53));
        (dip, raise, self.turn_degrees.to_radians() * dip)
    }
}

pub(super) struct Change {
    target: Option<AvatarSelection>,
    next: Option<AvatarSelection>,
    time: f32,
    covered_at: Option<f64>,
    bounds: Rect,
    wrist_y: Option<f32>,
    #[cfg(feature = "desktop")]
    shutter: Option<glam::Mat4>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_tracks_the_posed_wrists_and_covers_the_silhouette_at_the_apex() {
        let motion = rig::task_anim::avatar_change_motion();
        let bounds = Rect::from_min_max(egui::pos2(0., 20.), egui::pos2(100., 300.));
        let [start, end] = motion.raise;
        let middle = (start + end) * 0.5;
        assert_eq!(motion.panel_top(start, bounds, Some(230.)), bounds.bottom());
        for wrist_y in [170., 90.] {
            assert_eq!(motion.panel_top(middle, bounds, Some(wrist_y)), wrist_y);
        }
        assert_eq!(motion.panel_top(end, bounds, Some(65.)), bounds.top());
        assert_eq!(motion.panel_top(end, bounds, None), bounds.top());
    }
}

impl Change {
    fn new(target: AvatarSelection) -> Self {
        Self { target: Some(target), next: None, time: 0., covered_at: None, bounds: Rect::NOTHING, wrist_y: None,
            #[cfg(feature = "desktop")]
            shutter: None,
        }
    }

    pub(super) fn update_geometry(&mut self, model: &Model, view: View, faces: &[Projected]) {
        // Keep the first silhouette throughout the swap, even when the new rig is larger.
        let motion = rig::task_anim::avatar_change_motion();
        if !self.bounds.is_positive() {
            for (_, triangle, ..) in faces {
                for &p in triangle { self.bounds.extend_with(p); }
            }
        }
        if self.time < motion.reveal[1] {
            let left = model.anchor(Target::LeftHand);
            let right = model.anchor(Target::RightHand);
            let wrists = match (left, right) {
                (Some(l), Some(r)) => Some((l + r) * 0.5),
                _ => left.or(right),
            };
            self.wrist_y = wrists.map(|p| view.center.y - (view.rot() * p).y * view.scale);
        } else {
            self.wrist_y = None;
        }
    }

    pub(super) fn paint(&mut self, painter: &egui::Painter, stage: Rect) {
        if !self.bounds.is_positive() { self.bounds = stage; }
        self.paint_panel(painter,stage,self.bounds,self.wrist_y);
    }

    #[cfg(feature = "desktop")]
    pub(super) fn room_shutter(&mut self, ctx:&egui::Context, model:&Model, transform:glam::Mat4,
                               eye:glam::Vec3, feet:glam::Vec3) -> Option<glam::Mat4> {
        use glam::{Mat4,Vec3};
        let motion=rig::task_anim::avatar_change_motion();
        // Keep one physical frame across the swap, even when the new rig has a different height.
        let frame=*self.shutter.get_or_insert_with(|| {
            let head=model.anchor(Target::Head).map(|p|transform.transform_point3(p).y-feet.y);
            let height=(head.unwrap_or(1.63)+0.40).clamp(1.91,2.65);
            let delta=(eye-feet)*Vec3::new(1.,0.,1.);
            let forward=delta.try_normalize().unwrap_or(Vec3::Z);
            let right=Vec3::Y.cross(forward);
            let offset=(0.62*delta.length()).min(0.367);
            Mat4::from_cols((right*(height*0.305*motion.panel_width_scale)).extend(0.),
                (Vec3::Y*height).extend(0.),(forward*0.009).extend(0.),(feet+forward*offset).extend(1.))
        });
        // Off-camera changes also need to advance when no actor draw was submitted.
        self.acknowledge_frame(ctx);
        let leave=rig::task_anim::ease(self.time,motion.reveal[0],motion.reveal[1]);
        if self.time<=motion.raise[0] || leave>=1. {return None;}
        let h=frame.y_axis.y;
        let lift=motion.arm_lift(self.time);
        let mut top=h*lift;
        let mut bottom=h*leave;
        let wrists=model.anchor(Target::LeftHand).zip(model.anchor(Target::RightHand));
        if let Some((l,r))=wrists {
            let hands=(transform.transform_point3((l+r)*0.5).y-frame.w_axis.y).clamp(0.,h);
            let phase=(self.time-motion.raise[0])/(motion.raise[1]-motion.raise[0]);
            let grip=rig::task_anim::envelope(phase,motion.wrist_follow);
            top+=(hands-top)*grip;
            bottom+=(hands-bottom)*rig::task_anim::envelope(leave,[0.,0.38,0.64,1.]);
        }
        let mut panel=frame;
        panel.w_axis.y+=bottom;
        panel.y_axis.y=top-bottom;
        (top-bottom>0.001).then_some(panel)
    }

    fn paint_panel(&mut self, painter: &egui::Painter, stage: Rect, bounds: Rect, wrist_y: Option<f32>) {
        let motion = rig::task_anim::avatar_change_motion();
        let leave = rig::task_anim::ease(self.time, motion.reveal[0], motion.reveal[1]);
        if self.time <= motion.raise[0] || leave >= 1. { return; }
        let bounds = bounds.expand(5.);
        let margin = bounds.width() * (motion.panel_width_scale - 1.) * 0.5;
        let bounds = bounds.expand2(egui::vec2(margin, 0.));
        let offset = if self.time < motion.raise[1] {
            let mut travel = bounds;
            travel.max.y = stage.bottom().max(bounds.bottom());
            motion.panel_top(self.time, travel, wrist_y) - bounds.top()
        } else {
            let exit = stage.top().min(bounds.top());
            let mut bottom = egui::lerp(bounds.bottom()..=exit, leave);
            if let Some(y) = wrist_y {
                let grip = rig::task_anim::envelope(leave, [0., 0.38, 0.64, 1.]);
                bottom = egui::lerp(bottom..=y.clamp(exit, bounds.bottom()), grip);
            }
            bottom - bounds.bottom()
        };
        let panel = bounds.translate(egui::vec2(0., offset));
        painter.with_clip_rect(stage).rect_filled(panel, 0., Color32::BLACK);
        self.acknowledge_frame(painter.ctx());
    }

    fn acknowledge_frame(&mut self, ctx: &egui::Context) {
        let motion = rig::task_anim::avatar_change_motion();
        if self.time >= motion.raise[1] && self.target.is_some() && !ctx.will_discard() {
            self.covered_at.get_or_insert_with(|| ctx.input(|i| i.time));
        }
    }
}

impl App {
    pub(super) fn request_avatar_change(&mut self, ctx: &egui::Context, target: AvatarSelection) {
        match &mut self.avatar_change {
            Some(change) if change.target.is_some() => change.target = Some(target),
            Some(change) => change.next = Some(target),
            None => self.avatar_change = Some(Change::new(target)),
        }
        self.menu = None;
        ctx.request_repaint();
    }

    pub(super) fn tick_avatar_change(&mut self, ctx: &egui::Context, dt: f32) {
        let Some(mut change) = self.avatar_change.take() else { return };
        let motion = rig::task_anim::avatar_change_motion();
        if change.target.is_some() {
            change.time = (change.time + dt).min(motion.raise[1]);
            // The outgoing avatar must actually paint a covered frame before a blocking load.
            if change.covered_at.is_some_and(|at| ctx.input(|i| i.time) > at) {
                if let Some(target) = change.target.take() {
                    match self.select_avatar(ctx, target) {
                        Ok(()) => self.switching = None,
                        Err(error) => {
                            #[cfg(feature = "desktop")]
                            if self.window_mode == super::WindowMode::Game { self.game.notice(error.clone()); }
                            self.notice = error;
                        }
                    }
                }
            }
        } else {
            change.time += dt;
        }
        let active = change.time < motion.reveal[1] + 0.68;
        self.state.avatar_swap_time = active.then_some(change.time);
        self.avatar_change = if active { Some(change) } else { change.next.map(Change::new) };
        self.frame.schedule(ctx);
    }
}
