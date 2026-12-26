//! A distinct, high-contrast locator for an explicit smoothie/ingredient route.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) enum Locator119 { At(Pos2), Edge(Pos2, Vec2) }

fn placement119(rect:Rect,clip:glam::Vec4,at:Option<Pos2>,visible:bool,
    mode:u8,elapsed:f64,forced:bool)->Option<Locator119>{
    if !visible || !clip.is_finite() || rect.width()<148. || rect.height()<126.
        || (mode==0 && !forced){return None;}
    if let Some(at)=at{return Some(Locator119::At(at));}
    if !forced && (mode==0 || mode==1 && elapsed<2.4){return None;}
    if clip.w>0.06 && clip.x.abs()<=clip.w && clip.y.abs()<=clip.w{return None;}
    let v=vec2(clip.x*rect.width(),-clip.y*rect.height());
    // Directly behind: there is no unambiguous direction to turn.
    if v.length_sq()<0.01{return None;}
    let half=rect.size()*0.5-vec2(27.,56.);
    let tip=rect.center()+v/(v.x.abs()/half.x).max(v.y.abs()/half.y);
    Some(Locator119::Edge(tip,v.normalized()))
}

impl Room{
    pub(in super::super) fn ingredient_alternative144(&self,p:&egui::Painter,rect:Rect,m:Mat4,
        obj:Object,world:Vec3,primary:Vec3){
        if !self.show_interaction_objectives||!self.show_interaction_hints||self.guide_mode112==0
            || !self.world_prompt_visible108(world,obj){return;}
        let Some(at)=world_point108(rect,m,world) else{return;};
        let origin=world_point108(rect,m,primary);
        let at=at+vec2(0.,-12.);
        if !rect.shrink(12.).contains(at)||origin.is_some_and(|x|x.distance(at)<15.){return;}
        let theme=palette113(p);
        p.circle_filled(at,7.5,theme.dark);
        p.circle_stroke(at,7.0,Stroke::new(1.35,theme.light));
        p.circle_filled(at,2.1,theme.light);
    }
    pub(in super::super) fn ingredient_locator119(&self,p:&egui::Painter,rect:Rect,m:Mat4,
        obj:Object,world:Vec3,caption:&str)->Option<Locator119>{
        if !self.show_interaction_objectives || self.motion.is_some() || self.wheel.is_some(){return None;}
        let now=p.ctx().input(|i|i.time);
        let id=p.layer_id().id.with("ingredient-delay119");
        let key=p.ctx().input(|i|i.key_down(Key::H));
        let (age,forced)=p.ctx().data_mut(|d|{
            let (last,t,end,prev)=d.get_temp::<(Object,f64,f64,f64)>(id).unwrap_or((obj,now,-1.,now));
            let t=if last!=obj || now-prev>0.4{now}else{t};
            let end=if key{now+3.}else{end};
            d.insert_temp(id,(obj,t,end,now));
            (now-t,now<=end)
        });
        if self.guide_mode112==0 && !forced{return None;}
        let pass=p.ctx().cumulative_pass_nr();
        let action=p.ctx().data(|d|d.get_temp::<PromptMemory115>(p.layer_id().id.with("world-place115")))
            .filter(|a|a.pass==pass);
        // The live affordance already says exactly what can be pressed.
        if action.is_some() && self.target()==Some(obj){return None;}
        let clip=m*world.extend(1.);
        let on=world_point108(rect,m,world);
        if on.is_none() && !forced && self.guide_mode112==1 && age<2.4{
            p.ctx().request_repaint_after(std::time::Duration::from_millis(150));
            return None;
        }
        let found=placement119(rect,clip,on,self.world_prompt_visible108(world,obj),
            self.guide_mode112,age,forced)?;
        let (size,_)=dimensions113(p,rect);
        // Explicit navigation text never falls below readable contrast/size;
        // ordinary action pill theme and opacity are left untouched.
        let z=size.clamp(0.81,1.65);
        let theme=palette113(p);
        // Fully opaque, palette-tinted ink remains legible on bright shelves;
        // only trim and directional cue pick up the brighter preset accent.
        let ink=theme.dark.lerp_to_gamma(Color::from_rgb(17,24,28),0.48);
        let paper=Color::from_rgb(250,248,229);
        let trim=theme.light.lerp_to_gamma(paper,0.58);
        let rule=Stroke::new(1.4*z,trim);
        let outline=Stroke::new(4.*z,ink);
        let goal=p.ctx().data(|d|d.get_temp::<ObjectiveFrame115>(objective_key115(p)).and_then(|f|f.reserve));
        let hot=Rect::from_center_size(rect.center(),vec2(35.,35.));
        let free=|b:Rect|!hot.intersects(b) && !goal.is_some_and(|g|g.expand(5.).intersects(b))
            && !action.is_some_and(|a|a.bounds.expand(6.).intersects(b));
        match found{
            Locator119::At(anchor)=>{
                let mut job=egui::text::LayoutJob::simple(caption.to_owned(),room_face(p,17.*z),paper,
                    (rect.width()*0.58).min(232.*z));
                job.wrap.max_rows=2;
                let words=p.layout_job(job);
                let half=(words.size()+vec2(22.,13.)*z)*0.5;
                let physical=physical_affordance115(rect,m,world,obj);
                let id=p.layer_id().id.with("ingredient-place119");
                let old=p.ctx().data(|d|d.get_temp::<PromptMemory115>(id))
                    .filter(|last|pass.saturating_sub(last.pass)<=2 && last.world.distance_squared(world)<0.022)
                    .map(|last|(last.side,last.anchor,last.pos));
                let (side,pos)=[action.map(|a|a.bounds),goal,Some(hot),None].into_iter()
                    .filter_map(|avoid|place_world115(rect,anchor,half,27.*z,avoid,physical,old))
                    .find(|(_,pos)|free(Rect::from_center_size(*pos,half*2.)))?;
                let badge=Rect::from_center_size(pos,half*2.);
                // Shorten the leader at the control keep-out boundary instead of painting across it.
                let start=anchor.clamp(badge.min,badge.max);
                let delta=anchor-start;
                if delta.length_sq()>1.{
                    let d=delta.normalized();
                    let steps=if let Some(bounds)=physical{
                        (5..=25).map(|i|start+d*(i as f32*z))
                            .take_while(|q|(!bounds.expand(2.).contains(*q)) && q.distance(start)<delta.length()-4.*z)
                            .last()
                    }else{Some(start+d*(delta.length()-4.*z).min(24.*z))};
                    if let Some(end)=steps{
                        p.line_segment([start,end],outline);
                        p.line_segment([start,end],rule);
                    }
                }
                p.rect_filled(badge.translate(vec2(0.,2.*z)),6.,Color::from_black_alpha(115));
                p.rect_filled(badge,6.,ink);
                p.rect_stroke(badge,6.,rule,egui::StrokeKind::Inside);
                p.galley(badge.center()-words.rect.center().to_vec2(),words,paper);
                p.ctx().data_mut(|d|d.insert_temp(id,PromptMemory115{pass,world,side,anchor,pos,bounds:badge}));
            }
            Locator119::Edge(c,d)=>{
                let n=vec2(-d.y,d.x);
                if !free(Rect::from_center_size(c,vec2(36.,36.)*z)){return None;}
                p.circle_filled(c,13.*z,ink);
                p.circle_stroke(c,13.*z,rule);
                for side in [-1.,1.]{
                    p.line_segment([c+d*5.*z,c-d*3.*z+n*side*5.*z],Stroke::new(2.*z,paper));
                }
            }
        }
        Some(found)
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify119(){
    let rect=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let v=super::super::vec3;
    let mut room=Room::default();
    let eye=v(-2.23,1.58,3.87);
    room.eye=eye;
    let handle=room.kitchen.grip(1);
    let obj=Object::Fridge(1);
    let matrix=|target|Mat4::perspective_rh_gl(65.89_f32.to_radians(),rect.width()/rect.height(),0.035,96.)
        *Mat4::look_at_rh(eye,target,Vec3::Y);
    assert!(room.world_prompt_visible108(handle,obj));
    for at in [handle,handle+Vec3::Z*0.26]{
        let m=matrix(at);
        let ctx=egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            let p=ctx.layer_painter(egui::LayerId::background());
            assert!(room.ingredient_locator119(&p,rect,m,obj,handle,"Open the fridge").is_some());
        });
    }
    let c=matrix(handle)*handle.extend(1.);
    let out=glam::Vec4::new(c.w*2.,0.,c.z,c.w);
    assert!(placement119(rect,out,None,true,1,1.,false).is_none());
    assert!(matches!(placement119(rect,out,None,true,1,2.4,false),Some(Locator119::Edge(..))));
    assert!(placement119(rect,out,None,true,0,20.,false).is_none());
    assert!(placement119(rect,out,None,true,0,0.,true).is_some());
    assert!(placement119(rect,out,None,false,2,10.,true).is_none(),"no target pointer through occlusion");
    assert!(placement119(rect,c,Some(rect.center()),false,2,10.,true).is_none());
    eprintln!("GUIDE119_RENDER_RULES_OK actual fridge target, visible placement, delayed H/auto edge, occlusion");
}
