use super::*;
impl Props {
    pub(in crate::ui::game::vr) fn apply(&self, p: &mut interior::Pose) {
        for id in self.sim.keys() {
            let Some(m) = self.matrix(id) else { continue };
            match id {
                Item::Duck(j) => p.ducks[j] = m,
                Item::Baked(i) => p.kitchen[i] = m * Mat4::from_translation(-tableware::centre(i)),
                Item::Prop(o) => match o {
                    Object::Book(j) => p.books[j] = m,
                    Object::Game(j) => p.games[j] = m,
                    Object::Kit(j) => p.accessories[j] = m,
                    Object::Phone => p.phone = m,
                    Object::Remote => p.remote = m,
                    Object::Mug => p.cup = m,
                    _ => {}
                },
            }
        }
    }
}
impl Room {
    pub(in crate::ui::game) fn vr_displaced(&self, obj: Object) -> bool {
        self.vr.items.sim.keys().any(|id| id == Item::Prop(obj))
    }
    pub(in crate::ui::game) fn vr_duck_position(&self, j: usize) -> Option<Vec3> {
        self.vr
            .items
            .matrix(Item::Duck(j))
            .map(|m| m.w_axis.truncate())
    }
    pub(in crate::ui::game) fn vr_loose_location(&self, obj: Object, home: Vec3) -> Vec3 {
        self.vr.items.location(obj, home)
    }
    pub(in crate::ui::game) fn vr_physics_aim(
        &self,
        p: Vec3,
        dir: Vec3,
        max: f32,
    ) -> Option<(Option<Object>, f32)> {
        match self.vr.items.ray(p, dir, max)? {
            (Item::Prop(obj), d) => Some((Some(obj), d)),
            _ => None,
        }
    }
}
