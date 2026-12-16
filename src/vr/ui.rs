//! World-space presentation shared by Quest settings and room surfaces.
//! One egui pass produces the draw data consumed by both eyes.
use super::{clip, egui, Mat4, Overlay, Vec3};
use egui::{vec2, Color32, Event, Key, Modifiers, Vec2};

#[derive(Clone, Copy)]
pub(super) struct Canvas {
    pub pose: Mat4,
    pub size: Vec2,
    pub scale: f32,
}

impl Canvas {
    pub fn to_pixels(self, local: Vec3) -> egui::Pos2 {
        (self.size * 0.5 + vec2(local.x, -local.y) / self.scale).to_pos2()
    }
    pub fn compose(
        self,
        ctx: &egui::Context,
        now: f64,
        events: Vec<Event>,
        paint: impl FnMut(&egui::Context),
    ) -> Overlay {
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
                time: Some(now),
                focused: true,
                events,
                ..Default::default()
            },
            paint,
        );
        Overlay {
            panel: self.pose * Mat4::from_scale(Vec3::new(self.scale, -self.scale, 1.)),
            size: self.size,
            meshes: clip::panel(ctx.tessellate(out.shapes, out.pixels_per_point)),
            textures: out.textures_delta,
            shade: 0.,
            mic: Default::default(),
            voice_anchor: Vec3::ZERO,
            pointer: None,
            markers: [None; 2],
            censor: None,
            anger:None,
        }
    }
}

pub(super) fn feedback(ctx: &egui::Context, cursor: Option<egui::Pos2>) {
    focus(ctx);
    if let Some(at) = cursor {
        let pressed = ctx.input(|i| i.pointer.primary_down());
        let color = if pressed {
            Color32::from_rgb(125, 245, 210)
        } else {
            Color32::WHITE
        };
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("vr-cursor"),
        ))
        .circle(
            at,
            if pressed { 8. } else { 6. },
            color,
            egui::Stroke::new(2.0_f32, Color32::BLACK),
        );
    }
}

pub(super) fn focus(ctx: &egui::Context) {
    if let Some(r) = ctx
        .memory(|m| m.focused())
        .and_then(|id| ctx.read_response(id))
    {
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("vr-focus"),
        ))
        .rect_stroke(
            r.rect.expand(3.),
            5.,
            egui::Stroke::new(2.0_f32, Color32::from_rgb(125, 245, 210)),
            egui::StrokeKind::Outside,
        );
    }
}
// OpenXR +Y is up. egui wheel deltas move content in the same direction.
pub(super) fn scroll(v: Vec2, dt: f32) -> Option<Event> {
    if v.y.abs() <= 0.22 || v.y.abs() <= v.x.abs() {
        return None;
    }
    let speed = ((v.y.abs() - 0.22) / 0.78).min(1.).powf(1.5) * 820.;
    Some(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0., v.y.signum() * speed * dt.clamp(0., 0.05)),
        modifiers: Modifiers::NONE,
    })
}

pub(super) fn direction(v: Vec2) -> Option<Key> {
    if v.length() < 0.58 {
        return None;
    }
    Some(if v.x.abs() > v.y.abs() {
        if v.x > 0. {
            Key::ArrowRight
        } else {
            Key::ArrowLeft
        }
    } else if v.y > 0. {
        Key::ArrowUp
    } else {
        Key::ArrowDown
    })
}

pub(super) fn key(events: &mut Vec<Event>, key: Key) {
    for pressed in [true, false] {
        events.push(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
}

#[derive(Default)]
pub(super) struct Navigation {
    held: Option<Key>,
    repeat: f32,
}
impl Navigation {
    pub fn update(&mut self, events: &mut Vec<Event>, dir: Option<Key>, accept: bool, dt: f32) {
        self.repeat -= dt;
        if let Some(k) = dir {
            if self.held != dir || self.repeat <= 0. {
                key(events, k);
                self.repeat = if self.held == dir { 0.16 } else { 0.38 };
            }
        }
        self.held = dir;
        if accept {
            key(events, Key::Enter);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hit_and_stereo_surface_use_the_same_transform() {
        let ctx = egui::Context::default();
        for scale in [0.00082, 0.00072, 0.0015] {
            let canvas = Canvas {
                pose: Mat4::from_translation(Vec3::new(0.1, 1.4, -0.6))
                    * Mat4::from_rotation_y(0.4),
                size: vec2(920., 680.),
                scale,
            };
            let overlay = canvas.compose(&ctx, 1., vec![], |_| {});
            let local = Vec3::new(-0.15, 0.08, 0.);
            let px = canvas.to_pixels(local).to_vec2() - overlay.size * 0.5;
            let world = overlay.panel.transform_point3(Vec3::new(px.x, px.y, 0.));
            assert!(world.distance(canvas.pose.transform_point3(local)) < 1e-5);
        }
    }
}
