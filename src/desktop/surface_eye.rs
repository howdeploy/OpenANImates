//! A second surface renderer lives entirely on the OpenXR context thread.
use super::{
    egui, glow, skin, Arc, Assets, Geometry, HasContext, Mat4, Renderer, Resident, RoomPass,
};

use super::{Range, Vec3, FLOATS_PER_VERTEX};

// The inverse of an asymmetric perspective projection maps the X and Y axes
// to eye right/up directions and the homogeneous Z axis to the eye origin.
// Keep all three in the same space as the shared, posed avatar vertices.
pub(super) fn basis(projection: Mat4) -> Mat4 {
    let inv = projection.inverse();
    let right = inv.x_axis.truncate().normalize();
    let up = inv.y_axis.truncate().normalize();
    Mat4::from_cols(
        right.extend(0.),
        up.extend(0.),
        right.cross(up).extend(0.),
        inv.z_axis / inv.z_axis.w,
    )
}

#[derive(Default)]
pub(super) struct BlendCache {
    back: Vec3,
    triangles: Vec<(i32, f32, usize, usize)>,
    indices: Vec<u32>,
    ranges: Vec<Range>,
}

impl BlendCache {
    // GPU skinning only appends solid draws. Transparent triangles are the
    // contiguous tail of the CPU index buffer, already grouped by render queue.
    pub(super) unsafe fn prepare(
        &mut self,
        gl: &glow::Context,
        geo: &Geometry,
        assets: &Assets,
        back: Vec3,
        changed: bool,
        left: bool,
    ) -> &[Range] {
        if geo.blend.is_empty() {
            self.ranges.clear();
            return &self.ranges;
        }
        // Keep one stable ordering for the pair, even with canted displays.
        // On repeated snapshots only a >2 degree turn warrants another sort.
        if !changed && (!left || self.back.dot(back) >= 2_f32.to_radians().cos()) {
            return &self.ranges;
        }
        let first = geo.blend[0].start;
        self.sort(geo, assets, back, first);
        let bytes =
            std::slice::from_raw_parts(self.indices.as_ptr().cast::<u8>(), self.indices.len() * 4);
        gl.buffer_sub_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, first * 4, bytes);
        &self.ranges
    }

    fn sort(&mut self, geo: &Geometry, assets: &Assets, back: Vec3, first: i32) {
        self.back = back;
        self.triangles.clear();
        let axis = back * Vec3::from_array(geo.clip_scale);
        for range in &geo.blend {
            let order = assets
                .materials
                .get(range.material)
                .map_or(0, |m| m.blend_order);
            for start in (range.start as usize..(range.start + range.count) as usize).step_by(3) {
                let depth = geo.indices[start..start + 3]
                    .iter()
                    .map(|&idx| {
                        let vertex = &geo.vertices[idx as usize * FLOATS_PER_VERTEX..];
                        axis.dot(Vec3::from_slice(vertex))
                    })
                    .sum::<f32>();
                self.triangles.push((order, depth, start, range.material));
            }
        }
        self.triangles.sort_unstable_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });
        self.indices.clear();
        self.ranges.clear();
        for &(_, _, offset, material) in &self.triangles {
            if self.ranges.last().is_none_or(|r| r.material != material) {
                self.ranges.push(Range {
                    material,
                    start: first + self.indices.len() as i32,
                    count: 0,
                    skinned: false,
                });
            }
            self.ranges.last_mut().unwrap().count += 3;
            self.indices
                .extend_from_slice(&geo.indices[offset..offset + 3]);
        }
    }
}

impl Renderer {
    pub(in crate::ui) unsafe fn new_eye(gl: &glow::Context) -> Result<Self, String> {
        Self::with_header(gl, "#version 330 core\n#define XR_EYE 1\n")
    }

    /// The caller owns the eye framebuffer and keeps this renderer's WGL context current.
    pub(in crate::ui) unsafe fn draw_eye(
        &self,
        gl: &glow::Context,
        geo: &Arc<Geometry>,
        assets: &Arc<Assets>,
        rect: egui::Rect,
        vp: Mat4,
        room_pass: &mut RoomPass<'_>,
        index: usize,
    ) -> Result<(), String> {
        let room = geo
            .room
            .as_ref()
            .ok_or("Missing room transform for XR avatar")?;
        self.install_eye(gl, assets, geo.skin.is_some())?;
        // Geometry is immutable. Both eyes use one upload and one light-space shadow pass.
        self.draw_projected(
            gl,
            geo,
            assets,
            rect,
            0.,
            Some((vp * room.world, index == 0)),
            Some(room_pass),
        );
        Ok(())
    }

    unsafe fn install_eye(
        &self,
        gl: &glow::Context,
        assets: &Arc<Assets>,
        needs_skin: bool,
    ) -> Result<(), String> {
        let mut slot = self.resident.lock().unwrap();
        if let Some(resident) = slot.as_ref().filter(|r| Arc::ptr_eq(&r.owner, assets)) {
            if !needs_skin || resident.skin.is_some() {
                return Ok(());
            }
        }
        let limit = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(0) as u32;
        // A GPU-skinned snapshot omits those primitives from the CPU stream.
        // Reject an incompatible context instead of displaying a partial character.
        let bind = assets.eye_bind.get().filter(|bind| {
            self.locations.contains_key("skinPalette") && bind.joints <= limit as usize
        });
        if needs_skin && bind.is_none() {
            return Err("Missing GPU skinning data or support on the OpenXR context".into());
        }
        let mut next = Resident {
            owner: assets.clone(),
            textures: Self::upload_images(gl, assets, limit)?,
            skin: None,
        };
        if let Some(bind) = bind {
            match skin::Buffers::new(gl, bind) {
                Ok(buffers) => next.skin = Some(buffers),
                Err(error) => {
                    next.destroy(gl);
                    return Err(error);
                }
            }
        }
        if let Some(previous) = slot.replace(next) {
            previous.destroy(gl);
        }
        *self.uploaded.lock().unwrap() = Default::default();
        for (_, mask) in self.nylon_textures.lock().unwrap().drain() {
            gl.delete_texture(mask.texture);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Material, Model, View};
    use super::*;

    #[test]
    fn asymmetric_eye_ignores_desktop_rotation_and_scale() {
        let mut projection = Mat4::perspective_rh_gl(1.2, 1.1, 0.025, 80.);
        projection.z_axis.x = -0.17;
        projection.z_axis.y = 0.08;
        let rotation = glam::Quat::from_rotation_y(1.2);
        let position = Vec3::new(1.4, 0.6, -2.3);
        let camera = Mat4::from_scale_rotation_translation(Vec3::splat(1.8), rotation, position);
        let expected = Mat4::from_rotation_translation(rotation, position);
        assert!(basis(projection * camera.inverse()).abs_diff_eq(expected, 1e-4));
    }

    #[test]
    fn transparent_sort_tracks_head_turn_and_keeps_material_priority() {
        let assets = Assets::new(
            vec![
                Material::default(),
                Material {
                    blend_order: 2,
                    ..Material::default()
                },
            ],
            Default::default(),
            None,
        );
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(440., 610.));
        let view = View::new(rect, 1., crate::Pose::Front);
        let mut geo = Geometry::new(
            &Model::default(),
            &[],
            &assets,
            view,
            rect,
            Default::default(),
        );
        geo.clip_scale = [1., 1., -1.];
        geo.vertices = vec![0.; 3 * FLOATS_PER_VERTEX];
        geo.vertices[2] = 1.;
        geo.vertices[FLOATS_PER_VERTEX + 2] = -1.;
        geo.vertices[2 * FLOATS_PER_VERTEX + 2] = 2.;
        geo.indices = vec![0, 0, 0, 1, 1, 1, 2, 2, 2];
        geo.blend = vec![
            Range {
                material: 0,
                start: 0,
                count: 6,
                skinned: false,
            },
            Range {
                material: 1,
                start: 6,
                count: 3,
                skinned: false,
            },
        ];
        let mut cache = BlendCache::default();
        cache.sort(&geo, &assets, Vec3::Z, 0);
        assert_eq!(cache.indices, geo.indices);
        cache.sort(&geo, &assets, -Vec3::Z, 0);
        assert_eq!(cache.indices, [1, 1, 1, 0, 0, 0, 2, 2, 2]);
        assert_eq!(cache.ranges.len(), 2);
    }
}
