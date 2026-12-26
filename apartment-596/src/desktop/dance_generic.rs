//! Unity Transform bindings are local TRS curves, not Humanoid muscles.
//! Convert bind-relative deltas into the same basis as Motion::from_gltf.
use super::{Motion,Track};
use super::super::{humanoid,path_hash,RootMotion};
use crate::ui::rig::BONE_ALIASES;
use glam::{Mat4,Quat,Vec3};
use serde::Deserialize;
use std::collections::{BTreeMap,HashMap,HashSet};
use unity_rs_core::{animation_clip::AnimationClip,avatar::Avatar,studio::Studio};

#[derive(Default,Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ui) struct UnityMap {
    pub clip_id:Option<i64>,
    pub avatar_id:Option<i64>,
    pub animator_id:Option<i64>,
    pub hip_height:Option<f32>,
    pub foot_ik:Option<f32>,
    #[serde(default)] pub root_motion:RootMotion,
    #[serde(default)] paths:BTreeMap<String,Mapping>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mapping {
    bone:String,
    hash:Option<u32>,
    rotation:Option<[f32;4]>,
    position:Option<[f32;3]>,
    parent_rotation:Option<[f32;4]>,
    parent_scale:Option<[f32;3]>,
}

#[derive(Default,Clone)]
struct Bind {
    name:String,
    rotation:Option<Quat>,
    position:Option<Vec3>,
    parent:Quat,
    vector:Mat4,
}

fn quat(q:Quat)->Result<Quat,String> {
    let n=q.length_squared();
    if !(1e-8..=1e6).contains(&n) {return Err("invalid Transform quaternion".into());}
    Ok(q.normalize())
}

fn key(name:&str)->String {name.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}

fn aliases()->HashMap<String,String> {
    let mut names=HashMap::new();
    for name in humanoid::names(false).into_iter().chain(humanoid::names(true)) {
        names.insert(key(&name),name);
    }
    for &(bone,list) in BONE_ALIASES {
        for alias in list {names.insert(key(alias),bone.into());}
    }
    names.insert("jaw".into(),"jaw".into());
    names
}

fn target(names:&HashMap<String,String>,path:&str,id:u32)->String {
    if path.is_empty() || id==0 {return "root".into();}
    let leaf=path.rsplit('/').next().unwrap_or(path);
    names.get(&key(leaf)).cloned().unwrap_or_else(||format!("@{id}"))
}

pub(super) struct Skeleton {
    nodes:HashMap<u32,Bind>,
    height:f32,
    foot_ik:f32,
    warned:bool,
}

impl Skeleton {
    pub fn read(studio:&Studio,clip:&AnimationClip,map:&UnityMap)->Result<Self,String> {
        if map.avatar_id.is_some() && map.animator_id.is_some() {
            return Err("select either an Avatar or an Animator hierarchy".into());
        }
        if map.paths.len()>512 || map.hip_height.is_some_and(|h|!(0.01..=1000.).contains(&h)) {
            return Err("invalid Unity skeleton map or hip_height".into());
        }
        let mut names=aliases();
        let mut nodes=HashMap::new();
        let mut ids=HashSet::new();
        for b in &clip.binding_constant.generic_bindings {
            if b.type_id==4 {ids.insert(b.path);}
        }
        for path in clip.rotation_curves.iter().map(|c|&c.path)
            .chain(clip.euler_curves.iter().map(|c|&c.path)).chain(clip.position_curves.iter().map(|c|&c.path)) {
            let hash=path_hash(path);
            ids.insert(hash);
            nodes.insert(hash,Bind{name:target(&names,path,hash),..Default::default()});
        }
        if ids.len()>512 {return Err("too many animated Transform paths".into());}
        let mut best=None;
        let mut score=0;
        for obj in studio.objects().filter(|o|map.animator_id.is_none() && o.class_id()==90
            && map.avatar_id.is_none_or(|id|o.path_id()==id)).take(16) {
            let avatar=match obj.read_avatar(unity_rs_core::avatar::AvatarReadLimits {
                maximum_total_allocation_bytes:32*1024*1024,maximum_nested_objects:65536,
                maximum_total_string_bytes:4*1024*1024,..Default::default()
            }) {
                Ok(a)=>a,
                Err(e) if map.avatar_id.is_some()=>return Err(e.to_string()),
                Err(_)=>continue,
            };
            let matched=avatar.paths.iter().filter(|p|p.hash!=0 && ids.contains(&p.hash)).count();
            if matched>score || map.avatar_id.is_some() {
                score=matched;
                best=Some(avatar);
            }
        }
        if best.is_none() && map.avatar_id.is_some() {return Err("requested Unity Avatar not found".into());}
        let mut height=None;
        if let Some(avatar)=best {
            if let Some(description)=&avatar.human_description {
                for b in &description.human_bones {
                    if let Some(name)=names.get(&key(&b.human_name)).cloned() {
                        names.insert(key(&b.bone_name),name);
                    }
                }
            }
            height=read_avatar(&avatar,&names,&mut nodes,!ids.contains(&0))?;
        } else if map.animator_id.is_some() || studio.objects().any(|o|o.class_id()==1) {
            match hierarchy(studio,&ids,&names,map.animator_id) {
                Ok((binds,h))=>{nodes.extend(binds);height=h;}
                Err(e) if map.animator_id.is_some()=>return Err(e),
                Err(e)=>eprintln!("OpenANImates Generic: {e}, using clip reference or explicit map"),
            }
        }
        let mut mapped=HashSet::new();
        for (path,b) in &map.paths {
            if path.len()>1024 || path.chars().any(char::is_control) || b.bone.len()>1024 {
                return Err("invalid Unity Transform path".into());
            }
            let id=b.hash.unwrap_or_else(||path_hash(path));
            if !mapped.insert(id) {return Err(format!("duplicate Unity binding id {id}"));}
            let bind=nodes.entry(id).or_default();
            bind.name=if b.bone=="root" {"root".into()}
                else if let Some(p)=b.bone.strip_prefix('@').filter(|p|!p.is_empty()) {format!("@{}",path_hash(p))}
                else {names.get(&key(&b.bone)).cloned().ok_or_else(||format!("unknown bone {:?}",b.bone))?};
            if let Some(q)=b.rotation {bind.rotation=Some(quat(Quat::from_array(q))?);}
            if let Some(p)=b.position {
                if p.iter().any(|v|v.abs()>10000.) {return Err("invalid bind position".into());}
                bind.position=Some(p.into());
            }
            if b.parent_rotation.is_some() || b.parent_scale.is_some() {
                if let Some(r)=b.parent_rotation {bind.parent=quat(Quat::from_array(r))?;}
                let scale=Vec3::from(b.parent_scale.unwrap_or([1.;3]));
                if !scale.is_finite() || scale.abs().max_element()>1000. {return Err("invalid parent scale".into());}
                bind.vector=Mat4::from_scale_rotation_translation(scale,bind.parent,Vec3::ZERO);
            }
        }
        for (alias,name) in &names {
            if ids.contains(&path_hash(alias)) {
                nodes.entry(path_hash(alias)).or_insert_with(||Bind{name:name.clone(),..Default::default()});
            }
            nodes.entry(path_hash(name)).or_insert_with(||Bind{name:name.clone(),..Default::default()});
        }
        for &(name,list) in BONE_ALIASES {
            for path in list {
                nodes.entry(path_hash(path)).or_insert_with(||Bind{name:name.into(),..Default::default()});
            }
        }
        Ok(Self {nodes,height:map.hip_height.or(height).unwrap_or(1.),warned:false,
            foot_ik:map.foot_ik.unwrap_or(1.)})
    }

    fn bind(&mut self,hash:u32,has_reference:bool,rotation:bool)->Bind {
        let b=self.nodes.get(&hash).cloned().unwrap_or_else(||Bind {
            name:if hash==0 {"root".into()} else {format!("@{hash}")},..Default::default()
        });
        if !self.warned && !has_reference && b.name!="root" &&
            (if rotation {b.rotation.is_none()} else {b.position.is_none()}) {
            self.warned=true;
            eprintln!("OpenANImates Generic: missing source bind data, using first key for unmapped rest channels");
        }
        b
    }

    pub fn rotation(&mut self,m:&mut Motion,hash:u32,reference:Option<Quat>,times:Vec<f32>,
                    values:Vec<Quat>)->Result<(),String> {
        let b=self.bind(hash,reference.is_some(),true);
        let first=*values.first().ok_or("empty Transform rotation")?;
        let rest=quat(if b.name=="root" {first} else {b.rotation.or(reference).unwrap_or(first)})?;
        let values=values.into_iter().map(|q|{
            let d=quat(b.parent*quat(q)?*rest.inverse()*b.parent.inverse())?;
            Ok([d.x,-d.y,-d.z,d.w])
        }).collect::<Result<Vec<_>,String>>()?;
        let track=Track {times,values,step:false};
        if b.name=="root" {
            if m.root_rotation.replace(track).is_some() {return Err("duplicate root rotation".into());}
        }
        else if m.rotations.insert(b.name.clone(),track).is_some() {
            return Err(format!("ambiguous rotation mapping to {}",b.name));
        }
        Ok(())
    }

    pub fn translation(&mut self,m:&mut Motion,hash:u32,reference:Option<Vec3>,times:Vec<f32>,
                       values:Vec<Vec3>)->Result<(),String> {
        let b=self.bind(hash,reference.is_some(),false);
        let first=*values.first().ok_or("empty Transform translation")?;
        let rest=if b.name=="root" {first} else {b.position.or(reference).unwrap_or(first)};
        let values=values.into_iter().map(|p|{
            let v=b.vector.transform_vector3(p-rest)/self.height;
            [-v.x,v.y,v.z]
        }).collect();
        let track=Track {times,values,step:false};
        if b.name=="root" {
            if m.root_translation.replace(track).is_some() {return Err("duplicate root translation".into());}
        }
        else if b.name=="hips" {
            if m.hips.replace(track).is_some() {return Err("ambiguous hips mapping".into());}
        } else if m.translations.insert(b.name.clone(),track).is_some() {
            return Err(format!("ambiguous position mapping to {}",b.name));
        }
        Ok(())
    }

    pub fn uses_animator_root(&self)->bool {
        self.nodes.get(&0).is_none_or(|b|b.name=="root")
    }

    pub fn finish(self,m:&mut Motion) {
        m.foot_ik=self.foot_ik;
    }
}

// Generic prefabs can include only GameObjects and Transforms. Walk from the
// Animator, keeping the complete rest parent basis even for unanimated bones.
fn hierarchy(studio:&Studio,ids:&HashSet<u32>,names:&HashMap<String,String>,animator:Option<i64>)
    ->Result<(HashMap<u32,Bind>,Option<f32>),String> {
    let mut limits=unity_rs_core::scene_hierarchy::SceneHierarchyLimits {
        maximum_game_objects:8192, maximum_total_components:32768,
        maximum_total_transform_child_references:16384, maximum_hierarchy_edges:8192,
        maximum_total_material_references:16384, maximum_total_bone_references:65536,
        maximum_index_bytes:4*1024*1024, ..Default::default()
    };
    limits.scene.maximum_string_bytes=1024;
    limits.scene.maximum_transform_children=8192;
    limits.scene.maximum_game_object_components=1024;
    limits.renderer.maximum_bones=8192;
    limits.renderer.maximum_materials=1024;
    limits.renderer.maximum_blend_shape_weights=65536;
    let tree=studio.scene_hierarchy(limits).map_err(|e|e.to_string())?;
    let mut best=None;
    let mut score=0;
    let mut budget=16384usize;
    for root in tree.nodes.iter().filter(|node|match animator {
        Some(id)=>node.animator.as_ref().is_some_and(|a|a.component.path_id==id),
        None=>node.animator.is_some() || node.parent.is_none(),
    }) {
        let mut stack=vec![(root.object,String::new(),Mat4::IDENTITY,Quat::IDENTITY)];
        let mut binds=HashMap::new();
        let mut heights=HashMap::new();
        let mut duplicates=HashSet::new();
        while let Some((id,path,basis,parent))=stack.pop() {
            budget=budget.checked_sub(1).ok_or("Unity hierarchy visit limit")?;
            let Some(node)=tree.node(id) else {continue};
            let Some(t)=&node.transform else {continue};
            let q=t.local_rotation;
            let r=quat(Quat::from_xyzw(q.x,q.y,q.z,q.w))?;
            let p=Vec3::new(t.local_position.x,t.local_position.y,t.local_position.z);
            let s=Vec3::new(t.local_scale.x,t.local_scale.y,t.local_scale.z);
            let world=basis*Mat4::from_scale_rotation_translation(s,r,p);
            if !world.is_finite() {return Err("non-finite Transform hierarchy".into());}
            let hash=path_hash(&path);
            let name=target(names,&path,hash);
            if matches!(name.as_str(),"hips"|"leftFoot"|"rightFoot") {
                heights.insert(name.clone(),world.w_axis.y);
            }
            if ids.contains(&hash) && binds.insert(hash,Bind {
                name,rotation:Some(r),position:Some(p),parent,vector:basis,
            }).is_some() {duplicates.insert(hash);}
            for child in &node.children {
                let Some(next)=tree.node(*child) else {continue};
                let sub=if path.is_empty() {next.name.clone()} else {format!("{path}/{}",next.name)};
                if sub.len()<=1024 {stack.push((*child,sub,world,(parent*r).normalize()));}
            }
        }
        binds.retain(|id,_|!duplicates.contains(id));
        let matches=binds.keys().filter(|&&key|key!=0).count();
        if matches>score || (animator.is_some() && best.is_none() && !binds.is_empty()) {
            score=matches;
            best=Some((binds,hip_height(&heights)));
        }
    }
    best.ok_or_else(||"no matching Animator hierarchy".into())
}

fn hip_height(heights:&HashMap<String,f32>)->Option<f32> {
    let foot=heights.get("leftFoot").or_else(||heights.get("rightFoot"));
    heights.get("hips").zip(foot).map(|(h,f)|(h-f).abs()).filter(|h|*h>0.01 && h.is_finite())
}

fn read_avatar(avatar:&Avatar,names:&HashMap<String,String>,nodes:&mut HashMap<u32,Bind>,
               infer_root:bool)->Result<Option<f32>,String> {
    let c=&avatar.constant;
    let ids=c.avatar_skeleton.ids.read_values(16384).map_err(|e|e.to_string())?;
    let pose=if c.default_pose.xforms.len()==ids.len() {&c.default_pose} else {&c.avatar_skeleton_pose};
    if ids.len()!=pose.xforms.len() || ids.len()!=c.avatar_skeleton.nodes.len() {
        return Err("Unity Avatar skeleton and reference pose disagree".into());
    }
    for p in &avatar.paths {
        nodes.entry(p.hash).or_insert_with(||Bind{name:target(names,&p.path,p.hash),..Default::default()});
    }
    let mut world:Vec<(Mat4,Quat)>=Vec::with_capacity(ids.len());
    let mut heights=HashMap::new();
    for (i,&id) in ids.iter().enumerate() {
        let parent=c.avatar_skeleton.nodes[i].parent_id;
        let (basis,r)=if parent<0 {(Mat4::IDENTITY,Quat::IDENTITY)}
            else {*world.get(parent as usize).ok_or("unordered or cyclic Unity Avatar")?};
        let t=pose.xforms[i];
        let q=quat(Quat::from_xyzw(t.rotation.x,t.rotation.y,t.rotation.z,t.rotation.w))?;
        let p=Vec3::new(t.translation.x,t.translation.y,t.translation.z);
        let s=Vec3::new(t.scale.x,t.scale.y,t.scale.z);
        let at=basis*Mat4::from_scale_rotation_translation(s,q,p);
        if !at.is_finite() {return Err("non-finite Unity Avatar transform".into());}
        world.push((at,(r*q).normalize()));
        let b=nodes.entry(id).or_insert_with(||Bind{
            name:if id==0 {"root".into()} else {format!("@{id}")},..Default::default()});
        if infer_root && c.root_motion_bone_index==i as i32 && b.name.starts_with('@') {
            b.name="root".into();
        }
        b.parent=r; b.vector=basis;
        b.rotation=Some(q); b.position=Some(p);
        if matches!(b.name.as_str(),"hips"|"leftFoot"|"rightFoot") {heights.insert(b.name.clone(),at.w_axis.y);}
    }
    Ok(hip_height(&heights))
}

pub(super) fn euler(v:Vec3)->Quat {
    ordered_euler(v,4)
}

fn ordered_euler(v:Vec3,order:i32)->Quat {
    let x=Quat::from_rotation_x(v.x.to_radians());
    let y=Quat::from_rotation_y(v.y.to_radians());
    let z=Quat::from_rotation_z(v.z.to_radians());
    // Unity records the order of application, so the first axis is on the right.
    match order {0=>z*y*x,1=>y*z*x,2=>x*z*y,3=>z*x*y,5=>x*y*z,_=>y*x*z}
}

pub(super) fn raw(clip:AnimationClip,mut rig:Skeleton,root_motion:RootMotion)->Result<Motion,String> {
    if !clip.compressed_rotation_curves.is_empty() {
        return Err("Generic: export packed legacy quaternion keys as uncompressed curves".into());
    }
    let mut m=Motion{version:1,duration:0.1,root_motion,..Default::default()};
    for curve in clip.rotation_curves {
        let keys=curve.curve.keyframes;
        if let Some(k)=keys.last() {m.duration=m.duration.max(k.time);}
        let times=keys.iter().map(|k|k.time).collect();
        let values=keys.into_iter().map(|k|{
            let q=k.value;
            Quat::from_xyzw(q.x,q.y,q.z,q.w)
        }).collect();
        rig.rotation(&mut m,path_hash(&curve.path),None,times,values)?;
    }
    for (rotation,curves) in [(true,clip.euler_curves),(false,clip.position_curves)] {
        for curve in curves {
            let order=curve.curve.rotation_order;
            let keys=curve.curve.keyframes;
            if let Some(k)=keys.last() {m.duration=m.duration.max(k.time);}
            let times=keys.iter().map(|k|k.time).collect();
            let values=keys.into_iter().map(|k|Vec3::new(k.value.x,k.value.y,k.value.z));
            let hash=path_hash(&curve.path);
            if rotation {
                if !(0..=5).contains(&order) {return Err("invalid Transform rotation order".into());}
                rig.rotation(&mut m,hash,None,times,values.map(|v|ordered_euler(v,order)).collect())?;
            } else {
                rig.translation(&mut m,hash,None,times,values.collect())?;
            }
        }
    }
    rig.finish(&mut m);
    Ok(m)
}
