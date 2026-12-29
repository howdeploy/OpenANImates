//! R46 independent neutral same-frame group tasks. Keep the existing solver
//! verbatim, but isolate its *owned group-local state* during one scoped queue.
//! No shared Simulation, unsafe borrow, new threads, changed timestep or control.
use super::*;
use std::{borrow::Cow,sync::{Mutex,OnceLock}};
pub(crate) const MAX_GROUPS:usize=8;
pub(crate) const MAX_RETAINED_ROWS:usize=800_000;

#[cfg(test)]thread_local!{static OVERRIDE:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
pub(crate) fn requested()->bool{
    #[cfg(test)]if let Some(v)=OVERRIDE.with(|x|x.get()){return v;}
    static FLAG:OnceLock<bool>=OnceLock::new();
    *FLAG.get_or_init(||crate::ui::perf_enabled("ANI_MIXED_NEUTRAL_JOBS"))
}
#[cfg(test)]pub(crate) fn with_requested<R>(on:bool,f:impl FnOnce()->R)->R{
    struct Reset(Option<bool>);impl Drop for Reset{fn drop(&mut self){OVERRIDE.with(|x|x.set(self.0));}}
    let _reset=Reset(OVERRIDE.with(|x|x.replace(Some(on))));f()
}
/// Diagnostic-only route evidence. Never enable during timing A/B.
pub(crate) fn note_activation(groups:usize){
    static TRACE:OnceLock<bool>=OnceLock::new();
    if *TRACE.get_or_init(||std::env::var("ANI_MIXED_NEUTRAL_TRACE").as_deref()==Ok("1")){
        eprintln!("ANI_MIXED_NEUTRAL_JOBS event=dispatch groups={groups} cap=5");
    }
}
pub(crate) struct Input<'a>{
    pub id:usize,pub mesh:&'a Mesh,pub fabric:&'a Fabric,pub points:&'a[Vec3],
    pub bodies:Cow<'a,[LegContact]>,pub scale:f32,
}
struct JobState{simulation:Simulation,done:bool}
pub(crate) struct Job<'g>{input:Input<'g>,state:Mutex<JobState>,hint:usize}
impl Job<'_>{
    pub(crate) fn cost_hint(&self)->usize{self.hint}
    pub(crate) fn solve(&self)->Vec<Vec3>{
        let mut state=self.state.lock().expect("unique neutral group state");
        assert!(!state.done,"one current group solve only");let i=&self.input;
        // Exactly the proof-gated original empty-control branch. No shared
        // model, anchor, interactive target, or owner Simulation access.
        state.simulation.end_hem_grab(i.id);
        let out=state.simulation.pose(i.id,i.mesh,i.fabric,i.points,&[],&i.bodies,i.scale);
        state.done=true;out
    }
}
/// Root retains exclusive owner borrow until scoped material/group jobs finish.
/// Each existing Cloth is moved, not copied. Slots are allocated before removal;
/// ordinary early return/failed-spawn inline drain cannot lose a state. Drop also
/// restores ownership if the original solver panics; partial mutation from a
/// panicking solver is not a recoverable frame (same panic propagates).
pub(crate) struct Batch<'s,'g>{owner:&'s mut Simulation,jobs:Vec<Job<'g>>,base_settle:u64}
impl<'s,'g> Batch<'s,'g>{
    pub(crate) fn new(owner:&'s mut Simulation,inputs:Vec<Input<'g>>)->Option<Self>{
        // All unsupported/duplicate/oversize input decisions before detaching.
        if inputs.is_empty()||inputs.len()>MAX_GROUPS||!owner.neutral_mixed_allowed(){return None;}
        let mut rows=0usize;
        for (i,p) in inputs.iter().enumerate(){
            rows=rows.checked_add(p.points.len())?;
            if rows>MAX_RETAINED_ROWS||p.points.is_empty()||!p.scale.is_finite()||p.scale<=0.
                ||!owner.enabled_for(p.mesh.kind)||inputs[..i].iter().any(|q|q.id==p.id){return None;}
        }
        let base_settle=owner.settle_until;
        // Snapshot only the immutable current-frame fields read by pose. This
        // mini Simulation owns no strands/passive state and never advances time.
        let jobs=inputs.into_iter().map(|input|{
            let m=input.mesh;let br=input.bodies.len().min(64);
            let bound=m.binds.len().saturating_mul(2+br).saturating_add(m.surface.edges.len().saturating_mul(2));
            let per=m.nodes.len().saturating_mul(5+3*br).saturating_add(m.links.len().saturating_mul(3)).saturating_add(m.folds.len());
            // Ranking hint only (never selected work, iterations or quality).
            let hint=bound.saturating_add(per.saturating_mul(owner.steps.count.saturating_mul(3).max(1))).max(1);
            let simulation=Simulation{physics:owner.physics,chest_touch:None,wind:owner.wind,origin:owner.origin,
                cloths:HashMap::with_capacity(1),last:owner.last,now:owner.now,steps:owner.steps,
                settle_until:base_settle,..Simulation::default()};
            Job{input,state:Mutex::new(JobState{simulation,done:false}),hint}
        }).collect();
        let mut tx=Self{owner,jobs,base_settle};
        // Every slot and its capacity already exists; no speculative state clone.
        for job in &mut tx.jobs{
            let state=job.state.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(cloth)=tx.owner.cloths.remove(&job.input.id){state.simulation.cloths.insert(job.input.id,cloth);}
        }
        Some(tx)
    }
    pub(crate) fn jobs(&self)->&[Job<'g>]{&self.jobs}
    pub(crate) fn commit(mut self,outputs:Vec<Vec<Vec3>>)->Vec<(usize,Vec<Vec3>)>{
        assert_eq!(outputs.len(),self.jobs.len());
        for job in &mut self.jobs{assert!(job.state.get_mut().expect("completed group").done);}
        let out=self.jobs.iter().map(|job|job.input.id).zip(outputs).collect();
        // Restore owner first, original authored group order; only then hand
        // current-frame group points to the original per-part consumer.
        drop(self);out
    }
}
impl Drop for Batch<'_,'_>{fn drop(&mut self){
    for job in &mut self.jobs{
        let state=job.state.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mini=&mut state.simulation;
        if let Some(cloth)=mini.cloths.remove(&job.input.id){self.owner.cloths.insert(job.input.id,cloth);}
        // keep_awake(true) writes the same snapshot-now+SETTLE_MS for every
        // group. Do NOT take max (old clock can be ahead); exact OR of writes.
        if mini.settle_until!=self.base_settle{self.owner.settle_until=mini.settle_until;}
    }
}}
impl Simulation{
    pub(crate) fn neutral_mixed_allowed(&self)->bool{
        let w=self.wind;
        self.enabled()&&!self.is_original_mode()&&self.chest_touch.is_none()
            // The real idle FrameCache::stir still sets finite forward/radius
            // even without motion. Exactly zero strength is inactive; copy all
            // metadata/origin unchanged (not approximate or dropped).
            &&w.strength==0.&&w.place.is_finite()&&w.direction.is_finite()&&w.forward.is_finite()
            &&w.radius.is_finite()&&w.turbulence.is_finite()&&self.origin.is_finite()
            &&self.cloths.values().all(|c|c.grab.is_none())
            &&std::env::var_os("OPENANIMATES_SKIRT_LOG").is_none()&&!skirt_trace_active()
    }
}
#[cfg(test)]mod tests{
    use super::*;
    fn fp(xs:&[Vec3])->Vec<[u32;3]>{xs.iter().map(|v|v.to_array().map(f32::to_bits)).collect()}
    #[test]fn neutral_transaction_owns_each_group_and_restores_unrun_or_duplicate(){
        let(rest,idx,paint)=super::super::stand::skirt();let fabric=Fabric::default();
        let mesh=Mesh::bind(&rest,&idx,Some(&paint),None,1.,&fabric,&[]).unwrap();
        let mut a=Simulation::default();let mut b=Simulation::default();
        let input=|id|Input{id,mesh:&mesh,fabric:&fabric,points:&rest,bodies:Cow::Borrowed(&[]),scale:1.};
        a.begin(16);b.begin(16);
        for id in [5,9]{let x=a.pose(id,&mesh,&fabric,&rest,&[],&[],1.);let y=b.pose(id,&mesh,&fabric,&rest,&[],&[],1.);assert_eq!(fp(&x),fp(&y));}
        a.assert_neutral_late_state_exact(&b);
        // Unrun transaction returns original owned buffers; no fresh group is created.
        {let _tx=Batch::new(&mut b,vec![input(5),input(19)]).unwrap();}
        a.assert_neutral_late_state_exact(&b);
        assert!(Batch::new(&mut b,vec![input(5),input(5)]).is_none());a.assert_neutral_late_state_exact(&b);
        a.begin(49);b.begin(49);let ids=[5,9,19];let expected:Vec<_>=ids.into_iter().map(|id|(id,fp(&a.pose(id,&mesh,&fabric,&rest,&[],&[],1.)))).collect();
        let tx=Batch::new(&mut b,ids.into_iter().map(input).collect()).unwrap();
        // Independent execution order deliberately reversed; ordered return
        // preserves authored consumer order, not schedule order.
        let mut out:Vec<_>=tx.jobs().iter().rev().map(Job::solve).collect();out.reverse();
        let actual:Vec<_>=tx.commit(out).into_iter().map(|(i,p)|(i,fp(&p))).collect();
        assert_eq!(actual,expected);a.assert_neutral_late_state_exact(&b);
    }
}
