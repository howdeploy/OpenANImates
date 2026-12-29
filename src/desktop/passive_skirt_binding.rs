//! Import and inspection glue for the independent passive skirt path.
use super::{garment_classification, passive_skirt::Panel, Rig, Role};
use glam::{Mat4, Vec2, Vec3};
use std::collections::BTreeMap;

impl Rig {
    pub(super) fn bind_passive_skirts(&mut self, names:&[&str], neutral:&[Mat4]) {
        let palettes=self.skins.iter().map(|s|s.joints.iter().zip(&s.inverse).map(|(&j,&m)|neutral[j]*m).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut sk=vec![false;names.len()];
        for &i in &self.order {
            sk[i]=garment_classification::skirt_joint_name(names[i]) || self.parents[i].is_some_and(|p|sk[p]);
            if self.bones.values().any(|&b|b==i) {sk[i]=false;}
        }
        let mut out=BTreeMap::new();
        for (i,p) in self.parts.iter().enumerate() {
            if !p.garment_diagnostic.passive_candidate() {continue;}
            if p.tags.role!=Role::Plain || p.cloth.targets().next().is_some() || self.skirts.contains_key(&p.vertex_group) || p.synthetic_inner {
                out.insert(i,Panel::inactive("existing_binding_or_nonplain_role"));continue;
            }
            let Some(skin)=p.skin else {out.insert(i,Panel::inactive("no_skin"));continue;};
            // Existing authored springs have priority; never stack a second simulator.
            let joints=&self.skins[skin].joints;
            if self.chains.iter().any(|c|c.nodes().any(|n|sk[n] && joints.contains(&n))) {
                out.insert(i,Panel::inactive("authored_dynamics_take_priority"));continue;
            }
            let mut influences=vec![0.;p.positions.len()];
            let mut sources=std::collections::HashSet::new();
            for &v in &p.indices {
                let v=v as usize;
                influences[v]=p.joint_weights(v).filter(|&(slot,w)| {
                    let j=joints[slot as usize];let use_it=w>0. && sk[j];if use_it {sources.insert(j);}use_it
                }).map(|(_,w)|w).sum();
            }
            if sources.len()<2 {out.insert(i,Panel::inactive("insufficient_independent_skirt_weights"));continue;}
            let points=self.posed_part(p,&self.weights,&palettes,neutral).0;
            let budget=std::cell::Cell::new(12_000_000);
            let coverage=p.texture.and_then(|t|self.coverage(t));
            let panel=Panel::bind(&points,&p.indices,&influences,self.scale,|f|{
                if p.opaque_backing {return true;}
                if !p.passive_alpha_test {return false;}
                let Some(c)=coverage else {return false;};
                let uv=[0,1,2].map(|k|p.uv[p.indices[3*f+k] as usize]);
                c.solid_uv_bounds(uv,&budget)
            });
            out.insert(i,panel);
        }
        self.passive_skirts=out;
    }

    pub(crate) fn passive_skirt_count(&self)->usize {self.passive_skirts.values().filter(|s|s.movable()>0).count()}
    pub(super) fn passive_report(&self)->Vec<serde_json::Value>{
        self.passive_skirts.iter().map(|(i,p)|serde_json::json!({"part":i,"reason":p.reason,"movable":p.movable(),
            "name":self.parts[*i].garment_diagnostic.mesh_name(),"bound_hem_handle":self.parts[*i].cloth.targets().any(|t|matches!(t,crate::Target::Hem(_))),
            "max_horizontal_mm":if p.movable()>0{4}else{0},"vertical_mm":0})).collect()
    }
    /// CLI A/B: render the same pose and physical settings twice. Only the passive
    /// bindings are absent from B. A short lower-limb motion or authored clip drives both.
    pub(super) fn passive_motion_probe(&mut self,state:&super::Companion,clip:Option<usize>)->serde_json::Value {
        use super::super::skirt::Simulation;
        let mut a=Simulation::default();let mut b=Simulation::default();
        let mut cfg=a.physics();cfg.enabled=true;cfg.lower_cloth=true;cfg.mode=crate::profile::PhysicsMode::Engine;
        a.set_physics(cfg);b.set_physics(cfg);
        let seed=self.frame(None,state,None).anchor(crate::Target::LeftFoot);
        let (mut h,mut y,mut topology,mut tail)=(0f32,0f32,true,0f32);
        for i in 0..55 {
            let time=i as f32*0.016;let phase=((i as f32)/8.).min(1.);
            let c=clip.map(|k|(k, time.min(0.20)));
            let reach=if clip.is_none(){seed.map(|q|(crate::Target::LeftFoot,q+Vec3::new(0.035*phase,0.07*phase,0.025*phase)*self.scale))}else{None};
            a.begin(i*16);b.begin(i*16);
            let va=self.evaluate_inner(c,state,reach,None,None,false,None,Some(&mut a),None);
            let bind=std::mem::take(&mut self.passive_skirts);
            let vb=self.evaluate_inner(c,state,reach,None,None,false,None,Some(&mut b),None);
            self.passive_skirts=bind;
            topology &= va.face_count()==vb.face_count();
            tail=0.;
            for (p,q) in va.faces().iter().zip(vb.faces()) {
                for (u,v) in p.vertices.into_iter().zip(q.vertices) {
                    let d=(u-v)*1000./self.scale;
                    let horiz=Vec2::new(d.x,d.z).length();
                    h=h.max(horiz);y=y.max(d.y.abs());tail=tail.max(horiz);
                }
            }
        }
        serde_json::json!({"frames":55,"peak_horizontal_mm":h,"peak_vertical_mm":y,
            "last_frame_horizontal_mm":tail,"same_triangle_count":topology,"driver":if clip.is_some(){"authored_clip"}else{"bounded_foot_pose"}})
    }
    pub(super) fn passive_driver(&self,world:&[Mat4])->Option<(Vec3,Vec2)> {
        let at=|n:&str|self.bones.get(n).map(|&j|world[j].w_axis.truncate());
        let hips=at("hips")?;let l=at("leftLowerLeg")?-hips;let r=at("rightLowerLeg")?-hips;
        let signal=hips+0.6*l-0.45*r;
        Some((self.scaled(hips),Vec2::new(signal.x,signal.z)))
    }
}

