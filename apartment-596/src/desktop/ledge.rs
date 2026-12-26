use crate::profile::LedgeSettings;
use eframe::egui::{Pos2, Rect, Vec2};
use glam::{Quat, Vec3};

/// Maximum distance between the unsnapped hip anchor and an edge while dragging.
const PROBE_RADIUS: f32 = 56.;
/// The pointer can also target a visible title bar or dock directly.
const POINTER_RADIUS: f32 = 32.;
/// Keep the current preview through small hand movements on the boundary.
const EXIT_MARGIN: f32 = 14.;
/// Horizontal margin inside the ledge edges so the character doesn't float off a corner.
const EDGE_INSET: f32 = 24.;

#[derive(Clone, Debug)]
pub(super) struct Surface {
    pub id: String,
    pub rect: Rect,
    pub z: i64,
    pub is_self: bool,
    pub is_dock: bool,
    pub visible: bool,
    pub fullscreen: bool,
}

impl Surface {
    fn available(&self, settings: LedgeSettings, wake_dock: bool) -> bool {
        let enabled = if self.is_dock { settings.snap_to_dock } else { settings.snap_to_windows };
        #[cfg(target_os = "windows")]
        if self.rect.width() < 80. || self.rect.height() < (if self.is_dock { 8. } else { 30. }) {
            return false;
        }
        // Shoji publishes the dock's resting rectangle even during its slide out of view.
        let visible = self.visible || (wake_dock && self.is_dock && self.id.starts_with("dock:"));
        enabled && visible && !self.is_self && !self.fullscreen
            && self.rect.width() >= EDGE_INSET * 2. && self.rect.height() > 0.
    }

    fn contact_x(&self, x: f32) -> f32 {
        x.clamp(self.rect.left() + EDGE_INSET, self.rect.right() - EDGE_INSET)
    }

    // Even a window that cannot be selected (e.g. fullscreen) can cover a lower edge.
    fn exposed_room(&self, x: f32, surfaces: &[Surface]) -> Option<Vec2> {
        let y = self.rect.top();
        let (mut left, mut right) = (self.rect.left(), self.rect.right());
        for other in surfaces {
            let r = other.rect;
            if other.z <= self.z || other.is_self || !other.visible || y < r.top() || y >= r.bottom() {
                continue;
            }
            if r.right() <= x {
                left = left.max(r.right());
            } else if r.left() > x {
                right = right.min(r.left());
            } else {
                return None;
            }
        }
        Some(Vec2::new(x - left, right - x))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LedgePosture {
    /// Sitting on a regular window's upper titlebar/edge.
    Sit,
    /// Lounging / lying along a bottom hotbar or dock.
    Lounge,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum LedgePose {
    #[default]
    Dangle,
    CrossAnkles,
    Brace,
    Tuck,
    Side,
    Prone,
    Recline,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LedgeStyle {
    pub(super) pose: LedgePose,
    pub(super) mirrored: bool,
    pub(super) started_at: u64,
}

impl LedgeStyle {
    // View scale is half the normalized body height. Leave space for hair and pointed toes.
    pub(super) fn fit_scale(scale: f32, width: f32) -> f32 {
        scale.min(width * 0.43)
    }

    pub(crate) fn lying(self) -> bool {
        matches!(self.pose, LedgePose::Side | LedgePose::Prone | LedgePose::Recline)
    }
}

/// Subtract fabric and hanging accessories behind the window. Keeping the visible
/// triangles in barycentric coordinates lets the rig reuse its UV/normal split.
pub(super) struct WindowClip {
    rotation: Quat,
    bounds: Rect,
    depth: f32,
    polygon: Vec<Vec3>,
    inside: Vec<Vec3>,
    outside: Vec<Vec3>,
    visible: Vec<[Vec3; 3]>,
}

impl WindowClip {
    pub fn new(view: super::scene::View, window: Rect, hips: Vec3) -> Self {
        let rotation = view.rot();
        let local = |p: Pos2| ((p - view.center) / view.scale).to_pos2();
        Self {
            rotation,
            bounds: Rect::from_min_max(local(window.min), local(window.max)),
            depth: (rotation * hips).z,
            polygon: Vec::new(), inside: Vec::new(), outside: Vec::new(), visible: Vec::new(),
        }
    }

    /// None keeps the original indexed face. An empty slice hides it entirely.
    pub fn clip(&mut self, vertices: [Vec3; 3]) -> Option<&[[Vec3; 3]]> {
        let [a, b, c] = vertices.map(|p| self.rotation * p);
        let x = Vec3::new(a.x, b.x, c.x);
        let y = -Vec3::new(a.y, b.y, c.y);
        let z = Vec3::new(a.z, b.z, c.z);
        // Positive distances are inside the occluder. Its front goes through
        // the hips, leaving folds draped over the lap in front of the window.
        let planes = [
            y - Vec3::splat(self.bounds.top()), Vec3::splat(self.depth) - z,
            x - Vec3::splat(self.bounds.left()), Vec3::splat(self.bounds.right()) - x,
            Vec3::splat(self.bounds.bottom()) - y,
        ];
        if planes.iter().any(|d| d.max_element() <= 0.) { return None; }
        self.visible.clear();
        if planes.iter().all(|d| d.min_element() >= 0.) { return Some(&[]); }

        self.polygon.clear();
        self.polygon.extend([Vec3::X, Vec3::Y, Vec3::Z]);
        for plane in planes {
            if plane.min_element() >= 0. { continue; }
            // Emit the outside once. Only the inside can be hidden by the
            // remaining planes, even when a triangle straddles a window corner.
            self.inside.clear();
            self.outside.clear();
            let mut prev = *self.polygon.last()?;
            let mut from = plane.dot(prev);
            for &point in &self.polygon {
                let to = plane.dot(point);
                if (from < 0. && to > 0.) || (from > 0. && to < 0.) {
                    let cut = prev.lerp(point, from / (from - to));
                    self.inside.push(cut);
                    self.outside.push(cut);
                }
                if to >= 0. { self.inside.push(point); }
                if to <= 0. { self.outside.push(point); }
                prev = point;
                from = to;
            }
            for i in 2..self.outside.len() {
                self.visible.push([self.outside[0], self.outside[i - 1], self.outside[i]]);
            }
            if self.inside.len() < 3 { break; }
            std::mem::swap(&mut self.polygon, &mut self.inside);
        }
        debug_assert!(self.visible.iter().all(|face| planes.iter().any(|d| {
            let tolerance = 8. * f32::EPSILON * d.abs().max_element().max(1.);
            face.iter().all(|&bary| d.dot(bary) <= tolerance)
        })));
        Some(&self.visible)
    }
}

#[derive(Clone, Debug)]
pub(super) struct LedgeSnap {
    pub surface_id: String,
    pub new_surface: bool,
    pub posture: LedgePosture,
    /// Target logical outer window position `(x, y)` to rest on the ledge.
    pub target_pos: Pos2,
    /// Anchor point on the ledge surface (used to keep the compositor dock visible).
    pub probe: Pos2,
    /// Uncovered length of the edge to the left and right of the hip contact.
    pub room: Vec2,
}

impl LedgeSnap {
    pub fn room_to_lie(&self, half_height: f32) -> bool {
        self.room.min_elem() >= half_height * 0.88 && self.room.max_elem() >= half_height
    }

    pub fn choose_style(&self, half_height: f32, state: &crate::Companion) -> LedgeStyle {
        use std::hash::{BuildHasher, RandomState};
        use LedgePose::*;

        // The pelvis stays at the drop point. Only stretch out on a continuous, exposed edge.
        let wide = self.room_to_lie(half_height);
        let choices: &[LedgePose] = match (self.posture, wide) {
            (LedgePosture::Sit, false) => &[Dangle, CrossAnkles, Brace, Tuck],
            (LedgePosture::Sit, true) => &[Dangle, CrossAnkles, Brace, Tuck, Side, Prone, Recline],
            (LedgePosture::Lounge, true) => &[Side, Prone, Recline],
            // There is usually no screen below a taskbar for dangling shins.
            (LedgePosture::Lounge, false) => &[Tuck],
        };
        let bits = RandomState::new().hash_one(state.now());
        let previous = state.ledge_style.map(|old| old.pose);
        let skip = choices.iter().position(|&p| Some(p) == previous).filter(|_| choices.len() > 1);
        let index = bits as usize % (choices.len() - usize::from(skip.is_some()));
        let pose = choices[index + usize::from(skip.is_some_and(|i| index >= i))];
        let mirrored = match state.ledge_style {
            Some(old) if old.pose == pose => !old.mirrored,
            _ => bits >> 63 != 0,
        };
        let mut style = LedgeStyle { pose, mirrored, started_at: state.now() };
        if style.lying() && self.room.min_elem() < half_height {
            // The longer leg side points away from the head, also when the avatar faces back.
            style.mirrored = (self.room.x < self.room.y) ^ (state.turn_fraction() > 0.5);
        }
        style
    }
}

#[derive(Default)]
pub(super) struct LedgeTracker {
    active: Option<ActiveLedge>,
}

#[derive(Clone, Debug)]
struct ActiveLedge {
    snap: LedgeSnap,
    surface_rect: Rect,
    window_clip: Option<Rect>,
    offset_x: f32,
    #[cfg(target_os = "linux")]
    seen: std::time::Instant,
}

impl LedgeTracker {
    pub fn active_id(&self) -> Option<&str> {
        self.active.as_ref().map(|a| a.snap.surface_id.as_str())
    }

    // Keep the last client-space bounds through a brief compositor reconnect.
    pub fn place_overlay(&mut self, origin: Pos2, screen_min: Pos2, scale: Vec2) {
        let Some(active) = self.active.as_mut().filter(|a| a.snap.posture == LedgePosture::Sit) else { return };
        let rect = active.surface_rect;
        active.window_clip = Some(Rect::from_min_size(
            screen_min + (rect.min - origin) / scale, rect.size() / scale,
        ));
    }

    pub fn window_clip(&self) -> Option<Rect> {
        self.active.as_ref()?.window_clip
    }

    pub fn clear(&mut self) {
        self.active = None;
    }

    // Keep an established pose through one Shoji input timeout (500 ms) and reconnect
    // (700 ms). A fresh list without the window still goes through update_at_probe.
    #[cfg(target_os = "linux")]
    pub fn while_reconnecting(&self, now: std::time::Instant) -> Option<LedgeSnap> {
        let active = self.active.as_ref()?;
        (now.duration_since(active.seen) < std::time::Duration::from_millis(1500))
            .then(|| LedgeSnap { new_surface: false, ..active.snap.clone() })
    }

    // Floating Shoji overlays also snap when their original foot line reaches an edge.
    #[cfg(target_os = "linux")]
    pub fn catch_at_feet(
        &mut self,
        settings: LedgeSettings,
        window: Rect,
        probe_offset: Vec2,
        surfaces: &[Surface],
    ) -> Option<LedgeSnap> {
        let x = window.center().x;
        let y = window.top() + window.height() * 0.84;
        let mut best: Option<(&Surface, f32)> = None;
        for surface in surfaces {
            let rect = surface.rect;
            let dy = (y - rect.top()).abs();
            let tolerance = if surface.is_dock { 64. } else { 48. };
            if !settings.enabled || !surface.available(settings, false)
                || x < rect.left() + EDGE_INSET * 0.5 || x > rect.right() - EDGE_INSET * 0.5
                || dy > tolerance
                || surface.exposed_room(surface.contact_x(x), surfaces).is_none()
            {
                continue;
            }
            let score = dy - if surface.is_dock { 12. } else { 0. };
            if best.is_none_or(|(prev, prev_score)| {
                if surface.is_dock == prev.is_dock && surface.z != prev.z {
                    surface.z > prev.z
                } else {
                    score < prev_score
                }
            }) {
                best = Some((surface, score));
            }
        }
        let (surface, _) = best?;
        self.snap(surface, x, probe_offset, surfaces, true)
    }

    pub fn update_at_probe(
        &mut self,
        settings: LedgeSettings,
        origin: Pos2,
        probe_offset: Vec2,
        seeking: bool,
        cursor: Option<Pos2>,
        surfaces: &[Surface],
    ) -> Option<LedgeSnap> {
        let previous = self.active.take();
        if !settings.enabled {
            return None;
        }

        let (surface, x) = if seeking {
            let anchor = origin + probe_offset;
            let closest = |point: Pos2, radius: f32, pointing: bool| {
                surfaces.iter().filter_map(|s| {
                    let y = s.rect.top();
                    // Dropping on an icon or the bottom reveal strip still lands on the upper edge.
                    let on_bar = pointing && s.is_dock && point.y >= y;
                    let distance = if on_bar { (point.y - s.rect.bottom()).max(0.) } else { (point.y - y).abs() };
                    let current = previous.as_ref().is_some_and(|p| p.snap.surface_id == s.id);
                    let limit = if current { radius + EXIT_MARGIN } else { radius };
                    // A high torso grip can leave a gap between the hip and pointer radii.
                    let between = current && cursor.is_some_and(|p| (p.y - y) * (anchor.y - y) <= 0.);
                    if (distance > limit && !between) || point.x < s.rect.left() || point.x >= s.rect.right()
                        || !s.available(settings, current || on_bar)
                    {
                        return None;
                    }
                    // Both the pointer and the final inset hip contact must be exposed.
                    let contact = s.contact_x(anchor.x);
                    let room = s.exposed_room(contact, surfaces)?;
                    let dx = point.x - contact;
                    (dx >= -room.x && dx < room.y).then_some((s, distance))
                }).min_by(|(a, da), (b, db)| da.total_cmp(db).then_with(|| b.z.cmp(&a.z)))
                    .map(|(surface, _)| surface)
            };
            let surface = cursor.and_then(|cursor| closest(cursor, POINTER_RADIUS, true))
                .or_else(|| closest(anchor, PROBE_RADIUS, false))?;
            (surface, anchor.x)
        } else {
            let current = previous.as_ref()?;
            let surface = surfaces.iter().find(|s| s.id == current.snap.surface_id && s.available(settings, true))?;
            (surface, surface.rect.left() + current.offset_x)
        };
        let changed = previous.is_none_or(|p| p.snap.surface_id != surface.id);
        // Occlusion matters when picking a ledge. Once seated, track the actual window
        // through transient overlays, just as the Windows backend does via active_surface.
        let blockers = if seeking { surfaces } else { &[] };
        self.snap(surface, x, probe_offset, blockers, changed)
    }

    fn snap(&mut self, surface: &Surface, x: f32, probe_offset: Vec2, surfaces: &[Surface], new_surface: bool) -> Option<LedgeSnap> {
        let x = surface.contact_x(x);
        let room = surface.exposed_room(x, surfaces)?;
        let probe = Pos2::new(x, surface.rect.top());
        let snap = LedgeSnap {
            surface_id: surface.id.clone(),
            new_surface,
            posture: if surface.is_dock { LedgePosture::Lounge } else { LedgePosture::Sit },
            target_pos: probe - probe_offset,
            probe,
            room,
        };
        self.active = Some(ActiveLedge {
            snap: snap.clone(),
            surface_rect: surface.rect,
            window_clip: None,
            offset_x: x - surface.rect.left(),
            #[cfg(target_os = "linux")]
            seen: std::time::Instant::now(),
        });
        Some(snap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn surface(id: &str, left: f32, top: f32, is_dock: bool) -> Surface {
        Surface {
            id: id.into(),
            rect: Rect::from_min_size(pos2(left, top), vec2(600., 200.)),
            z: 0,
            is_self: false,
            is_dock,
            visible: true,
            fullscreen: false,
        }
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn reconnect_can_hold_a_seat_but_cannot_create_or_extend_it() {
        use std::time::Duration;
        let mut tracker = LedgeTracker::default();
        let window = surface("window", 0., 300., false);
        let origin = pos2(100., 50.);
        let offset = vec2(140., 250.);
        assert!(tracker.while_reconnecting(std::time::Instant::now()).is_none());
        let snap = tracker.update_at_probe(LedgeSettings::default(), origin, offset, true, None, &[window]).unwrap();
        let seen = tracker.active.as_ref().unwrap().seen;
        let held = tracker.while_reconnecting(seen + Duration::from_millis(1200)).unwrap();
        assert!(!held.new_surface);
        assert_eq!(held.probe, snap.probe);
        assert!(tracker.while_reconnecting(seen + Duration::from_secs(2)).is_none());
    }

    #[test]
    fn capture_overlay_preserves_an_existing_seat_but_blocks_a_new_drop() {
        let settings = LedgeSettings::default();
        let origin = pos2(100., 50.);
        let offset = vec2(140., 250.);
        let mut window = surface("window", 0., 300., false);
        let mut overlay = surface("capture", 0., 0., false);
        overlay.rect = Rect::from_min_size(Pos2::ZERO, vec2(1920., 1080.));
        overlay.z = 1;
        overlay.fullscreen = true;
        let mut tracker = LedgeTracker::default();
        let initial = tracker.update_at_probe(settings, origin, offset, true, None, std::slice::from_ref(&window)).unwrap();
        let covered = [window.clone(), overlay];
        assert!(LedgeTracker::default().update_at_probe(settings, origin, offset, true, None, &covered).is_none());
        let held = tracker.update_at_probe(settings, origin, offset, false, None, &covered).unwrap();
        assert!(!held.new_surface);
        assert_eq!(held.probe, initial.probe);
        let restored = tracker.update_at_probe(settings, origin, offset, false, None, std::slice::from_ref(&window)).unwrap();
        assert!(!restored.new_surface);
        assert_eq!(restored.probe, initial.probe);
        window.visible = false;
        assert!(tracker.update_at_probe(settings, origin, offset, false, None, &[window]).is_none());
        assert!(tracker.active_id().is_none());
    }

    #[test]
    fn drop_attaches_to_the_nearest_edge_and_follows_its_window() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(-700., 100.);
        let offset = vec2(200., 300.);
        let mut window = surface("window", -610., 410., false);
        let mut other = surface("foreground", -600., 430., false);
        other.z = 1;
        let sources = [other, window.clone()];

        assert!(tracker.update_at_probe(settings, origin, offset, false, None, &sources).is_none());
        let snap = tracker.update_at_probe(settings, origin, offset, true, None, &sources).unwrap();
        assert_eq!(snap.surface_id, "window");
        assert_eq!(snap.target_pos, pos2(-700., 110.));
        assert_eq!(snap.posture, LedgePosture::Sit);

        window.rect = window.rect.translate(vec2(30., 25.));
        let moved = tracker.update_at_probe(settings, snap.target_pos, offset, false, None, &[window]).unwrap();
        assert_eq!(moved.probe, snap.probe + vec2(30., 25.));

        assert!(tracker.update_at_probe(settings, moved.target_pos, offset, false, None, &[]).is_none());
        assert!(tracker.active_id().is_none());
    }

    #[test]
    fn drop_respects_enabled_surfaces_and_edge_distance() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(0., 730.);
        let offset = vec2(10., 150.);
        let mut fullscreen = surface("fullscreen", 0., 880., false);
        fullscreen.fullscreen = true;
        let dock = surface("taskbar", 0., 900., true);
        let sources = [fullscreen, dock];

        let windows_only = LedgeSettings { snap_to_dock: false, ..settings };
        assert!(tracker.update_at_probe(windows_only, origin, offset, true, None, &sources).is_none());
        assert!(tracker.update_at_probe(settings, pos2(0., 600.), offset, true, None, &sources).is_none());

        let snap = tracker.update_at_probe(settings, origin, offset, true, None, &sources).unwrap();
        assert_eq!(snap.posture, LedgePosture::Lounge);
        assert_eq!(snap.probe, pos2(EDGE_INSET, 900.));
        assert!(tracker.update_at_probe(windows_only, snap.target_pos, offset, false, None, &sources).is_none());
        assert!(tracker.active_id().is_none());
    }

    #[test]
    fn cursor_drop_uses_the_targeted_edge_when_the_hips_are_below_it() {
        let mut tracker = LedgeTracker::default();
        let settings = LedgeSettings::default();
        let origin = pos2(0., 390.);
        let offset = vec2(200., 300.);
        let window = surface("window", 0., 590., false);
        let other = surface("other", 0., 700., false);
        let cursor = Some(pos2(200., 605.));
        assert!(tracker.update_at_probe(settings, origin, offset, true, None, &[window.clone()]).is_none());

        let snap = tracker.update_at_probe(settings, origin, offset, true, cursor, &[other, window]).unwrap();
        assert_eq!(snap.surface_id, "window");
        assert_eq!(snap.target_pos, pos2(0., 290.));
    }
}
