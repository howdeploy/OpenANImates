//! A single pointer owns the press from acquisition to release or cancellation.
#[cfg(test)]
use super::Mat4;
use super::{egui, intersect, ui::Canvas, Input, Vec3};
use egui::{vec2, Event, Modifiers, PointerButton, Pos2};

// Stabilize the ray while squeezing. Once the hand leaves the click
// radius it remains a drag, even if it later crosses the press point.
struct Trigger {
    hand: usize,
    origin: egui::Pos2,
    dragging: bool,
}

#[derive(Default)]
pub(super) struct Pointer {
    pub(super) cursor: Option<(usize, Pos2)>,
    pinch: Option<(usize, Vec3, Pos2)>,
    touching: Option<usize>,
    down: bool,
    trigger: Option<Trigger>,
}
impl Pointer {
    pub(super) fn cancel(&mut self) -> Vec<Event> {
        self.trigger = None;
        self.events(None)
    }
    pub(super) fn sample(
        &mut self,
        mut input: Input,
        held: [bool; 2],
        canvas: Canvas,
    ) -> (Option<Pos2>, Vec<Event>) {
        for (i, pad) in input.pads.iter_mut().enumerate() {
            if pad.joints.is_none() {
                let active = self.trigger.as_ref().is_some_and(|t| t.hand == i);
                // A trigger held before the ray entered the panel cannot click.
                pad.press = if active {
                    pad.press || pad.trigger > 0.35
                } else {
                    pad.press && !held[i]
                };
            }
        }
        let mut hit = self.hit_test(input, canvas);
        let mut fresh = false;
        let previous = self.trigger.take();
        if let Some((hand, point, down)) = &mut hit {
            if input.pads[*hand].joints.is_none() {
                let mut trigger = previous.filter(|t| t.hand == *hand);
                if trigger.is_none() && *down {
                    fresh = true;
                    trigger = Some(Trigger {
                        hand: *hand,
                        origin: *point,
                        dragging: false,
                    });
                }
                if let Some(mut t) = trigger {
                    t.dragging |= t.origin.distance(*point) * canvas.scale > 0.014;
                    if !t.dragging {
                        *point = t.origin;
                    }
                    if *down {
                        self.trigger = Some(t);
                    }
                }
            }
        }
        (hit.map(|(_, p, _)| p), self.events_with_edge(hit, fresh))
    }
    pub(super) fn events(&mut self, hit: Option<(usize, Pos2, bool)>) -> Vec<Event> {
        self.events_with_edge(hit, false)
    }

    pub(super) fn events_with_edge(
        &mut self,
        hit: Option<(usize, Pos2, bool)>,
        fresh: bool,
    ) -> Vec<Event> {
        let mut events = Vec::new();
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        if let Some((i, p, pressed)) = hit {
            let same = self.cursor.is_some_and(|(owner, _)| owner == i);
            if self.down && !same {
                events.push(button(Pos2::new(-10000., -10000.), false));
                events.push(Event::PointerGone);
                self.down = false;
            }
            events.push(Event::PointerMoved(p));
            if pressed != self.down && (same || !pressed || fresh) {
                events.push(button(p, pressed));
                self.down = pressed;
            }
            self.cursor = Some((i, p));
        } else {
            if self.down {
                events.push(button(Pos2::new(-10000., -10000.), false));
            }
            self.pinch = None;
            self.touching = None;
            if self.cursor.take().is_some() {
                events.push(Event::PointerGone);
            }
            self.down = false;
        }
        events
    }

    pub(super) fn hit_test(&mut self, input: Input, canvas: Canvas) -> Option<(usize, Pos2, bool)> {
        let mut best = None;
        let mut score = 0;
        let Canvas { pose, size, scale } = canvas;
        let inv = pose.inverse();
        let mut next_touch = None;
        let mut next_pinch = None;
        for i in [1, 0] {
            let pad = input.pads[i];
            if pad.middle || pad.squeezing() {
                continue;
            }
            let owner = self.cursor.filter(|(hand, _)| *hand == i);
            let was_touch = self.touching == Some(i);
            let tip = pad.joints.map(|j| inv.transform_point3(j[9])).filter(|p| {
                (-0.035..0.055).contains(&p.z)
                    && p.x.abs() < size.x * scale * 0.5
                    && p.y.abs() < size.y * scale * 0.5
            });
            let touching = tip.is_some_and(|p| p.z < if was_touch { 0.022 } else { 0.012 });
            let hit = tip.or_else(|| pad.aim.and_then(|m| intersect(m, pose)));
            let held = pad.press || touching;
            // Ignore finger curl at pinch start, then drag using palm translation in panel space.
            let locked = self
                .pinch
                .filter(|(hand, _, _)| *hand == i && pad.joints.is_some());
            let palm = pad.grip.map(|g| inv.transform_point3(g.w_axis.truncate()));
            let anchor = locked.or_else(|| {
                let (_, point) = owner?;
                (pad.joints.is_some() && pad.press && !was_touch).then_some((i, palm?, point))
            });
            let dragged = anchor.zip(palm).map(|((_, start, point), now)| {
                let delta = now - start;
                point + vec2(delta.x, -delta.y) / scale
            });
            let released = owner
                .filter(|_| was_touch && !touching && pad.joints.is_some())
                .map(|(_, p)| p);
            let Some(point) = dragged
                .or(released)
                .or_else(|| hit.map(|p| canvas.to_pixels(p)))
            else {
                continue;
            };
            if point.x < 0. || point.y < 0. || point.x > size.x || point.y > size.y {
                continue;
            }
            let rank = 1
                + u8::from(owner.is_some())
                + 2 * u8::from(pad.index_touch && pad.joints.is_none())
                + 4 * u8::from(held)
                + 8 * u8::from(owner.is_some() && self.down);
            if rank > score {
                best = Some((i, point, held));
                next_touch = touching.then_some(i);
                next_pinch = anchor.filter(|_| pad.press);
                score = rank;
            }
        }
        self.touching = next_touch;
        self.pinch = next_pinch;
        best
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample(p: &mut Pointer, input: Input) -> (Pos2, bool) {
        let hit = p.hit_test(
            input,
            Canvas {
                pose: Mat4::IDENTITY,
                size: vec2(600., 400.),
                scale: 0.001,
            },
        );
        p.events(hit);
        let (_, point, held) = hit.unwrap();
        (point, held)
    }
    #[test]
    fn pinch_drags_sliders_with_palm_in_both_hands() {
        for i in 0..2 {
            let mut p = Pointer::default();
            let mut input = Input::default();
            input.pads[i].joints = Some([Vec3::Z * 0.2; 25]);
            input.pads[i].grip = Some(Mat4::from_translation(Vec3::Z * 0.2));
            input.pads[i].aim = input.pads[i].grip;
            let start = sample(&mut p, input).0;
            input.pads[i].press = true;
            assert_eq!(sample(&mut p, input), (start, true));
            input.pads[i].grip = Some(Mat4::from_translation(Vec3::new(0.06, 0., 0.2)));
            let end = sample(&mut p, input).0;
            assert!((end.x - start.x - 60.).abs() < 0.001);
            input.pads[i].press = false;
            assert_eq!(sample(&mut p, input), (end, false));
        }
    }
    #[test]
    fn poke_releases_at_last_point_and_loss_cancels() {
        let mut p = Pointer::default();
        let mut input = Input::default();
        input.pads[1].joints = Some([Vec3::Z * 0.04; 25]);
        let (point, down) = sample(&mut p, input);
        assert!(!down);
        input.pads[1].joints = Some([Vec3::ZERO; 25]);
        assert_eq!(sample(&mut p, input), (point, true));
        input.pads[1].joints = Some([Vec3::Z * 0.08; 25]);
        assert_eq!(sample(&mut p, input), (point, false));
        input.pads[1].joints = Some([Vec3::ZERO; 25]);
        assert!(sample(&mut p, input).1);
        assert!(
            matches!(p.events(None).first(),Some(Event::PointerButton{pressed:false,pos,..}) if pos.x<0.)
        );
        assert!(!p.down);
    }
    #[test]
    fn click_requires_release_on_the_same_panel() {
        let mut p = Pointer::default();
        let at = Pos2::new(40., 40.);
        p.events(Some((0, at, false)));
        assert!(matches!(
            p.events(Some((0, at, true))).last(),
            Some(Event::PointerButton { pressed: true, .. })
        ));
        assert!(matches!(
            p.events(Some((0, at, false))).last(),
            Some(Event::PointerButton { pressed: false, .. })
        ));
        assert!(matches!(p.events(None).last(), Some(Event::PointerGone)));
    }
}
