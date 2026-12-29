struct Catcher {
    start: i32,
    count: i32,
    wall: [f32; 4],
    floor: [f32; 4],
    unit: [f32; 2],
    span: f32,
    metre: f32,
    contacts: [[f32; 4]; 2],
}
// Source-order bound visits. Unique vertices are included once; the
// unindexed face retains all three current posed corners. Keeping the same
// encounter order also preserves signed-zero min/max behavior.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum BoundItem { Unique(u32), Face(usize) }
// A triangle keeps its source indices across depth reordering.
struct Layout {
    topology_epoch:Option<u64>,
    mixed_bounds:Vec<BoundItem>,
    assets: Weak<Assets>,
    // Chart corners have independent UVs even when sharing an authored vertex ID.
    // Keep an exact signature; do not merge chart corners or discard picking metadata.
    charts: HashMap<usize, (usize,usize,[Vec2;3])>,
    // Stable source order is guaranteed only on the unsplit projection path.
    // Keep only vertices addressed by the current primitive ranges.
    source_ids: Vec<[u32; 3]>,
    bounds_ids: Vec<u32>,
    blended_faces: Vec<(i32, usize)>,
    solid_count: usize,
    dynamic_solid: Vec<(usize, usize)>,
    triangles: Vec<[u32; 3]>,
    pub serial: u32,
    pub first_cpu: usize,
    pub end_cpu: usize,
    end: usize,
}
pub(super) struct Geometry {
    camera_bounds: [f32; 4],
    quality: u8,
    shadow_blend: Vec<Range>,
    layout: Option<Layout>,
    rotated_slots:super::scene::lazy_source::RotatedSlots,
    #[cfg(test)]
    mixed_bounds_reused:bool,
    #[cfg(test)]
    probe_blend_keys:Vec<(i32,u32,usize,usize)>,

    blush: f32,
    metre: f32,
    shadow_direction: Vec3,
    light: Light,
    shader_preset: crate::profile::ShaderPreset,
    has_light: bool,
    self_shadow_scale: f32,
    gpu_skin: Option<Arc<super::gpu_skin::Frame>>,
    gpu_rotation: glam::Mat3,
    indices: Vec<u32>,
    vertices: Vec<f32>,
    solid: Vec<Range>,
    blend: Vec<Range>,
    outline_scale: f32,
    hair_dye_from: Option<[f32; 3]>,
    hair_dye: Option<[f32; 3]>,
    hair_dye_mix: f32,
    clip_scale: [f32; 3],
    clip_offset: [f32; 3],
    light_direction: Vec3,
    shadow_matrix: Mat4,
    head_light: Vec3,
    point: Vec3,
    nylon_masks: HashMap<usize, Arc<super::nylon::Mask>>,
    catcher: Option<Catcher>,
}
const FLOATS_PER_VERTEX: usize = 30;

// The table-driven GPU deformation uses slots 24..26; slots 27..29
// were zero in every current row. A nonnegative skin key can only be
// constructed from model.gpu_skin, which also enables C[45].y in dx12.rs.
// CPU rows have a negative key and never enter deform's legacy fallback.
// Keep the 30-float ABI and authored toon/AO UVs, unlike sharing mask UVs.
fn pack_damage_uv(row: &mut [f32; FLOATS_PER_VERTEX], uv: Option<Vec2>, gpu_table: bool) {
    if let Some(uv) = uv {
        debug_assert!(row[22] < 0. || gpu_table);
        debug_assert_eq!(&row[27..30], &[0.; 3]);
        row[27] = uv.x;
        row[28] = uv.y;
    }
}

#[cfg(test)]
mod damage_uv_tests {
    use super::*;

    #[test]
    fn mirrored_damage_charts_preserve_authored_material_uvs() {
        let mut original = [0.; FLOATS_PER_VERTEX];
        original[12] = 0.25;
        original[13] = 0.375;
        original[14] = 0.5;
        original[15] = 0.625;
        for (skin_key, table) in [(-1., false), (42., true)] {
            original[22] = skin_key;
            let (mut left, mut right) = (original, original);
            pack_damage_uv(&mut left, Some(Vec2::new(0.25, 0.375)), table);
            pack_damage_uv(&mut right, Some(Vec2::new(1.25, 0.375)), table);
            assert_eq!(&left[..27], &original[..27]);
            assert_eq!(&right[..27], &original[..27]);
            assert_eq!(&left[27..30], &[0.25, 0.375, 0.]);
            assert_eq!(&right[27..30], &[1.25, 0.375, 0.]);
            let mut plain = original;
            pack_damage_uv(&mut plain, None, table);
            assert_eq!(plain, original);
        }
    }
}
fn static_charts(model:&Model) -> bool {
    model.nylon_masks.is_empty() && model.nylon_faces.values().all(|f|
        f.bary == [Vec3::X,Vec3::Y,Vec3::Z])
}
impl Geometry {
    #[cfg(test)]
    pub(super) fn heel_test_stream(&self) -> (&[u32], &[f32]) { (&self.indices, &self.vertices) }
    #[cfg(test)]
    pub(super) fn heel_test_color_indices(&self, part:usize) -> Vec<u32> {
        self.solid.iter().chain(&self.blend).filter(|r| r.material==part)
            .flat_map(|r| self.indices[r.start as usize..(r.start+r.count) as usize].iter().copied()).collect()
    }
    fn gpu_layout_without_cpu_rows(&self)->bool {
        // GPU-only eligibility is independent of opacity. Blended ranges
        // still need the exact per-triangle view depth and original sort.
        self.gpu_skin.is_some() && self.layout.as_ref().is_some_and(|l|
            l.dynamic_solid.is_empty() && l.first_cpu==usize::MAX)
    }
    #[cfg(test)]
    pub(super) fn lazy_projection_probe_gpu_eligible(&self)->bool{
        self.gpu_layout_without_cpu_rows()
    }
    #[cfg(test)]
    pub(super) fn lazy_projection_probe_eligible(&self)->bool {
        // This is the actual prepared renderer layout, not a guess from GLB
        // material names. Only cached all-opaque rows driven by GPU skinning
        // need no per-face screen points on their warm color/depth pack path.
        self.gpu_skin.is_some() && self.blend.is_empty() &&
            self.layout.as_ref().is_some_and(|l|l.blended_faces.is_empty() &&
                l.dynamic_solid.is_empty() && l.first_cpu==usize::MAX)
    }
    #[cfg(test)]
    pub(super) fn lazy_projection_probe_layout_info(&self)->[usize;8] {
        let l=self.layout.as_ref();
        [usize::from(self.gpu_skin.is_some()),usize::from(l.is_some()),
            self.blend.iter().map(|r|r.count as usize/3).sum(),
            l.map_or(0,|l|l.blended_faces.len()),l.map_or(0,|l|l.dynamic_solid.len()),
            usize::from(l.is_some_and(|l|l.first_cpu!=usize::MAX)),
            usize::from(l.is_some_and(|l|l.topology_epoch.is_some())),
            l.map_or(0,|l|l.mixed_bounds.len())]
    }
    #[cfg(test)]
    pub(super) fn assert_lazy_projection_exact(&self,other:&Self) {
        metadata_cache_tests::exact_geometry(self,other);
        assert_eq!(self.probe_blend_keys,other.probe_blend_keys,"blend depth/source/order changed");
        // Compare all pose/correction rows bit-for-bit, independently of
        // geometry, before the actual FFI digest and pixel checks.
        match (&self.gpu_skin,&other.gpu_skin){
            (Some(a),Some(b))=>{
                assert!(Arc::ptr_eq(&a.owner,&b.owner),"GPU owner changed");
                assert_eq!(a.primitives,b.primitives);
                assert_eq!(a.eligible,b.eligible);assert_eq!(a.skip_normals,b.skip_normals);
                assert_eq!(a.table,b.table);assert_eq!(a.center.map(f32::to_bits),b.center.map(f32::to_bits));
                assert_eq!(a.dynamic.len(),b.dynamic.len());
                for (i,(a,b)) in a.dynamic.iter().zip(&b.dynamic).enumerate(){
                    assert_eq!(a.map(f32::to_bits),b.map(f32::to_bits),"GPU pose/correction row {i}");
                }
            },
            (None,None)=>{},
            _=>panic!("GPU pose availability changed"),
        }
        assert_eq!(self.gpu_rotation.to_cols_array().map(f32::to_bits),
            other.gpu_rotation.to_cols_array().map(f32::to_bits));
    }
    pub(super) fn can_begin_lazy_source(&self,recycled:&Model,assets:&Arc<Assets>)->bool{
        let topology=recycled.face_topology_epoch;
        topology.is_some() && recycled.face_meta_cached && self.gpu_layout_without_cpu_rows()
            && super::scene::face_cache_flags(recycled.fragment_faces.len()).1
            && super::gpu_skin::VALIDATED.load(std::sync::atomic::Ordering::Relaxed)
            && ["ANI_NO_INDEX","ANI_NO_LAYOUT_CACHE","ANI_VERIFY_LAYOUT","ANI_VERIFY_BOUNDS"]
                .into_iter().all(|v|std::env::var_os(v).is_none())
            && self.layout.as_ref().is_some_and(|l|l.topology_epoch==topology
                && !l.mixed_bounds.is_empty() && l.assets.as_ptr()==Arc::as_ptr(assets))
            && self.gpu_skin.as_ref().is_some_and(|gpu|recycled.run_owner.as_ptr()==Arc::as_ptr(&gpu.owner))
    }
    pub(super) fn can_warm_gpu_without_projection(&self,model:&Model,assets:&Arc<Assets>)->bool {
        let n=model.face_count();
        let topology=model.face_topology_epoch;
        // A no-array call must prove EVERY ordinary reuse condition before
        // consuming the old geometry. Require the complete pristine epoch and
        // mixed bound plan (not the looser legacy fallback). Only GPU-driven
        // opaque and translucent rows qualify. For blended rows verify the
        // exact skin-key preconditions and compute depth from current corners.
        n>0 && topology.is_some() &&
            super::scene::face_cache_flags(n).1 &&
            super::gpu_skin::VALIDATED.load(std::sync::atomic::Ordering::Relaxed) &&
            model.indexed.len()==n && model.surfaces.len()==n && model.fragment_faces.len()==n &&
            ["ANI_NO_INDEX","ANI_NO_LAYOUT_CACHE","ANI_VERIFY_LAYOUT","ANI_VERIFY_BOUNDS"]
                .into_iter().all(|v|std::env::var_os(v).is_none()) &&
            self.gpu_layout_without_cpu_rows() &&
                self.layout.as_ref().is_some_and(|l|l.triangles.len()==n &&
                    l.topology_epoch==topology && !l.mixed_bounds.is_empty() &&
                    l.assets.as_ptr()==Arc::as_ptr(assets) &&
                    model.gpu_skin.as_ref().is_some_and(|gpu|l.blended_faces.iter().all(|&(_,i)|
                        model.fragment_faces.get(i).is_some_and(|tag|
                            gpu.eligible.get(tag.part)==Some(&true) &&
                            gpu.owner.parts.get(tag.part).is_some_and(|p|tag.ids.iter().all(|&id|id<p.ids.len())))))) &&
                self.gpu_skin.as_ref().zip(model.gpu_skin.as_ref()).is_some_and(|(a,b)|
                    Arc::ptr_eq(&a.owner,&b.owner)&&a.eligible==b.eligible&&a.primitives==b.primitives&&
                    b.primitives.iter().map(|p|p.1).sum::<usize>()==n)
    }
    pub(super) fn try_warm_gpu_without_projection(
        model:&Model,assets:&Arc<Assets>,view:View,rect:egui::Rect,
        lighting:crate::profile::LightingSettings,previous:Option<Self>,
    )->Result<Self,Option<Self>>{
        if !previous.as_ref().is_some_and(|p|p.can_warm_gpu_without_projection(model,assets)){
            return Err(previous);
        }
        Ok(Self::with_face_count(model,&[],model.face_count(),true,assets,view,rect,lighting,previous))
    }
    #[cfg(test)]
    pub(super) fn lazy_projection_probe_warm_gpu(
        model:&Model,assets:&Arc<Assets>,view:View,rect:egui::Rect,
        lighting:crate::profile::LightingSettings,previous:Option<Self>,
    )->Result<Self,Option<Self>>{
        Self::try_warm_gpu_without_projection(model,assets,view,rect,lighting,previous)
    }
    pub(super) fn stream_bytes(&self) -> usize {
        (self.vertices.len() + self.indices.len()) * 4
    }
    pub fn new(
        model: &Model,
        faces: &[Projected],
        assets: &Arc<Assets>,
        view: View,
        rect: egui::Rect,
        lighting: crate::profile::LightingSettings,
    ) -> Self {
        Self::with_buffers(model, faces, assets, view, rect, lighting, None)
    }
    pub(super) fn with_buffers(
        model: &Model,
        faces: &[Projected],
        assets: &Arc<Assets>,
        view: View,
        rect: egui::Rect,
        lighting: crate::profile::LightingSettings,
        previous: Option<Self>,
    ) -> Self {
        Self::with_face_count(model,faces,faces.len(),false,assets,view,rect,lighting,previous)
    }
    fn with_face_count(
        model:&Model,faces:&[Projected],face_count:usize,no_projection:bool,assets:&Arc<Assets>,
        view:View,rect:egui::Rect,lighting:crate::profile::LightingSettings,previous:Option<Self>,
    )->Self {
        let mut solid = Vec::new();
        let mut blend = Vec::new();
        let rotation = view.rot();
        let light = assets.light.unwrap_or_default().with_user(lighting);
        let has_light = assets.light.is_some()
            || lighting.custom
            || lighting.shader_preset != crate::profile::ShaderPreset::Model;
        let self_shadow_scale = if lighting.custom {
            lighting.shadow_strength.clamp(0.0, 1.5)
        } else {
            1.0
        };
        let direction = Vec3::from(light.direction).normalize();
        let light_direction = match light.space {
            LightSpace::View => direction,
            LightSpace::World => rotation * direction,
        };
        let shadow_direction = light.self_shadow.map_or(light_direction, |shadow| {
            Vec3::from(shadow.view_direction).normalize()
        });
        let light_rotation = Quat::from_rotation_arc(shadow_direction, Vec3::Z);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        let part = |idx: usize| {
            model
                .fragment_faces
                .get(idx)
                .map_or(assets.materials.len(), |f| f.part)
        };
        let rotated_unique = model.view_vertices(rotation);
        let mut previous=previous;
        let mut rotated_slots=previous.as_mut().map(|g|std::mem::take(&mut g.rotated_slots)).unwrap_or_default();
        // In the actual warm no-array path all unindexed slots are used by
        // exact mixed bounds. Compute each once; no changed bound encounter,
        // no duplicate suppression in bounds or changed blend depth sums.
        let use_rotated_slots=no_projection && model.lazy_source.prepare_rotated_slots(&mut rotated_slots,rotation);
        let face_rotated = |idx: usize| -> [Vec3; 3] {
            match model.indexed.get(idx) {
                Some(ids) if ids[0] != u32::MAX => ids.map(|j| rotated_unique[j as usize]),
                _ => if use_rotated_slots{
                    model.lazy_source.rotated_slot_vertices(model,idx,&rotated_slots)
                        .unwrap_or_else(||model.face_vertices_at(idx).map(|v|rotation*v))
                }else{model.face_vertices_at(idx).map(|v|rotation*v)},
            }
        };
        let catcher_info = model
            .ground
            .filter(|_| has_light && model.metre > 0. && !model.hide_shadow)
            .map(|(hips, floor)| {
                let metre = model.metre;
                let mut away = rotation.inverse() * Vec3::NEG_Z;
                away.y = 0.;
                let away = away.try_normalize().unwrap_or(Vec3::NEG_Z);
                let under = Vec3::new(hips.x, floor, hips.z);
                let rot_away = rotation * away;
                let under_proj = (rotation * under).dot(rot_away);
                (metre, away, under, rot_away, under_proj)
            });
        let base_wall_dist = if lighting.wall_distance.is_finite() {
            lighting.wall_distance.clamp(0.15, 2.50)
        } else {
            WALL_DISTANCE
        };
        let mut wall_distance = catcher_info.map_or(0., |(metre, ..)| base_wall_dist * metre);
        // Shared corners have identical rotated positions. Include them once in
        // light, depth and wall bounds, while still visiting unindexed geometry.
        let indexed = model.gpu_skin.is_some()
            && super::gpu_skin::VALIDATED.load(std::sync::atomic::Ordering::Relaxed)
            && std::env::var_os("ANI_NO_INDEX").is_none();
        let mixed_enabled=super::scene::face_cache_flags(face_count).1;
        let topology=model.face_topology_epoch.filter(|_|mixed_enabled);
        // A complete pristine epoch is minted only with no split faces or
        // dynamic chart data. Otherwise retain the original exact check.
        let cacheable = indexed && (topology.is_some() || static_charts(model))
            // With no nylon subdivision, any tear reduces the triangle count.
            && model.gpu_skin.as_ref().is_some_and(|gpu|gpu.primitives.iter().map(|p|p.1).sum::<usize>()==face_count)
            && face_count==model.fragment_faces.len() && face_count==model.face_count()
            && std::env::var_os("ANI_NO_LAYOUT_CACHE").is_none();
        let mut layout = previous.as_mut().and_then(|g| g.layout.take()).filter(|l| {
            cacheable
                && l.triangles.len() == face_count
                && ((topology.is_some() && topology==l.topology_epoch)
                    || (l.charts.len() == model.nylon_faces.len()
                        && model.nylon_faces.iter().all(|(i,f)|l.charts.get(i)==Some(&(f.part,f.source,f.mask_uv)))))
                && l.assets.as_ptr() == Arc::as_ptr(assets)
                && previous
                    .as_ref()
                    .and_then(|g| g.gpu_skin.as_ref())
                    .zip(model.gpu_skin.as_ref())
                    .is_some_and(|(a, b)| {
                        Arc::ptr_eq(&a.owner, &b.owner)
                            && a.eligible == b.eligible
                            && a.primitives == b.primitives
                    })
        });
        let mut regular = cacheable;
        let mut max_z = 1f32;
        // Camera-space envelope of the actual posed vertices, even without scene lighting.
        let mut lower = Vec3::splat(f32::INFINITY);
        let mut upper = Vec3::splat(f32::NEG_INFINITY);
        let mut include = |p: Vec3| {
            lower = lower.min(p);
            upper = upper.max(p);
            max_z = max_z.max(p.z.abs());
            if has_light {
                let q = light_rotation * p;
                lo = lo.min(q);
                hi = hi.max(q);
            }
            if let Some((metre, _, _, rot_away, under_proj)) = catcher_info {
                wall_distance =
                    wall_distance.max(p.dot(rot_away) - under_proj + WALL_CLEARANCE * metre);
            }
        };
        let mut bounds_ids = Vec::new();
        let mut mixed_bounds=Vec::new();
        let mut blended_faces = Vec::new();
        let bounds_reused=layout.as_ref().is_some_and(|l| {
            let mixed=mixed_enabled && !l.mixed_bounds.is_empty();
            let legacy=l.mixed_bounds.is_empty() && !l.source_ids.is_empty();
            (mixed || legacy) &&
                ((mixed && topology.is_some() && topology==l.topology_epoch) ||
                    (!l.source_ids.is_empty() && l.source_ids==model.indexed)) &&
                (no_projection || faces.iter().enumerate().all(|(i,f)|f.4.is_some_and(|s|s.source==i)))
        });
        // Fail closed in the prototype if any stated invariant diverges.
        // Never allow an empty projection to reach a normal pack scan.
        if no_projection {
            assert!(bounds_reused&&layout.as_ref().is_some_and(|l|
                l.dynamic_solid.is_empty()&&l.first_cpu==usize::MAX));
        }
        if bounds_reused {
            let l=layout.as_ref().unwrap();
            if mixed_enabled && !l.mixed_bounds.is_empty() {
                for &item in &l.mixed_bounds {
                    match item {
                        BoundItem::Unique(id)=>include(rotated_unique[id as usize]),
                        BoundItem::Face(i)=>{for p in face_rotated(i){include(p);}}
                    }
                }
            }else{
                for &id in &l.bounds_ids {include(rotated_unique[id as usize]);}
            }
            blend.reserve(l.blended_faces.len());
            for &(order, i) in &l.blended_faces {
                // Exactly the same left-associated average of the three
                // rotated z values used by View::project_into; retain the
                // original material/depth/source comparator and ranges.
                let depth=if no_projection {
                    let [a,b,c]=face_rotated(i);
                    (a.z+b.z+c.z)*(1.0/3.0)
                }else{faces[i].0};
                blend.push((order,depth,i,i));
            }
        } else {
            let mut bounded = vec![false; rotated_unique.len()];
            solid.reserve(face_count);
            for (face_i, &(depth, _, _, _, surface)) in faces.iter().enumerate() {
                let Some(s) = surface else {
                    regular = false;
                    continue;
                };
                let idx = s.source;
                if regular {
                    regular = idx == face_i && model.fragment_faces[idx].blend.is_none();
                }
                if let Some(ids) = model.indexed.get(idx).filter(|ids| ids[0] != u32::MAX) {
                    for &id in ids {
                        if std::mem::replace(&mut bounded[id as usize], true) {
                            continue;
                        }
                        if regular {
                            if mixed_enabled {mixed_bounds.push(BoundItem::Unique(id));}
                            else if layout.is_none(){bounds_ids.push(id);}
                        }
                        include(rotated_unique[id as usize]);
                    }
                } else {
                    if regular && mixed_enabled {mixed_bounds.push(BoundItem::Face(idx));}
                    for p in face_rotated(idx) {
                        include(p);
                    }
                }
                let mat = assets.materials.get(part(idx));
                if mat.map_or(model.face_meta_at(idx).0.a() < 255, |m| m.mode == 2) {
                    let order = mat.map_or(0, |m| m.blend_order);
                    blend.push((order, depth, idx, face_i));
                    if regular && (layout.is_none() || mixed_enabled) {
                        blended_faces.push((order, idx));
                    }
                } else {
                    solid.push((idx, face_i));
                }
            }
            if !solid.windows(2).all(|w| part(w[0].0) <= part(w[1].0)) {
                solid.sort_by_key(|(idx, _)| part(*idx));
            }
        }
        // Sort lightweight references, retaining the original source order on ties.
        blend.sort_unstable_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
                .then_with(|| a.3.cmp(&b.3))
        });
        #[cfg(test)]
        let probe_blend_keys=blend.iter().map(|&(order,depth,idx,i)|(order,depth.to_bits(),idx,i)).collect();
        let blend = blend.into_iter().map(|(_, _, idx, i)| (idx, i)).collect();
        let inv_w = 2. / rect.width();
        let inv_h = 2. / rect.height();
        let left = rect.left();
        let top = rect.top();
        let inv_max_z = 1. / (max_z + 0.01);
        let has_nylon_faces = !model.nylon_faces.is_empty();
        // Preserve the expanded validation path and CPU fallback. On validated skinning,
        // part + source vertex defines bone, morph, UV channels and cloth correction.
        // Screen position and normal are replaced by the shader for these vertices.
        let (mut vertices, mut indices, old_solid) = previous
            .map(|g| (g.vertices, g.indices, g.solid))
            .unwrap_or_default();
        if !regular {
            layout = None;
        }else if mixed_enabled {
            if let Some(l)=&mut layout {
                // A material layout can remain valid when CPU projection
                // source offsets change. Rebuild only the ordered bound list
                // from the exact current scan; skip it next identical frame.
                if !bounds_reused && model.indexed.len()==face_count{
                    l.source_ids=model.indexed.clone();
                    l.mixed_bounds=std::mem::take(&mut mixed_bounds);
                    l.blended_faces=std::mem::take(&mut blended_faces);
                    l.bounds_ids.clear();
                }
                if bounds_reused || !l.mixed_bounds.is_empty(){l.topology_epoch=topology;}
            }
        }
        let reuse = layout.is_some();
        if let Some(l) = &layout {
            indices.truncate(l.solid_count);
            vertices.truncate(l.end);
        } else {
            vertices.clear();
            indices.clear();
            if regular {
                let source_ids = if model.indexed.len() == face_count
                    && (mixed_enabled || model.indexed.iter().all(|ids| ids[0] != u32::MAX))
                {
                    model.indexed.clone()
                } else {
                    Vec::new()
                };
                static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
                layout = Some(Layout {
                    topology_epoch:topology,
                    mixed_bounds,
                    assets: Arc::downgrade(assets),
                    charts: model.nylon_faces.iter().map(|(i,f)|(*i,(f.part,f.source,f.mask_uv))).collect(),
                    source_ids,
                    bounds_ids,
                    blended_faces,
                    solid_count: 0,
                    dynamic_solid: vec![],
                    triangles: vec![[0; 3]; face_count],
                    serial: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                    first_cpu: usize::MAX,
                    end_cpu: 0,
                    end: 0,
                });
            }
        }
        if indexed {
            indices.reserve((face_count * 3).saturating_sub(indices.len()));
        }
        let mut seen: Vec<Vec<u32>> = if indexed && !reuse {
            model
                .gpu_skin
                .as_ref()
                .unwrap()
                .owner
                .parts
                .iter()
                .map(|_| Vec::new())
                .collect()
        } else {
            Vec::new()
        };
        if !reuse {
            vertices.reserve(face_count * if indexed { 1 } else { 3 } * FLOATS_PER_VERTEX);
        }
        let solid = if reuse {
            layout.as_ref().unwrap().dynamic_solid.clone()
        } else {
            solid
        };
        let mut colors = HashMap::new();
        let mut pack = |list: Vec<(usize, usize)>, opaque: bool| {
            let mut ranges: Vec<Range> = vec![];
            let mut last_color = None;
            for (idx, face_i) in list {
                let m = part(idx);
                if ranges.last().is_none_or(|r| r.material != m) {
                    ranges.push(Range {
                        material: m,
                        start: if indexed {
                            indices.len()
                        } else {
                            vertices.len() / FLOATS_PER_VERTEX
                        } as i32,
                        count: 0,
                    });
                }
                ranges.last_mut().unwrap().count += 3;
                let tag = model.fragment_faces.get(idx);
                let skinned = layout.is_some()
                    && model.gpu_skin.as_ref().is_some_and(|gpu| {
                        gpu.eligible.get(m) == Some(&true)
                            && tag
                                .unwrap()
                                .ids
                                .iter()
                                .all(|&id| id < gpu.owner.parts[m].ids.len())
                    });
                if reuse {
                    if !opaque {
                        indices.extend_from_slice(&layout.as_ref().unwrap().triangles[idx]);
                    }
                    if skinned {
                        continue;
                    }
                }
                // All GPU-skinned reused rows have already emitted their
                // indices and continued. A CPU row would require the original
                // projection and means no-array eligibility was incorrect.
                assert!(!no_projection,"CPU row requires full projected data");
                let f=&model.faces()[idx];
                let points = &faces[face_i].1;
                let geo = if model
                    .gpu_skin
                    .as_ref()
                    .is_some_and(|gpu| gpu.skip_normals.get(m).copied().unwrap_or(false))
                {
                    Vec3::ZERO
                } else if tag.is_none_or(|t| t.normals.iter().any(|n| n.length_squared() == 0.)) {
                    (f.vertices[1] - f.vertices[0])
                        .cross(f.vertices[2] - f.vertices[0])
                        .normalize_or_zero()
                } else {
                    Vec3::ZERO
                };
                let surface = model.surfaces.get(idx).copied().flatten();
                let color = match last_color {
                    Some((key, value)) if key == f.color => value,
                    _ => {
                        let value = *colors.entry(f.color.to_array()).or_insert_with(|| {
                            f.color
                                .to_srgba_unmultiplied()
                                .map(|v| v as f32 * (1. / 255.))
                        });
                        last_color = Some((f.color, value));
                        value
                    }
                };
                let nface = if has_nylon_faces {
                    model.nylon_faces.get(&idx)
                } else {
                    None
                };
                let mat_info = assets.materials.get(m);
                let bias = if tag.is_some_and(|f| f.skin) {
                    SKIN_DEPTH_BIAS
                } else {
                    0.
                };
                let rp = face_rotated(idx);
                for k in 0..3 {
                    let base_uv = surface.map_or([0.; 2], |s| [s.uv[k].x, s.uv[k].y]);
                    if indexed && !reuse {
                        let next = (vertices.len() / FLOATS_PER_VERTEX) as u32;
                        if let (Some(gpu), Some(t)) = (&model.gpu_skin, tag) {
                            if (layout.is_none() || skinned)
                                && nface.is_none()
                                && t.blend.is_none()
                                && gpu.eligible.get(m) == Some(&true)
                                && gpu.owner.parts[m].ids.get(t.ids[k]).is_some()
                            {
                                let map = &mut seen[m];
                                if map.is_empty() {
                                    map.resize(gpu.owner.parts[m].ids.len(), u32::MAX);
                                }
                                let slot = &mut map[t.ids[k]];
                                if *slot != u32::MAX {
                                    let off = *slot as usize * FLOATS_PER_VERTEX;
                                    if vertices[off + 6..off + 10] == color
                                        && vertices[off + 10..off + 12] == base_uv
                                        && vertices[off + 23] == bias
                                    {
                                        indices.push(*slot);
                                        continue;
                                    }
                                }
                                *slot = next;
                            }
                        }
                        indices.push(next);
                    }
                    let mut uv5 = [[0f32; 2]; 5];
                    for i in 0..5 {
                        let uv = if let (Some(t), Some(mat)) = (tag, mat_info) {
                            let channel = &mat.uv[i];
                            let get = |id| channel.get(id).copied().unwrap_or(Vec2::ZERO);
                            if let Some(blend) = t.blend {
                                let w = blend[k];
                                get(t.ids[0]) * w.x + get(t.ids[1]) * w.y + get(t.ids[2]) * w.z
                            } else {
                                get(t.ids[k])
                            }
                        } else {
                            Vec2::ZERO
                        };
                        uv5[i] = uv.to_array();
                    }
                    let normal = tag.map_or(geo, |t| t.normals[k]);
                    let normal = rotation
                        * if normal.length_squared() > 0. {
                            normal
                        } else {
                            geo
                        };
                    let n_arr = normal.to_array();
                    let skin_id = model
                        .gpu_skin
                        .as_ref()
                        .filter(|gpu| gpu.eligible.get(m).copied().unwrap_or(false))
                        .and_then(|gpu| {
                            tag.filter(|t| t.blend.is_none()).and_then(|t| {
                                gpu.owner.parts.get(t.part)?.ids.get(t.ids[k]).copied()
                            })
                        })
                        .map_or(-1., |id| id as f32);
                    let lookup = if skin_id >= 0. {
                        let t = tag.unwrap();
                        let (section, offset) =
                            &model.gpu_skin.as_ref().unwrap().owner.sections[t.part];
                        let slot = section.slot[t.ids[k]] as usize;
                        [t.part as f32, slot as f32, (offset + slot) as f32]
                    } else {
                        [0.; 3]
                    };
                    let mut row = [
                        (points[k].x - left) * inv_w - 1.,
                        1. - (points[k].y - top) * inv_h,
                        (bias - rp[k].z) * inv_max_z,
                        n_arr[0],
                        n_arr[1],
                        n_arr[2],
                        color[0],
                        color[1],
                        color[2],
                        color[3],
                        base_uv[0],
                        base_uv[1],
                        uv5[0][0],
                        uv5[0][1],
                        uv5[1][0],
                        uv5[1][1],
                        uv5[2][0],
                        uv5[2][1],
                        uv5[3][0],
                        uv5[3][1],
                        uv5[4][0],
                        uv5[4][1],
                        skin_id,
                        bias,
                        lookup[0],
                        lookup[1],
                        lookup[2],
                        0.,
                        0.,
                        0.,
                    ];
                    pack_damage_uv(&mut row, nface.map(|f| f.mask_uv[k]), model.gpu_skin.is_some());
                    if reuse {
                        // Unskinned triangles own three independent slots.
                        let off =
                            layout.as_ref().unwrap().triangles[idx][k] as usize * FLOATS_PER_VERTEX;
                        vertices[off..off + FLOATS_PER_VERTEX].copy_from_slice(&row);
                    } else {
                        if let Some(l) = layout.as_mut().filter(|_| !skinned) {
                            l.first_cpu = l.first_cpu.min(vertices.len());
                            l.end_cpu = vertices.len() + FLOATS_PER_VERTEX;
                        }
                        vertices.extend_from_slice(&row);
                    }
                }
                if !reuse {
                    if let Some(l) = &mut layout {
                        l.triangles[idx].copy_from_slice(&indices[indices.len() - 3..]);
                        if opaque {
                            l.solid_count = indices.len();
                            if !skinned {
                                l.dynamic_solid.push((idx, face_i));
                            }
                        }
                    }
                }
            }
            ranges
        };
        let rebuilt = pack(solid, true);
        let solid = if reuse { old_solid } else { rebuilt };
        let blend = pack(blend, false);
        if let Some(l) = &mut layout {
            l.end = vertices.len();
        }
        // Optional regression check against a fresh pack of this exact pose.
        // On GPU-skinned rows the shader replaces position and normal.
        if reuse && std::env::var_os("ANI_VERIFY_LAYOUT").is_some() {
            let reference = Self::with_buffers(model, faces, assets, view, rect, lighting, None);
            assert_eq!(max_z + 0.01, -reference.clip_scale[2]);
            let extra = reference
                .shadow_blend
                .iter()
                .map(|r| r.count as usize)
                .sum::<usize>();
            assert_eq!(indices.len() + extra, reference.indices.len());
            for (&a, &b) in indices.iter().zip(&reference.indices) {
                let i = a as usize * FLOATS_PER_VERTEX;
                let j = b as usize * FLOATS_PER_VERTEX;
                let skip = if vertices[i + 22] >= 0. { 6 } else { 0 };
                assert_eq!(
                    &vertices[i + skip..i + FLOATS_PER_VERTEX],
                    &reference.vertices[j + skip..j + FLOATS_PER_VERTEX]
                );
            }
            for (current, fresh) in [(&solid, &reference.solid), (&blend, &reference.blend)] {
                assert_eq!(current.len(), fresh.len());
                for (a, b) in current.iter().zip(fresh) {
                    assert_eq!(
                        (a.material, a.start, a.count),
                        (b.material, b.start, b.count)
                    );
                }
            }
        }
        let catcher = catcher_info
            .filter(|_| lo.is_finite())
            .map(|(metre, away, under, ..)| {
                let plane = |normal: Vec3, point: Vec3| {
                    let n = rotation * normal;
                    [n.x, n.y, n.z, n.dot(rotation * point)]
                };
                let start = (vertices.len() / FLOATS_PER_VERTEX) as i32;
                for [x, y] in [
                    [-1f32, -1.],
                    [1., -1.],
                    [-1., 1.],
                    [1., -1.],
                    [1., 1.],
                    [-1., 1.],
                ] {
                    vertices.extend([x, y, 0.]);
                    vertices.extend([0f32; FLOATS_PER_VERTEX - 3]);
                    let last = vertices.len();
                    vertices[last - FLOATS_PER_VERTEX + 22] = -1.;
                }
                let span = (hi - lo) + Vec3::splat(0.04);
                let wall = if !lighting.wall_shadow {
                    [0., 0., 0., 1e9]
                } else {
                    plane(away, under + away * wall_distance)
                };
                let contacts = [0, 1].map(|i| {
                    let (Some((ankle, toes, leg)), Some(sole)) = (model.feet[i], model.soles[i])
                    else {
                        return [0.; 4];
                    };
                    let mut center = ankle.lerp(toes, 0.65);
                    center.y = under.y;
                    let loaded = (1. - (sole - under.y).abs() / (0.04 * leg)).clamp(0., 1.);
                    (rotation * center).extend(0.20 * leg * loaded).to_array()
                });
                Catcher {
                    start,
                    count: 6,
                    wall,
                    floor: plane(Vec3::Y, under),
                    unit: [1. / span.x, 1. / span.y],
                    span: span.z,
                    metre,
                    contacts,
                }
            });
        let shadow_matrix = if lo.is_finite() {
            let span = (hi - lo) + Vec3::splat(0.04);
            Mat4::from_scale(Vec3::new(2., 2., -2.) / span)
                * Mat4::from_translation(-(lo + hi) * 0.5)
                * Mat4::from_quat(light_rotation)
        } else {
            Mat4::IDENTITY
        };
        if reuse && std::env::var_os("ANI_VERIFY_BOUNDS").is_some() {
            let fresh = Self::with_buffers(model, faces, assets, view, rect, lighting, None);
            assert_eq!(fresh.shadow_matrix, shadow_matrix);
            assert_eq!(
                fresh.catcher.as_ref().map(|c| c.wall),
                catcher.as_ref().map(|c| c.wall)
            );
        }
        let head = rotation * model.head_axes.unwrap_or(Quat::IDENTITY);
        let point = light.point.map_or(Vec3::ZERO, |p| match light.space {
            LightSpace::World => rotation * Vec3::from(p.position),
            LightSpace::View => Vec3::from(p.position),
        });
        // A depth-only pass can group disjoint runs of the same material.
        // Leave the colour pass and its back-to-front order untouched.
        let mut shadow_blend = Vec::new();
        if has_light && indexed && blend.len() > assets.materials.len() {
            let mut buckets = vec![Vec::new(); assets.materials.len() + 1];
            for range in &blend {
                buckets[range.material].push(range);
            }
            for (material, runs) in buckets.into_iter().enumerate() {
                if runs.is_empty() {
                    continue;
                }
                let start = indices.len() as i32;
                for r in runs {
                    indices.extend_from_within(r.start as usize..(r.start + r.count) as usize);
                }
                shadow_blend.push(Range {
                    material,
                    start,
                    count: indices.len() as i32 - start,
                });
            }
        }
        Self {
            camera_bounds: [lower.x, lower.y, upper.x, upper.y],
            quality: lighting.render_quality,
            shadow_blend,
            layout,
            rotated_slots,
            #[cfg(test)]
            mixed_bounds_reused:mixed_enabled && bounds_reused,
            #[cfg(test)]
            probe_blend_keys,
            indices,
            gpu_skin: model.gpu_skin.clone(),
            gpu_rotation: glam::Mat3::from_quat(rotation),
            blush: model.blush,
            metre: model.metre,
            shadow_direction,
            light,
            shader_preset: lighting.shader_preset,
            has_light,
            self_shadow_scale,
            vertices,
            solid,
            blend,
            outline_scale: view.scale / 250.,
            clip_scale: [
                rect.width() / (2. * view.scale),
                rect.height() / (2. * view.scale),
                -(max_z + 0.01),
            ],
            clip_offset: [
                (rect.center().x - view.center.x) / view.scale,
                (view.center.y - rect.center().y) / view.scale,
                0.,
            ],
            hair_dye_from: model.hair_dye_from,
            hair_dye: model.hair_dye,
            hair_dye_mix: model.hair_dye_mix,
            shadow_matrix,
            light_direction,
            head_light: head.inverse() * light_direction,
            point,
            nylon_masks: model.nylon_masks.clone(),
            catcher,
        }
    }
}

#[path = "dx12.rs"]
mod dx12;
#[cfg(test)]
pub(super) use dx12::{request_test_frame_fingerprint,take_test_frame_fingerprint,TestFrameFingerprint};
pub(super) struct Renderer {
    active: Mutex<Weak<Assets>>,
}
impl Renderer {
    pub fn new() -> Self {
        Self {
            active: Mutex::default(),
        }
    }
    pub unsafe fn install(&self, owner: &Arc<Assets>) -> Result<(), String> {
        let mut active = self.active.lock().unwrap();
        if active.as_ptr() == Arc::as_ptr(owner) {
            return Ok(());
        }
        let mut images = owner.images.lock().unwrap();
        dx12::install(owner, images.as_ref().ok_or("DX12 textures unavailable")?)?;
        images.take();
        *active = Arc::downgrade(owner);
        Ok(())
    }
    pub unsafe fn clear(&self) {
        dx12::close();
        *self.active.lock().unwrap() = Weak::new();
    }
    pub(super) unsafe fn capture_shoe(&self,model:&Model,assets:&Arc<Assets>,view:View,size:[usize;2],dpi:f32,
        lighting:crate::profile::LightingSettings,reference:bool)->Option<Vec<u8>>{
        let active=self.active.lock().unwrap();
        if active.as_ptr()!=Arc::as_ptr(assets)||dpi<=0.||size.iter().any(|&v|v==0||v>1024){return None;}
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(size[0] as f32/dpi,size[1] as f32/dpi));
        let geometry=Geometry::new(model,&view.project_gl(model),assets,view,rect,lighting);
        dx12::capture(&geometry,assets,size[0] as i32,size[1] as i32,rect,reference)
    }
    pub fn callback(
        self: &Arc<Self>,
        rect: egui::Rect,
        corner: f32,
        g: Arc<Geometry>,
        assets: Arc<Assets>,
    ) -> egui::PaintCallback {
        egui::PaintCallback {
            rect,
            callback: Arc::new(direct::Avatar {
                renderer: self.clone(),
                rect,
                corner,
                g,
                assets,
            }),
        }
    }
}
#[path = "direct.rs"]
pub(super) mod direct;

#[cfg(test)]
mod pristine_chart_layout_tests {
    use super::*;
    #[test]
    fn only_untouched_unsplit_charts_may_be_reused() {
        let mut m=Model::default();
        let uv=[Vec2::ZERO,Vec2::X,Vec2::Y];
        m.nylon_faces.insert(0,super::super::nylon::Face{part:0,source:0,bary:[Vec3::X,Vec3::Y,Vec3::Z],mask_uv:uv});
        assert!(static_charts(&m));
        let f=m.nylon_faces.get_mut(&0).unwrap(); f.bary[2]=Vec3::new(0.5,0.,0.5);
        assert!(!static_charts(&m));
    }
    #[test]
    #[ignore="explicit local garment fixture, no window opened; compares actual DX12 pack and material UV streams"]
    fn pristine_chart_submit_probe() {
        use super::super::{frame::FrameCache,rig::Rig,nylon::Simulator,gpu_skin::VALIDATED};
        let path=std::env::var("OPENANIMATES_CHART_PROBE_ASSET").expect("explicit local fixture");
        let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
        rig.upload(&egui::Context::default()).unwrap(); let state=crate::Companion::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(900.,940.));
        let mut view=View::new(rect,state.distance_scale(),crate::Pose::Front);view.turn(&state,rig.turn_pivot(&state));
        let mut cache=FrameCache::default();let mut sim=Simulator::default();
        let (fr,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        let assets=rig.fragments.as_ref().unwrap();
        let saved=VALIDATED.swap(true,std::sync::atomic::Ordering::Relaxed);
        assert!(!fr.model.nylon_faces.is_empty() && static_charts(&fr.model));
        let fresh=Geometry::new(&fr.model,fr.faces(),assets,view,rect,Default::default());
        let clock=std::time::Instant::now();
        let a=Geometry::new(&fr.model,fr.faces(),assets,view,rect,Default::default());
        let cold=clock.elapsed(); let layout=a.layout.as_ref().expect("pristine chart fixture should admit regular layout");
        let serial=layout.serial;
        let clock=std::time::Instant::now();
        let b=Geometry::with_buffers(&fr.model,fr.faces(),assets,view,rect,Default::default(),Some(a));
        let warm=clock.elapsed();
        assert_eq!(b.layout.as_ref().unwrap().serial,serial);
        assert_eq!(b.indices,fresh.indices);assert_eq!(b.vertices,fresh.vertices);
        let l=b.layout.as_ref().unwrap();
        let dynamic_floats=l.end_cpu.saturating_sub(l.first_cpu);
        println!("pristine chart: {} triangles, {} ready chart faces, same {} indices and {} vertex floats; cached CPU vertex floats {}; fresh/reused one-sample geometry pack times {:?}/{:?}. No GPU wall timing.",fr.model.face_count(),fr.model.nylon_faces.len(),b.indices.len(),b.vertices.len(),dynamic_floats,cold,warm);
        assert!(dynamic_floats<b.vertices.len());
        VALIDATED.store(saved,std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
#[path="metadata_cache_tests.rs"]
mod metadata_cache_tests;
