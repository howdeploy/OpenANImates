use super::{Object, Vec3};
use room_physics::{Geometry as Shape, Material};
#[derive(Clone, Copy, PartialEq)]
pub(in crate::ui::game::vr) enum Item {
    Duck(usize),
    Baked(usize),
    Prop(Object),
}
impl Item {
    pub(in crate::ui::game::vr) fn label(self) -> &'static str {
        use Object::*;
        match self {
            Self::Duck(_) => "rubber duck",
            Self::Baked(0..=3) => "mandarin",
            Self::Baked(4..=5) => "cup",
            Self::Baked(6) => "spoon",
            Self::Baked(7) => "spatula",
            Self::Baked(9) => "pot",
            Self::Baked(10) => "soap dispenser",
            Self::Baked(8) => "whisk",
            Self::Baked(i) => super::tableware::entry(i).unwrap().label,
            Self::Prop(Phone) => "phone",
            Self::Prop(Remote) => "remote",
            Self::Prop(Mug) => "mug",
            Self::Prop(Book(_)) => "book",
            Self::Prop(Game(_)) => "game",
            Self::Prop(_) => "item",
        }
    }
    pub(super) fn properties(self) -> (Material, f32) {
        use Object::*;
        // Collider, mass in kg, restitution and impact tone in Hz.
        let (geometry, mass, restitution, hz) = match self {
            Self::Duck(j) => {
                let r = if j == 0 { 0.067 } else { 0.048 };
                (Shape::Sphere(r), 0.065, 0.42, 255.)
            }
            Self::Baked(0..=3) => (Shape::Sphere(0.044), 0.105, 0.27, 115.),
            Self::Baked(4..=5) => (Shape::Cylinder(0.048, 0.043), 0.26, 0.16, 1480.),
            Self::Baked(9) => (Shape::Cylinder(0.0885, 0.101), 1.2, 0.09, 380.),
            Self::Baked(10) => (Shape::Cylinder(0.104, 0.042), 0.34, 0.12, 210.),
            Self::Baked(i) if i >= 11 => {
                let info = super::tableware::entry(i).unwrap();
                let h = info.half;
                use super::tableware::catalog::Shape::*;
                match info.shape {
                    Round => (Shape::Cylinder(h.y, h.x), info.mass, 0.12, 350.),
                    Soft => (Shape::Box(h.x, h.y, h.z), info.mass, 0.02, 82.),
                    Box => (Shape::Box(h.x, h.y, h.z), info.mass, 0.10, 224.),
                }
            }
            Self::Baked(_) => (Shape::Capsule(0.149, 0.018), 0.095, 0.18, 580.),
            Self::Prop(Phone) => (Shape::Box(0.039, 0.005, 0.078), 0.19, 0.09, 440.),
            Self::Prop(Remote) => (Shape::Box(0.034, 0.014, 0.080), 0.14, 0.18, 330.),
            Self::Prop(Mug) => (Shape::Cylinder(0.059, 0.05), 0.34, 0.14, 1260.),
            Self::Prop(Book(_)) => (Shape::Box(0.099, 0.133, 0.033), 0.41, 0.06, 145.),
            Self::Prop(Game(2)) => (Shape::Box(0.027, 0.193, 0.098), 0.67, 0.08, 175.),
            Self::Prop(Game(_)) => (Shape::Box(0.037, 0.16, 0.14), 0.58, 0.08, 192.),
            Self::Prop(Kit(0)) => (Shape::Cylinder(0.016, 0.064), 0.31, 0.1, 900.),
            Self::Prop(Kit(1)) => (Shape::Box(0.021, 0.029, 0.009), 0.045, 0.22, 740.),
            _ => (Shape::Box(0.029, 0.045, 0.013), 0.06, 0.14, 240.),
        };
        let offset = Vec3::Y
            * match self {
                Self::Duck(0) => 0.067 * 0.68,
                Self::Duck(_) => 0.048 * 0.68,
                Self::Prop(Kit(0)) => 0.016,
                _ => 0.,
            };
        (
            Material {
                geometry,
                offset,
                mass,
                restitution,
            },
            hz,
        )
    }
}
