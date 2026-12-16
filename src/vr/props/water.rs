//! Approximate the sloped enamel with tiers. Never use the desktop
//! navigation volume as a lid over the water.
use super::super::{super::furniture::BATH, bath::inside};
use super::{Item, Props, Room, Vec3};
use glam::vec3;
use room_physics::Geometry;

pub(super) fn shell(boxes: &mut Vec<(Vec3, Vec3)>) {
    let at = vec3(BATH.x, 0., BATH.z);
    boxes.push((at + Vec3::Y * 0.06, vec3(0.464, 0.06, 0.982)));
    for (lo, hi, x, z) in [
        (0.12, 0.17, 0.252, 0.697),
        (0.17, 0.225, 0.29, 0.753),
        (0.225, 0.38, 0.311, 0.80),
        (0.38, 0.54, 0.34, 0.85),
        (0.54, 0.604, 0.365, 0.894),
    ] {
        let mid = at + Vec3::Y * ((hi + lo) * 0.5);
        let y = (hi - lo) * 0.5;
        for side in [-1., 1.] {
            boxes.push((
                mid + Vec3::X * (side * (x + 0.464) * 0.5),
                vec3((0.464 - x) * 0.5, y, 0.982),
            ));
            boxes.push((
                mid + Vec3::Z * (side * (z + 0.982) * 0.5),
                vec3(x, y, (0.982 - z) * 0.5),
            ));
        }
    }
}

impl Props {
    fn immerse(&mut self, id: Item, h: f32) -> Option<(Vec3, f32)> {
        let pose = self.matrix(id)?;
        let mat = id.properties().0;
        let p = pose.transform_point3(mat.offset);
        let y = pose.row(1).truncate().abs();
        let extent = match mat.geometry {
            Geometry::Sphere(r) => r,
            Geometry::Cylinder(half, r) => half * y.y + r * (1. - y.y * y.y).max(0.).sqrt(),
            Geometry::Box(x, h, z) => y.dot(vec3(x, h, z)),
            Geometry::Capsule(half, r) => half * y.y + r,
        };
        let depth = h + extent - p.y;
        let amount = if h > 0.123 && inside(p, h) && p.y > 0.10 {
            (depth / (2. * extent)).clamp(0., 1.)
        } else {
            0.
        };
        let was = self.wet.contains(&id);
        if amount <= 0. && !was {
            return None;
        }
        self.sim.set_immersion(id, amount);
        if amount > 0. && !was {
            self.wet.push(id);
            let speed = -self.sim.velocity(id)?.0.y;
            if speed > 0.18 {
                return Some((p, (speed * 0.22).clamp(0.18, 1.)));
            }
        } else if amount <= 0. {
            self.wet.retain(|k| *k != id);
        }
        None
    }
}
impl Room {
    pub(super) fn vr_water_bodies(&mut self) {
        let h = self.water.height();
        let mut splash = None;
        let active: Vec<_> = self.vr.items.sim.keys().collect();
        for id in active {
            if let Item::Duck(j) = id {
                if !self.water.ducks {
                    self.vr.items.take(id);
                    self.water.vr_detached[j] = false;
                    continue;
                }
                let Some(m) = self.vr.items.matrix(id) else {
                    continue;
                };
                let p = m.w_axis.truncate();
                if inside(p, h) && p.y < h + 0.06 {
                    let velocity = self.vr.items.sim.velocity(id).unwrap().0;
                    self.vr.items.take(id);
                    self.vr_float_duck(j, p, velocity);
                }
            } else if let Some(hit) = self.vr.items.immerse(id, h) {
                if splash.is_none_or(|(_, s)| s < hit.1) {
                    splash = Some(hit)
                }
            }
        }
        if let Some((at, power)) = splash {
            self.bath_splash(
                at,
                power,
                if power > 0.60 {
                    "BathSplash"
                } else {
                    "BathPlop"
                },
            );
            self.water.push_water(at, -Vec3::Y * power);
        }
    }
}
