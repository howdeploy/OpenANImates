//! Test-only semantic persistent-state equivalence; no raw geometry export.
//! Every mutable field is included (destructuring deliberately has no `..`).
use super::*;
trait Exact{fn same(&self,b:&Self)->bool;}
macro_rules! plain{($($t:ty),*)=>{$(impl Exact for $t{fn same(&self,b:&Self)->bool{self==b}})*};}
plain!(bool,u64,usize,crate::Target,crate::profile::PhysicsMode,crate::profile::StockingsTearMode);
impl Exact for f32{fn same(&self,b:&Self)->bool{self.to_bits()==b.to_bits()}}
impl Exact for Vec3{fn same(&self,b:&Self)->bool{self.to_array().map(f32::to_bits)==b.to_array().map(f32::to_bits)}}
impl Exact for Quat{fn same(&self,b:&Self)->bool{self.to_array().map(f32::to_bits)==b.to_array().map(f32::to_bits)}}
impl<T:Exact> Exact for Vec<T>{fn same(&self,b:&Self)->bool{self.len()==b.len()&&self.iter().zip(b).all(|(a,b)|a.same(b))}}
impl<T:Exact> Exact for Option<T>{fn same(&self,b:&Self)->bool{match(self,b){(Some(a),Some(b))=>a.same(b),(None,None)=>true,_=>false}}}
impl<A:Exact,B:Exact> Exact for (A,B){fn same(&self,b:&Self)->bool{self.0.same(&b.0)&&self.1.same(&b.1)}}
impl<A:Exact,B:Exact,C:Exact,D:Exact,E:Exact> Exact for (A,B,C,D,E){fn same(&self,b:&Self)->bool{self.0.same(&b.0)&&self.1.same(&b.1)&&self.2.same(&b.2)&&self.3.same(&b.3)&&self.4.same(&b.4)}}
impl<T:Exact> Exact for HashMap<usize,T>{fn same(&self,b:&Self)->bool{self.len()==b.len()&&self.iter().all(|(i,a)|b.get(i).is_some_and(|b|a.same(b)))}}
// Exhaustive names couple this test certificate to the actual state types.
macro_rules! record{($t:ty,$($f:ident),+)=>{impl Exact for $t{fn same(&self,b:&Self)->bool{let Self{$($f),+}=self;true $(&&$f.same(&b.$f))+}}};}
record!(LegContact,start,end,start_radius,end_radius);
record!(FrameSteps,remainder,count);
record!(Swing,offset,velocity,travel,carrier_speed,contact);
record!(HemGrab,vertex,start,goal_start,axis_center,up_dir,out_dir,patch);
record!(Deformation,previous,current);
record!(Cloth,points,previous,previous_h,was_touched,shown_blend,surface_offsets,rendered,displayed_bodies,surface_turn,surface_ms,leg_recovery,surface_release,animated,bodies,held,shown_nodes,grab,contact_hold,display,swing,turn);
record!(Strand,points,previous,animated,root_turns,bodies,display,tipped,center_pos,was_touched,contact_hold);
record!(Wind,place,direction,forward,radius,strength,turbulence);
record!(crate::profile::PhysicsTuning,gravity,stiffness,damping,cursor);
record!(crate::profile::PhysicsSettings,enabled,mode,upper_cloth,lower_cloth,ears_tails,breasts,hair,upper_tuning,lower_tuning,ears_tails_tuning,breasts_tuning,hair_tuning,hair_gravity_hang,cursor_radius,cursor_turbulence,stockings_tear,stockings_tear_mode);
impl Simulation{
    pub(crate) fn assert_neutral_late_state_exact(&self,b:&Self){
        let Self{passive_swing,physics,chest_touch,wind,origin,cloths,strands,last,now,steps,settle_until}=self;
        assert!(passive_swing.proof_exact(&b.passive_swing),"passive swing state differs");
        assert!(physics.same(&b.physics),"physics settings differ");
        assert!(chest_touch.same(&b.chest_touch),"unrelated state differs");
        assert!(wind.same(&b.wind)&&origin.same(&b.origin),"wind/origin differs");
        assert!(cloths.same(&b.cloths),"independent group state differs");
        assert!(strands.same(&b.strands),"strand state differs");
        assert!(last.same(&b.last)&&now.same(&b.now)&&steps.same(&b.steps)&&settle_until.same(&b.settle_until),"clock/steps/awake state differs");
        assert_eq!(self.active(),b.active());
    }
}
