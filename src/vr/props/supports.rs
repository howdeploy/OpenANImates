//! Physics-only alternatives to coarse furniture volumes used by navigation.
//! Tops in tools/apartment are measured from the room floor.
use super::{Object, Room, Vec3};
use glam::vec3;

pub(super) fn boxes(room: &Room) -> Vec<(Vec3, Vec3)> {
    let mut blocks = Vec::with_capacity(115);
    for y in [-0.06, 3.06] {
        blocks.push((vec3(1., y, 3.4), vec3(8., 0.06, 8.)));
    }
    for (object, p, h) in room.volumes() {
        match object {
            Object::Bath => super::water::shell(&mut blocks),
            Object::Resident | Object::Mug | Object::Light(_) | Object::CeilingSwitch => {}
            Object::Closet => {
                for y in [0.106, 0.683, 1.201, 1.719, 2.237] {
                    blocks.push((vec3(2.541, y, 1.67), vec3(0.329, 0.029, 1.022)));
                }
                for z in [0.64, 2.70] {
                    blocks.push((vec3(2.458, 1.14, z), vec3(0.459, 1.14, 0.02)));
                }
                blocks.push((vec3(2.892, 1.14, 1.67), vec3(0.0255, 1.14, 1.021)));
                blocks.push((
                    vec3(2.066, 1.158, 1.17 + room.slide),
                    vec3(0.027, 1.068, 0.507),
                ));
                blocks.push((vec3(2.167, 1.158, 2.17), vec3(0.027, 1.068, 0.507)));
            }
            Object::MediaUnit => {
                blocks.push((vec3(3.654, 0.139, 7.45), vec3(0.257, 0.023, 1.304)));
                blocks.push((vec3(3.654, 0.566, 7.45), vec3(0.263, 0.023, 1.315)));
                for z in [6.545, 8.355] {
                    blocks.push((vec3(3.654, 0.3525, z), vec3(0.248, 0.19, 0.387)));
                }
            }
            Object::Console => blocks.push((vec3(3.606, 0.438, 7.45), vec3(0.176, 0.076, 0.26))),
            Object::Workbench if p.y < 1. => {
                blocks.push((vec3(p.x, 0.425, p.z), vec3(h.x, 0.425, h.z)))
            }
            Object::Solid
                if super::super::super::furniture::SLOTS
                    .iter()
                    .any(|slot| slot.id == "vanity" && slot.centre == p) =>
            {
                blocks.push((vec3(p.x, 0.238, 6.664), vec3(0.4475, 0.017, 0.237)));
                blocks.push((vec3(p.x, 0.656, p.z), vec3(0.481, 0.232, 0.269)));
                blocks.push((vec3(p.x, 0.958, 6.617), vec3(0.251, 0.070, 0.17)));
            }
            _ => blocks.push((p, h)),
        }
    }
    for y in [1.128, 1.598] {
        blocks.push((vec3(6.419, y, 6.147), vec3(0.1115, 0.012, 0.342)));
    }
    for y in [1.855, 2.383] {
        blocks.push((vec3(-2.753, y, 0.69), vec3(0.191, 0.0315, 0.922)));
    }
    blocks.push((vec3(2.742, 1.793, -1.105), vec3(0.196, 0.0285, 1.0175)));
    blocks.push((vec3(-3.72, 1.99, 6.46), vec3(0.19, 0.02, 0.76)));
    blocks.push((vec3(-2.51, 0.927, 9.53), vec3(0.851, 0.032, 0.0885)));
    blocks
}
