//! Independent, pose-frozen material preparation for optional bounded parallel batching.
//! No simulation, renderer, gestures, mutation of model/anchors/wear, or interaction logic.
use super::{garment_fit::{GarmentFit,PanelEdges,PosedTorso},passive_skirt::Panel,Role};
use glam::{Vec2,Vec3};
use std::collections::{BTreeMap,HashMap};
#[path="garment_job_schedule.rs"]mod schedule;

// The only public path to an inner batch consumes a reservation explicitly
// placed on one outer material job. Ordinary calls always see a budget of 1.
pub(super) fn contact_split_budget()->usize{schedule::reserved_contact_lanes()}
pub(super) fn contact_split_ordered<T:Sync,R:Send,F:Fn(&T)->R+Sync>(jobs:&[T],costs:&[usize],work:&F)->Vec<R>{
    schedule::ordered_reserved_contact(jobs,costs,work)
}
#[cfg(test)]pub(super) fn with_contact_split_budget<R>(n:usize,f:impl FnOnce()->R)->R{schedule::with_reserved_contact_lanes(n,f)}
#[cfg(test)]pub(super) fn contact_outer_schedule_for_test<T:Sync,R:Send,F:Fn(&T)->R+Sync>(
    jobs:&[T],costs:&[usize],reserve:Option<(usize,usize)>,work:&F)->Vec<R>{
    schedule::ordered_with_contact_reservation(jobs,costs,3,1500,reserve,work)
}
fn contact_split_flags()->(bool,bool){
    static FLAGS:std::sync::OnceLock<(bool,bool)>=std::sync::OnceLock::new();
    *FLAGS.get_or_init(||{
        let verify=std::env::var("ANI_VERIFY_CONTACT_SPLIT").as_deref()==Ok("1");
        (verify||crate::ui::perf_enabled("ANI_CONTACT_SPLIT"),verify)
    })
}
pub(super) fn verify_contact_split()->bool{contact_split_flags().1}
fn whole_job_queue_requested()->bool{
    #[cfg(test)]if let Some(v)=QUEUE_OVERRIDE.with(|x|x.get()){return v;}
    static FLAG:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *FLAG.get_or_init(||crate::ui::perf_enabled("ANI_GARMENT_JOB_QUEUE"))
}
fn split_host_cap(workers:usize,auto:bool,logical:usize)->usize{
    // Do not inflate an explicit operator-set worker cap. On the existing
    // automatic 12+logical-core policy only, at most five total lanes are
    // allowed, preserving one physical-core-equivalent for other work.
    if auto&&logical>=12{5}else{workers.min(5)}
}
fn reserved_host_cap(workers:usize)->Option<usize>{
    if workers<2||!contact_split_flags().0{return None;}
    static HOST:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
    let logical=*HOST.get_or_init(||std::thread::available_parallelism().map_or(1,|n|n.get()));
    let auto=matches!(std::env::var("ANI_PARALLEL_GARMENT"),Err(std::env::VarError::NotPresent))||
        std::env::var("ANI_PARALLEL_GARMENT").as_deref()==Ok("auto");
    Some(split_host_cap(workers,auto,logical))
}

/// Single-use permit: the original R44 cold material queue is already eligible
/// at its full five-lane cap. No extra lane or inner reservation is possible.
#[cfg(ani_dx12)]pub(super) struct MixedPermit{count:usize}
pub(super) struct Prepared {
    pub panel:Option<Vec<Vec3>>,
    pub fitted_garment:Option<Vec<Vec3>>,
    pub draped:Option<Vec<Vec3>>,
}
#[derive(Clone,Copy)]
pub(super) struct Task<'a>{
    pub part:usize,
    pub role:Role,
    pub indices:&'a[u32],
    pub points:&'a[Vec3],
}
pub(super) struct Context<'a>{
    pub fit:&'a GarmentFit,
    pub panel_edges:&'a HashMap<usize,PanelEdges>,
    pub passive_panels:&'a BTreeMap<usize,Panel>,
    pub torso:Option<&'a PosedTorso>,
    pub fit_upper:bool,
    pub fit_lower:bool,
    pub has_hip_tris:bool,
    pub passive:Option<(Vec3,Vec2)>,
    pub scale:f32,
}
impl Context<'_>{
    fn fit_enabled(&self,role:Role)->bool{match role{Role::Skirt|Role::Stockings=>self.fit_lower,_=>self.fit_upper}}
    fn panel_enabled(&self,role:Role)->bool{if role==Role::Skirt{self.fit_lower}else{self.fit_upper}}
    fn skin_guard(&self,role:Role,indices:&[u32])->bool{
        role==Role::Skirt&&self.fit_lower&&self.torso.is_some()&&self.has_hip_tris&&GarmentFit::wants_skirt_skin_guard(indices)
    }
    pub(super) fn cold_generation(&self)->bool{self.torso.is_some_and(|t|self.fit.cold_torso_generation(t))}
    pub(super) fn nearest_heavy(&self,part:usize,role:Role)->bool{
        self.torso.is_some()&&!(role==Role::Skirt&&self.fit_lower)&&self.fit_enabled(role)
            &&self.fit.nearest_fit_count(part)>=128
    }
    pub(super) fn estimate_cost(&self,part:usize,role:Role,indices:&[u32],tuned:bool)->usize{
        let panel=self.panel_edges.get(&part).filter(|_|self.panel_enabled(role));
        let fitting=if role==Role::Skirt&&self.fit_lower{self.skin_guard(role,indices)||self.fit.has_shell_guard(part)}
            else{self.torso.is_some()&&self.fit_enabled(role)&&self.fit.has_part(part)};
        if panel.is_none()&&!fitting{return 0;}
        if !tuned{return indices.len()/3;}
        // Only a ranking heuristic. Contacts that query a posed torso are more
        // expensive than a known bind triangle or an edge of a panel.
        let panel_cost=panel.map_or(0,PanelEdges::work_hint);
        let fitting_cost=if !fitting{0}else if role==Role::Skirt&&self.fit_lower{
            let hip=if self.skin_guard(role,indices){(indices.len()/3).saturating_mul(6)}else{0};
            hip.saturating_add(self.fit.shell_work_hint(part))
        }else{self.fit.fit_work_hint(part)};
        panel_cost.saturating_add(fitting_cost)
    }
    pub(super) fn prepare(&self,t:&Task<'_>)->Prepared{
        let panel=self.panel_edges.get(&t.part).filter(|_|self.panel_enabled(t.role)).and_then(|e|e.fit(t.points));
        let fabric_points=panel.as_deref().unwrap_or(t.points);
        let fitted_garment=if t.role==Role::Skirt&&self.fit_lower {
            let run_skin=self.skin_guard(t.role,t.indices);
            let run_shell=self.fit.has_shell_guard(t.part);
            if run_skin||run_shell{
                let mut pts=fabric_points.to_vec();let mut changed=false;
                if run_skin{if let Some(tp)=self.torso{self.fit.apply_skirt_skin_guard(tp,&mut pts,t.indices,0.0025*self.scale);changed=pts.as_slice()!=fabric_points;}}
                let shell_changed=run_shell&&self.fit.apply_shell_guard(t.part,&mut pts);
                (shell_changed||changed).then_some(pts)
            }else{None}
        }else{self.torso.filter(|_|self.fit_enabled(t.role)).and_then(|tp|self.fit.apply(t.part,tp,fabric_points))};
        let fitted_points=fitted_garment.as_deref().unwrap_or(fabric_points);
        let draped=self.passive.and_then(|(hips,flow)|self.passive_panels.get(&t.part)?.apply(fitted_points,hips,flow,self.scale));
        Prepared{panel,fitted_garment,draped}
    }
    #[cfg(ani_dx12)]
    pub(super) fn mixed_permit(&self,plan:&[(usize,bool,usize,usize)],workers:usize,try_hot:bool)->Option<MixedPermit>{
        if workers!=5||plan.len()<=5||try_hot||!whole_job_queue_requested()
            ||plan.iter().enumerate().any(|(i,p)|p.1||p.2<1500||plan[..i].iter().any(|q|q.0==p.0))
            ||!self.torso.is_some_and(|t|self.fit.whole_job_queue_cold(t)){return None;}
        Some(MixedPermit{count:plan.len()})
    }
    /// Existing R44 whole-job queue, not a second pool. Material indices and
    /// order, five active lane maximum and its (zero spare) inner reservation
    /// are preserved. Additional independent jobs have no shared fit state.
    #[cfg(ani_dx12)]
    pub(super) fn batch_mixed<G:Sync,R:Send,F:Fn(&G)->R+Sync>(&self,tasks:&[Task<'_>],costs:&[usize],permit:MixedPermit,
        independent:&[G],independent_costs:&[usize],work:&F)->(Vec<Prepared>,Vec<R>){
        assert_eq!(tasks.len(),permit.count);assert_eq!(costs.len(),tasks.len());assert_eq!(independent.len(),independent_costs.len());
        assert!(tasks.len()>5&&!independent.is_empty()&&costs.iter().all(|&c|c>=1500));
        #[cfg(test)] BATCHES.with(|n|n.set(n.get()+1));
        enum Job<'t,'p,'g,G>{Material(&'t Task<'p>),Independent(&'g G)}
        enum Output<R>{Material(Prepared),Independent(R)}
        let jobs=tasks.iter().map(Job::Material).chain(independent.iter().map(Job::Independent)).collect::<Vec<_>>();
        // Heuristic ranking only. Keep at least the three largest original
        // material jobs ahead of any group; no work/cadence/quality reduction.
        let mut rank=costs.to_vec();rank.sort_unstable_by(|a,b|b.cmp(a));let ceiling=rank[2];
        let joined=costs.iter().copied().chain(independent_costs.iter().map(|&c|c.max(1).min(ceiling))).collect::<Vec<_>>();
        let solve=|j:&Job<'_, '_, '_, G>|match j{Job::Material(t)=>Output::Material(self.prepare(t)),Job::Independent(g)=>Output::Independent(work(g))};
        // R44 reservation cap <=5 and original n==5, hence no inner lane
        // would be granted. Use same queue once with precisely that n.
        #[cfg(test)]let reduced=MIXED_SPAWN_LIMIT.with(|x|x.get());
        #[cfg(test)]let results=if let Some(limit)=reduced{schedule::mixed_queue_reduced_for_test(&jobs,&joined,limit,&solve)}else{
            schedule::ordered_material(&jobs,&joined,5,1500,None,true,&solve)};
        #[cfg(not(test))]let results=schedule::ordered_material(&jobs,&joined,5,1500,None,true,&solve);
        let mut fitted=Vec::with_capacity(tasks.len());let mut done=Vec::with_capacity(independent.len());
        for (i,r) in results.into_iter().enumerate(){match r{
            Output::Material(p)=>{assert!(i<tasks.len());fitted.push(p);},
            Output::Independent(p)=>{assert!(i>=tasks.len());done.push(p);},
        }}
        assert_eq!(fitted.len(),tasks.len());assert_eq!(done.len(),independent.len());(fitted,done)
    }
    pub(super) fn batch(&self,tasks:&[Task<'_>],costs:&[usize],workers:usize,try_hot:bool)->Vec<Prepared>{
        #[cfg(test)] BATCHES.with(|n|n.set(n.get()+1));
        // Cache probes only use actual fit inputs; never guess a panel or special
        // hip/shell correction. Reuse an exact hit directly, and schedule only
        // remaining cold jobs. With zero/one cold heavy job the caller is faster.
        if try_hot {
            if let Some(torso)=self.torso {
                let mut prepared=(0..tasks.len()).map(|_|None).collect::<Vec<Option<Prepared>>>();
                let mut cold=Vec::new();
                for (i,t) in tasks.iter().enumerate(){
                    let eligible=!(self.panel_enabled(t.role)&&self.panel_edges.contains_key(&t.part))
                        && !(t.role==Role::Skirt&&self.fit_lower)&&self.fit_enabled(t.role)&&self.fit.has_part(t.part);
                    if eligible {
                        if let Some(mut fits)=self.fit.cached_batch_exact(torso,std::iter::once((t.part,t.points))){
                            let fitted_garment=fits.pop().expect("one cached input");
                            let fitted_points=fitted_garment.as_deref().unwrap_or(t.points);
                            let draped=self.passive.and_then(|(hips,flow)|self.passive_panels.get(&t.part)?.apply(fitted_points,hips,flow,self.scale));
                            prepared[i]=Some(Prepared{panel:None,fitted_garment,draped});continue;
                        }
                    }
                    cold.push(i);
                }
                if cold.len()<tasks.len(){
                    #[cfg(test)] HOT_BATCHES.with(|n|n.set(n.get()+1));
                    if std::env::var_os("ANI_GARMENT_PHASES").is_some(){eprintln!("ANI_GARMENT_HOT_GATE exact cached parts={}, cold parts={}",tasks.len()-cold.len(),cold.len());}
                    let cold_costs=cold.iter().map(|&i|costs[i]).collect::<Vec<_>>();
                    let results=schedule::ordered(&cold,&cold_costs,workers,1500,&|&i|self.prepare(&tasks[i]));
                    for (i,result) in cold.into_iter().zip(results){prepared[i]=Some(result);}
                    return prepared.into_iter().map(Option::unwrap).collect();
                }
            }
        }
        let reservation=reserved_host_cap(workers).and_then(|cap|{
            // Only a genuinely large, already eligible pure nearest-query job
            // may consume the unused lane budget. A cache hit or small actual
            // query subset simply never enters the split branch.
            tasks.iter().enumerate().filter(|(i,t)|costs[*i]>=1500&&
                self.nearest_heavy(t.part,t.role)&&self.fit.nearest_fit_count(t.part)>=2048)
                .max_by_key(|(i,t)|(self.fit.nearest_fit_count(t.part),std::cmp::Reverse(*i)))
                .map(|(i,_)|(i,cap))
        });
        let queue_requested=whole_job_queue_requested();
        // All tasks read frozen inputs and each writes its own material result.
        // Exclude the hot path, optional order-sensitive memo states and any
        // duplicate material identity before requesting generic queueing.
        let queue=queue_requested&&!try_hot&&self.torso.is_some_and(|t|self.fit.whole_job_queue_cold(t))
            &&tasks.iter().enumerate().all(|(i,t)|tasks[..i].iter().all(|p|p.part!=t.part));
        if queue_requested&&schedule::queue_trace(){eprintln!("ANI_GARMENT_JOB_QUEUE event=eligibility jobs={} workers={workers} eligible={queue}",tasks.len());}
        schedule::ordered_material(tasks,costs,workers,1500,reservation,queue,&|t|self.prepare(t))
    }
}
#[cfg(test)]thread_local!{
    static OVERRIDE:std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};
    static BATCHES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static HOT_BATCHES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static QUEUE_OVERRIDE:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};
    #[cfg(ani_dx12)]static MIXED_SPAWN_LIMIT:std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};
}
#[cfg(all(test,ani_dx12))]pub(super) fn with_mixed_spawn_limit<R>(limit:Option<usize>,f:impl FnOnce()->R)->R{
    struct Reset(Option<usize>);impl Drop for Reset{fn drop(&mut self){MIXED_SPAWN_LIMIT.with(|x|x.set(self.0));}}
    let _reset=Reset(MIXED_SPAWN_LIMIT.with(|x|x.replace(limit)));f()
}
#[cfg(test)]pub(super) fn with_budget<R>(n:usize,f:impl FnOnce()->R)->R{
    struct Reset(Option<usize>);impl Drop for Reset{fn drop(&mut self){OVERRIDE.with(|x|x.set(self.0));}}
    let old=OVERRIDE.with(|x|x.replace(Some(n)));let _reset=Reset(old);f()
}
#[cfg(test)]pub(super) fn batch_count()->usize{BATCHES.with(|n|n.get())}
#[cfg(test)]pub(super) fn hot_batch_count()->usize{HOT_BATCHES.with(|n|n.get())}
#[cfg(test)]pub(super) fn take_lanes()->usize{schedule::take_lanes()}
#[cfg(test)]pub(super) fn take_queue_batches()->usize{schedule::take_queue_batches()}
#[cfg(test)]pub(super) fn with_queue<R>(enabled:bool,f:impl FnOnce()->R)->R{
    struct Reset(Option<bool>);impl Drop for Reset{fn drop(&mut self){QUEUE_OVERRIDE.with(|x|x.set(self.0));}}
    let old=QUEUE_OVERRIDE.with(|x|x.replace(Some(enabled)));let _reset=Reset(old);f()
}

pub(super) fn hot_gate()->bool{std::env::var("ANI_GARMENT_HOT_GATE").as_deref()==Ok("1")}

// Plan entries: part id, uses immutable dynamic group, cost estimate, source vertex rows.
// Keep old cap/ranking for stable comparison when heuristic is off.
pub(super) fn select_candidates(mut candidates:Vec<(usize,bool,usize,usize)>,workers:usize,tuned:bool)->Vec<(usize,bool,usize,usize)>{
    candidates.retain(|c|c.2>=1500);
    candidates.sort_unstable_by_key(|&(i,_,cost,_)|(std::cmp::Reverse(cost),i));
    let limit=if tuned{workers.saturating_mul(3).clamp(6,15)}else{6};
    let mut plan=Vec::new();let mut rows=0usize;
    for c in candidates {if plan.len()>=limit {break;}if rows.saturating_add(c.3)>800_000{continue;}rows+=c.3;plan.push(c);}
    plan
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct Policy {pub workers:usize,pub tuned:bool,pub may_adapt:bool}
fn resolve_policy(request:Option<&str>,hint:Option<bool>,logical:usize)->Policy{
    let (requested,auto)=match request{None|Some("auto")=>(3,true),Some("1"|"3")=>(3,false),Some("2")=>(2,false),Some("4")=>(4,false),Some("5")=>(5,false),_=>(0,false)};
    if requested==0{return Policy{workers:0,tuned:hint.unwrap_or(false),may_adapt:false};}
    let normal=(logical/2).clamp(1,3);
    // Reserve one physical-core-equivalent for an expanded SMT-host batch.
    let extended=(logical/2).saturating_sub(1).clamp(1,5);
    let workers=requested.min(if requested>3{extended}else{normal});
    Policy{workers,tuned:hint.unwrap_or(false),may_adapt:auto&&hint!=Some(false)&&logical>=12&&extended>=5&&workers>=3}
}
pub(super) fn policy()->Policy{
    let hint=std::env::var_os("ANI_GARMENT_COST_HINT").map(|v|v==std::ffi::OsStr::new("1"));
    #[cfg(test)]if let Some(n)=OVERRIDE.with(|x|x.get()){return Policy{workers:n,tuned:hint.unwrap_or(false),may_adapt:false};}
    let request=std::env::var_os("ANI_PARALLEL_GARMENT");
    let request=request.as_deref().map(|s|s.to_str().unwrap_or(""));
    static HOST:std::sync::OnceLock<usize>=std::sync::OnceLock::new();
    resolve_policy(request,hint,*HOST.get_or_init(||std::thread::available_parallelism().map_or(1,|n|n.get())))
}
#[cfg(test)]thread_local!{
    static POLICY_MAX:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static POLICY_PROMOTIONS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
#[cfg(test)]pub(super) fn take_policy_trace()->(usize,usize){(POLICY_MAX.with(|x|x.replace(0)),POLICY_PROMOTIONS.with(|x|x.replace(0)))}
pub(super) fn note_policy(workers:usize,tuned:bool,promoted:bool,heavy:usize,cold_probe:bool,selected:usize){
    #[cfg(test)]{POLICY_MAX.with(|x|x.set(x.get().max(workers)));if promoted{POLICY_PROMOTIONS.with(|x|x.set(x.get()+1));}}
    if std::env::var_os("ANI_GARMENT_PHASES").is_some(){eprintln!("ANI_GARMENT_AUTO workers={workers} tuned={tuned} promoted={promoted} cold_probe={cold_probe} nearest_heavy={heavy} selected={selected}");}
}

#[cfg(test)]mod tests{
    use super::*;
    fn same(a:&Option<Vec<Vec3>>,b:&Option<Vec<Vec3>>){match(a,b){
        (None,None)=>{},(Some(a),Some(b))=>{assert_eq!(a.len(),b.len());for(x,y)in a.iter().zip(b){assert_eq!(x.to_array().map(f32::to_bits),y.to_array().map(f32::to_bits));}},
        _=>panic!("optional output changed"),}}
    #[test]fn contact_split_host_cap_respects_explicit_workers_and_physical_reserve(){
        assert_eq!(split_host_cap(3,true,12),5);
        assert_eq!(split_host_cap(3,true,10),3);
        assert_eq!(split_host_cap(3,false,12),3);
        assert_eq!(split_host_cap(2,false,12),2);
        assert_eq!(split_host_cap(5,true,12),5);
    }
    #[test]fn explicit_worker_and_hint_overrides_never_get_auto_escalation(){
        assert_eq!(resolve_policy(None,None,12),Policy{workers:3,tuned:false,may_adapt:true});
        assert_eq!(resolve_policy(Some("auto"),Some(true),12),Policy{workers:3,tuned:true,may_adapt:true});
        assert_eq!(resolve_policy(None,Some(false),12),Policy{workers:3,tuned:false,may_adapt:false});
        assert!(!resolve_policy(None,None,10).may_adapt);
        for (v,w) in [("0",0),("1",3),("2",2),("3",3),("4",4),("5",5),("bogus",0)]{
            assert_eq!(resolve_policy(Some(v),Some(true),12),Policy{workers:w,tuned:true,may_adapt:false});
        }
        assert_eq!(resolve_policy(Some("5"),None,8).workers,3);
    }
    #[test]fn selection_is_ranked_and_bounded_by_rows_and_workers(){
        let jobs=(0..20).map(|i|(i,false,4000,100_000)).collect::<Vec<_>>();
        let old=select_candidates(jobs.clone(),5,false);assert_eq!(old.len(),6);
        let new=select_candidates(jobs,5,true);assert_eq!(new.len(),8);assert_eq!(new.iter().map(|x|x.3).sum::<usize>(),800_000);
        assert_eq!(new.iter().map(|x|x.0).collect::<Vec<_>>(),(0..8).collect::<Vec<_>>());
        let jobs=(0..20).map(|i|(i,false,2000+i,1_000)).collect::<Vec<_>>();
        let new=select_candidates(jobs,4,true);assert_eq!(new.len(),12);assert_eq!(new[0].0,19);assert_eq!(new[11].0,8);
        assert!(select_candidates(vec![(0,false,1499,100)],5,true).is_empty());
    }
    #[test]fn pure_panel_jobs_preserve_optional_vectors(){
        let fit=GarmentFit::default();let rest=[Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::ONE];let ids=[0,1,2,1,2,3];
        let mut edges=HashMap::new();for i in [3,7]{edges.insert(i,PanelEdges::bind(&rest,&ids,&[1.;4],1.).unwrap());}
        let passive=BTreeMap::new();let context=Context{fit:&fit,panel_edges:&edges,passive_panels:&passive,torso:None,fit_upper:true,fit_lower:true,has_hip_tris:false,passive:None,scale:1.};
        let stretched=[Vec3::ZERO,Vec3::X*2.,Vec3::Y,Vec3::ONE];let tasks=[Task{part:3,role:Role::Garment,indices:&ids,points:&stretched},Task{part:7,role:Role::Garment,indices:&ids,points:&rest}];
        let serial=tasks.iter().map(|t|context.prepare(t)).collect::<Vec<_>>();let parallel=context.batch(&tasks,&[2000,2000],3,false);
        assert!(serial[0].panel.is_some());assert!(serial[1].panel.is_none());
        for(a,b)in serial.iter().zip(&parallel){same(&a.panel,&b.panel);same(&a.fitted_garment,&b.fitted_garment);same(&a.draped,&b.draped);}
    }
}
