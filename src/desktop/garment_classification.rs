//! Diagnostic-only garment categories. A name plus skinned geometry is evidence,
//! not permission to hide a mesh or move its hem. Material labels are never
//! category evidence (shared atlases commonly cover several garments).
use super::{name_tokens, Rig, Role};
use glam::Mat4;
use serde::Serialize;

#[path="garment_regions.rs"]
mod garment_regions;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Category {
    #[default]
    Unknown,
    Skin,
    Hair,
    Skirt,
    UpperGarment,
    LowerGarment,
    OuterGarment,
    Garment,
    Legwear,
    Footwear,
    Accessory,
}
impl Category {
    fn declared(role: Role) -> Self {
        match role {
            Role::Plain => Self::Unknown,
            Role::Skin => Self::Skin,
            Role::Hair => Self::Hair,
            Role::Skirt => Self::Skirt,
            Role::Stockings => Self::Legwear,
            Role::Footwear => Self::Footwear,
            Role::Garment => Self::Garment,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
struct Evidence {
    vertices: usize,
    skirt_joints: usize,
    leg_joints: usize,
    foot_joints: usize,
    upper_joints: usize,
    garment_joints: usize,
    head_joints: usize,
    // Feet=0, head=1 in rest pose (not screen coordinate).
    y_range: Option<[f32; 2]>,
    hips_y: Option<f32>,
}
#[derive(Clone, Debug, Serialize)]
struct RegionSummary {
    indexed_components: usize,
    candidate_components: usize,
    candidate_vertices: usize,
    candidate_triangles: usize,
    left_components: usize,
    right_components: usize,
}
#[derive(Clone, Debug, Serialize)]
pub(super) struct Diagnostic {
    mesh: String,
    node: String,
    material: String,
    #[serde(skip)]
    declared: Option<Category>,
    category: Category,
    name_hint: Category,
    reason: &'static str,
    evidence: Evidence,
    #[serde(skip_serializing_if="Option::is_none")]
    region_evidence: Option<RegionSummary>,
}
impl Diagnostic {
    pub(super) fn confirmed_skirt(&self) -> bool { self.category == Category::Skirt }
    /// Report actual binding separately from recognized geometry: a name and
    /// weighted vertices are not evidence of authored interactive hem handles.
    pub(super) fn skirt_binding(&self, has_handle: bool) -> Option<&'static str> {
        if has_handle {
            Some("bound_hem_handles")
        } else {
            self.confirmed_skirt().then_some("recognized_without_interactive_hem")
        }
    }
    pub(super) fn mesh_name(&self)->&str { &self.mesh }
    pub(super) fn passive_candidate(&self)->bool {
        if self.confirmed_skirt() {return true;}
        // Unnamed standalone mesh: require unusually strong dedicated skirt
        // weighting and a real waist-height band. Never trust a shared material.
        let e=&self.evidence;
        self.declared.is_none() && self.category==Category::Unknown &&
            self.reason=="no_reliable_mesh_or_node_name" && e.vertices>=24 &&
            e.skirt_joints*4>=e.vertices*3 &&
            e.y_range.zip(e.hips_y).is_some_and(|([lo,hi],h)|lo<h && hi>=h-0.18 && hi<h+0.28 && hi-lo>=0.05)
    }
    pub(super) fn confirmed_legwear(&self) -> bool { self.category == Category::Legwear }
    pub(super) fn partial_legwear(&self) -> bool {
        self.region_evidence.as_ref().is_some_and(|r| r.candidate_components > 0) &&
            !self.confirmed_legwear()
    }
    fn regional_material_hint(&self) -> bool {
        // Material is supporting evidence ONLY. Never promote the complete
        // primitive. A conflicting named garment or explicit role stays as-is.
        self.declared.is_none() &&
            hint(&self.mesh)==Ok(None) && hint(&self.node)==Ok(None) &&
            hint(&self.material)==Ok(Some(Category::Legwear))
    }
    pub(super) fn new(mesh: Option<&str>, node: Option<&str>, material: Option<&str>, declared: Option<Role>) -> Self {
        let copy = |s: Option<&str>| s.unwrap_or("").chars().take(256).collect();
        Self {
            mesh: copy(mesh), node: copy(node), material: copy(material),
            declared: declared.map(Category::declared),
            category: Category::Unknown, name_hint: Category::Unknown,
            reason: "not_inspected", evidence: Evidence::default(), region_evidence: None,
        }
    }
    fn finish(mut self, evidence: Evidence) -> Self {
        self.evidence = evidence;
        if let Some(explicit) = self.declared {
            self.category = explicit;
            self.reason = "explicit_role";
            return self;
        }
        let name = match (hint(&self.mesh), hint(&self.node)) {
            (Ok(a), Ok(b)) if a == b => a,
            (Ok(None), Ok(b)) => b,
            (Ok(a), Ok(None)) => a,
            _ => {
                self.reason = "ambiguous_mesh_or_node_name";
                return self;
            }
        };
        let Some(name) = name else {
            self.reason = "no_reliable_mesh_or_node_name";
            return self;
        };
        self.name_hint = name;
        // An accessory label alone is informational; never treated as cloth.
        if name == Category::Accessory {
            self.category = name;
            self.reason = "accessory_name";
            return self;
        }
        let e = &self.evidence;
        let (Some([lo, hi]), Some(hips)) = (e.y_range, e.hips_y) else {
            self.reason = "missing_humanoid_frame";
            return self;
        };
        if !lo.is_finite() || !hi.is_finite() || !hips.is_finite() || e.vertices < 12 {
            self.reason = "insufficient_geometry";
            return self;
        }
        let enough = |n: usize, ratio: f32| n >= 12 && n as f32 >= e.vertices as f32 * ratio;
        let geometry_and_weights = match name {
            Category::Skirt => enough(e.skirt_joints, 0.25) &&
                lo <= hips + 0.08 && hi >= hips - 0.18 && hi <= hips + 0.28 && hi - lo >= 0.05,
            Category::UpperGarment => enough(e.upper_joints, 0.40) &&
                lo >= hips - 0.22 && hi >= hips + 0.08 && hi <= 1.16,
            Category::LowerGarment | Category::Legwear => enough(e.leg_joints, 0.5) &&
                lo < hips - 0.06 && hi <= hips + 0.18,
            Category::Footwear => enough(e.foot_joints, 0.5) && lo <= 0.15 && hi <= hips - 0.12,
            Category::OuterGarment | Category::Garment => enough(e.garment_joints, 0.5) &&
                lo <= hips + 0.20 && hi <= 1.16 && hi - lo >= 0.06,
            Category::Hair => enough(e.head_joints, 0.35) && hi >= 0.85,
            _ => false,
        };
        if geometry_and_weights {
            self.category = name;
            self.reason = "name_and_skin_geometry";
        } else {
            self.reason = "name_not_confirmed_by_skin_geometry";
        }
        self
    }
}

// Explicit, separate mesh/node labels only. Mixed body+clothes or two
// contradictory garment labels stay unknown, even if the material says cloth.
pub(super) fn skirt_joint_name(s:&str)->bool {
    hint(s)==Ok(Some(Category::Skirt))
}
fn hint(raw: &str) -> Result<Option<Category>, ()> {
    let tokens = name_tokens(raw);
    let has = |names: &[&str]| tokens.iter().any(|t| names.contains(&t.as_str()));
    let mut candidates = Vec::new();
    for (category, names) in [
        (Category::Skirt, &["skirt","skirts","kilt","kilts","юбка","юбки","スカート","短裙"][..]),
        (Category::UpperGarment, &["sweater","sweaters","shirt","shirts","blouse","jersey","hoodie","tunic","top","жилет","свитер","рубашка","衬衫"][..]),
        (Category::LowerGarment, &["pants","trousers","shorts","jeans","брюки","штаны","裤子"][..]),
        (Category::OuterGarment, &["dress","coat","robe","cloak","mantle","jacket","пальто","платье","куртка","大衣"][..]),
        (Category::Legwear, &["pantyhose","stocking","stockings","tights","nylon","sock","socks","thighhigh","legging","leggings","чулки","чулок","колготки","タイツ","袜子"][..]),
        (Category::Footwear, &["shoe","shoes","boot","boots","sandal","sandals","slipper","slippers","обувь","туфли","ботинки","сапоги","靴","鞋"][..]),
        (Category::Hair, &["hair","hairs","волосы","髪","头发"][..]),
        (Category::Accessory, &["belt","strap","suspenders","holster","pouch","harness","waistband","watch","pin","clip","ribbon","bag","bracelet","pendant","buckle"][..]),
    ] {
        if has(names) { candidates.push(category); }
    }
    if candidates.is_empty() && has(&["garment","clothes","clothing"]) {
        candidates.push(Category::Garment);
    }
    match candidates.as_slice() {
        [] => Ok(None),
        [only] if !has(&["body","skin","face","head","skinmesh","combined","merged"]) => Ok(Some(*only)),
        _ => Err(()),
    }
}

// These flags describe an authored skin's joints; no body is reconstructed.
const SKIRT: u8 = 1;
const LEG: u8 = 2;
const FOOT: u8 = 4;
const UPPER: u8 = 8;
const HEAD: u8 = 16;
const HIP: u8 = 32;
const LEFT_LEG: u8 = 64;
const RIGHT_LEG: u8 = 128;

pub(super) fn inspect(rig: &Rig, names: &[&str], world: &[Mat4]) -> Vec<Diagnostic> {
    let y = |semantic: &str| rig.bones.get(semantic).map(|&i| rig.scaled(world[i].w_axis.truncate()).y);
    let frame = y("leftFoot").zip(y("rightFoot")).zip(y("head")).zip(y("hips"))
        .and_then(|(((l,r), head), hip)| {
            let foot = l.min(r);
            let d = head - foot;
            (d > 0.1 && d.is_finite() && hip > foot && hip < head).then_some((foot, d, (hip-foot)/d))
        });
    let mut direct = vec![0u8; names.len()];
    for (semantic, flag) in [
        ("leftUpperLeg", LEG | LEFT_LEG), ("rightUpperLeg", LEG | RIGHT_LEG),
        ("leftLowerLeg", LEG | LEFT_LEG), ("rightLowerLeg", LEG | RIGHT_LEG),
        ("leftFoot", FOOT | LEG | LEFT_LEG), ("rightFoot", FOOT | LEG | RIGHT_LEG),
        ("leftToes", FOOT | LEG | LEFT_LEG), ("rightToes", FOOT | LEG | RIGHT_LEG),
        ("spine", UPPER), ("chest", UPPER), ("upperChest", UPPER), ("neck", UPPER),
        ("leftShoulder", UPPER), ("rightShoulder", UPPER), ("leftUpperArm", UPPER), ("rightUpperArm", UPPER),
        ("leftLowerArm", UPPER), ("rightLowerArm", UPPER), ("leftHand", UPPER), ("rightHand", UPPER),
        ("head", HEAD), ("hips", HIP),
    ] {
        if let Some(&j) = rig.bones.get(semantic) {
            direct[j] |= flag;
        }
    }
    let mut flags = vec![0u8; names.len()];
    for &j in &rig.order {
        // Nearest humanoid classification rather than carrying HIP or UPPER
        // down every descendant. Preserve dedicated lower-cloth root flag.
        let inherited = rig.parents[j].map_or(0, |p| flags[p]);
        let named_skirt = hint(names[j]) == Ok(Some(Category::Skirt));
        flags[j] = if direct[j] != 0 { direct[j] }
            else if named_skirt { SKIRT }
            else { inherited };
    }
    let palettes: Vec<Vec<Mat4>> = rig.skins.iter().map(|s| s.joints.iter().zip(&s.inverse)
        .map(|(&j, inv)| world[j] * *inv).collect()).collect();
    // vertex_group keys include node, skin, position, joint and morph accessors.
    // Retain a pose only until its last material has been inspected.
    let mut last = std::collections::HashMap::new();
    for (i, part) in rig.parts.iter().enumerate() { last.insert(part.vertex_group, i); }
    let mut poses = std::collections::HashMap::new();
    let mut used = Vec::new();
    rig.parts.iter().enumerate().map(|(index,part)| {
        let mut e = Evidence::default();
        used.clear();
        used.resize(part.positions.len(),false);
        for &idx in &part.indices { used[idx as usize] = true; }
        let points = poses.entry(part.vertex_group).or_insert_with(||
            rig.pose_vertices::<false>(part, &rig.weights, &palettes, world).0);
        let regional_frame = frame.filter(|_| part.tags.role == Role::Stockings &&
            part.garment_diagnostic.regional_material_hint()).and_then(|(foot,height,hips)| {
                let knees=[(y("leftLowerLeg")?-foot)/height,(y("rightLowerLeg")?-foot)/height];
                Some((foot,height,hips,knees))
            });
        let mut regional = regional_frame.map(|_| vec![garment_regions::Vertex::default(); points.len()]);
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for (i, &present) in used.iter().enumerate() {
            if !present { continue; }
            e.vertices += 1;
            lo = lo.min(points[i].y);
            hi = hi.max(points[i].y);
            let mut weights = [0f32; 6];
            let mut side_weights = [0f32;2];
            if let Some(skin) = part.skin {
                let joints = &rig.skins[skin].joints;
                for (slot, wt) in part.joint_weights(i) {
                    let f = flags[joints[slot as usize]];
                    if regional.is_some() {
                        side_weights[0] += if f & LEFT_LEG != 0 { wt } else { 0. };
                        side_weights[1] += if f & RIGHT_LEG != 0 { wt } else { 0. };
                    }
                    for (n, mask) in [SKIRT, LEG, FOOT, UPPER, SKIRT | LEG | UPPER | HIP, HEAD].into_iter().enumerate() {
                        if f & mask != 0 { weights[n] += wt; }
                    }
                }
            }
            if let Some((foot,height,_,_)) = regional_frame {
                if let Some(vertices) = &mut regional {
                    vertices[i] = garment_regions::Vertex { y:(points[i].y-foot)/height, side_weights };
                }
            }
            e.skirt_joints += usize::from(weights[0] > 0.25);
            e.leg_joints += usize::from(weights[1] > 0.25);
            e.foot_joints += usize::from(weights[2] > 0.25);
            e.upper_joints += usize::from(weights[3] > 0.25);
            e.garment_joints += usize::from(weights[4] > 0.25);
            e.head_joints += usize::from(weights[5] > 0.25);
        }
        if let Some((foot, height, hips)) = frame {
            if lo.is_finite() && hi.is_finite() {
                e.y_range = Some([(lo-foot)/height, (hi-foot)/height]);
                e.hips_y = Some(hips);
            }
        }
        if last[&part.vertex_group] == index { poses.remove(&part.vertex_group); }
        let mut d=part.garment_diagnostic.clone().finish(e);
        if let (Some((_,_,hips,knees)),Some(vertices)) = (regional_frame,regional) {
            let r=garment_regions::analyze(&vertices,&part.indices,knees,hips);
            d.region_evidence=Some(RegionSummary {
                indexed_components:r.components, candidate_components:r.regions.len(),
                candidate_vertices:r.regions.iter().map(|r|r.vertices).sum(),
                candidate_triangles:r.regions.iter().map(|r|r.triangles).sum(),
                left_components:r.regions.iter().filter(|r|r.side==0).count(),
                right_components:r.regions.iter().filter(|r|r.side==1).count(),
            });
            // Deliberately keep category UNKNOWN and whole-primitive support off.
            if d.partial_legwear() { d.reason="mixed_primitive_legwear_regions"; }
        }
        d
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn test_evidence(y_range: [f32;2], skirt: usize, legs: usize, feet: usize, upper: usize) -> Evidence {
        Evidence { vertices: 100, skirt_joints: skirt, leg_joints: legs, foot_joints: feet,
            upper_joints: upper, garment_joints: 90, head_joints: 0, y_range: Some(y_range), hips_y: Some(0.65) }
    }
    #[test]
    fn skirt_without_spring_groups_confident_from_name_and_weights() {
        let d = Diagnostic::new(Some("Skirt.baked"), Some("Skirt"), Some("Cloth_0"), None)
            .finish(test_evidence([0.45,0.72],68,0,0,0));
        assert_eq!(d.category, Category::Skirt);
        assert_eq!(d.reason, "name_and_skin_geometry");
        assert_eq!(d.skirt_binding(false), Some("recognized_without_interactive_hem"));
        assert_eq!(d.skirt_binding(true), Some("bound_hem_handles"));
    }
    #[test]
    fn shared_material_does_not_decide_role() {
        let examples = [
            ("Skirt", test_evidence([0.45,0.72],68,0,0,0), Category::Skirt),
            ("Shoe", test_evidence([-0.02,0.08],0,99,99,0), Category::Footwear),
            ("Tights", test_evidence([-0.02,0.58],0,95,20,0), Category::Legwear),
            ("Sweater", test_evidence([0.63,0.94],0,0,0,95), Category::UpperGarment),
            ("Mesh", test_evidence([0.45,0.72],68,0,0,0), Category::Unknown),
        ];
        for (name,e,expected) in examples {
            assert_eq!(Diagnostic::new(Some(name), None, Some("SharedSkirtMaterial"), None).finish(e).category, expected);
        }
    }
    #[test]
    fn diagnostics_distinguish_binding_and_semantic_category() {
        let d=Diagnostic::new(Some("MergedMesh"),None,None,None).finish(Evidence::default());
        assert_eq!(d.skirt_binding(true),Some("bound_hem_handles"));
        assert_eq!(d.skirt_binding(false),None);
        let material=Diagnostic::new(Some("Body.018"),Some("Mesh"),Some("Stocking"),None)
            .finish(test_evidence([0.03,0.95],0,55,0,32));
        assert!(material.regional_material_hint());
        assert!(!material.confirmed_legwear());
        assert!(!material.partial_legwear()); // no component geometry, hint alone proves nothing
        let conflict=Diagnostic::new(Some("Top"),Some("Mesh"),Some("Stocking"),None);
        assert!(!conflict.regional_material_hint());
        let skin=Diagnostic::new(Some("Body"),Some("Mesh"),Some("Body_SKIN"),None);
        assert!(!skin.regional_material_hint());
    }
    #[test]
    fn ambiguous_and_unsupported_geometry_stay_unknown() {
        let e = test_evidence([0.45,0.72],68,0,0,0);
        for (mesh,node) in [("BodySkirt","Skirt"), ("Skirt","Boot"), ("SkirtBelt","Mesh"), ("Skirt","BodySkirt")] {
            assert_eq!(Diagnostic::new(Some(mesh), Some(node), None,None).finish(e.clone()).category,Category::Unknown);
        }
        assert_eq!(Diagnostic::new(Some("Skirt"),None,None,None).finish(test_evidence([0.45,0.72],0,10,0,10)).category,Category::Unknown);
    }
    #[test]
    fn explicit_role_wins_and_neither_classification_nor_names_enable_actions() {
        let d = Diagnostic::new(Some("Skirt"),Some("Shoe"),None,Some(Role::Skin)).finish(Evidence::default());
        assert_eq!(d.category,Category::Skin);
        assert_eq!(d.reason,"explicit_role");
        assert_eq!(d.skirt_binding(false),None);
    }
}
