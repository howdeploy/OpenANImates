//! Deterministic bounded independent job dispatch. No global pool or nested workers.
use std::cmp::Reverse;

thread_local!{static RESERVED_CONTACT_LANES:std::cell::Cell<usize>=const{std::cell::Cell::new(1)};}
pub(crate) fn reserved_contact_lanes()->usize{RESERVED_CONTACT_LANES.with(|n|n.get())}
pub(crate) fn with_reserved_contact_lanes<R>(n:usize,f:impl FnOnce()->R)->R{
    struct Reset(usize);
    impl Drop for Reset {fn drop(&mut self){RESERVED_CONTACT_LANES.with(|n|n.set(self.0));}}
    let old=RESERVED_CONTACT_LANES.with(|v|v.replace(n.clamp(1,3)));let _reset=Reset(old);f()
}
pub(crate) fn ordered<T:Sync,R:Send,F:Fn(&T)->R+Sync>(jobs:&[T],costs:&[usize],max_total:usize,heavy:usize,work:&F)->Vec<R>{
    ordered_with_contact_reservation(jobs,costs,max_total,heavy,None,work)
}
/// Only one selected outer job may receive the unused global host lane budget.
/// n outer callers/workers plus at most min(2,cap-n) inner workers is <= cap;
/// failed spawns use the already-existing inline fallback.
pub(crate) fn ordered_with_contact_reservation<T:Sync,R:Send,F:Fn(&T)->R+Sync>(
    jobs:&[T],costs:&[usize],max_total:usize,heavy:usize,reserve:Option<(usize,usize)>,work:&F)->Vec<R>{
    ordered_policy(jobs,costs,max_total,heavy,reserve,false,work)
}
// Only the independently certified cold outer material path can request this
// queue. The original hot/inner/generic ordered callers remain static.
pub(crate) fn ordered_material<T:Sync,R:Send,F:Fn(&T)->R+Sync>(
    jobs:&[T],costs:&[usize],max_total:usize,heavy:usize,reserve:Option<(usize,usize)>,queue:bool,work:&F)->Vec<R>{
    ordered_policy(jobs,costs,max_total,heavy,reserve,queue,work)
}
#[cfg(all(test,ani_dx12))]
pub(crate) fn mixed_queue_reduced_for_test<T:Sync,R:Send,F:Fn(&T)->R+Sync>(jobs:&[T],costs:&[usize],spawn_limit:usize,work:&F)->Vec<R>{
    // Same exact R44 ranked queue/drain path, just force reduced spawn budget.
    assert_eq!(jobs.len(),costs.len());assert!(jobs.len()>5&&costs.iter().filter(|&&c|c>=1500).count()>=5);
    let mut ranked=(0..jobs.len()).collect::<Vec<_>>();ranked.sort_unstable_by_key(|&i|(Reverse(costs[i]),i));record_queue();
    ranked_queue(&ranked,5,spawn_limit.min(4),&|i|work(&jobs[i]))
}
pub(crate) fn queue_trace()->bool{
    static TRACE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *TRACE.get_or_init(||std::env::var("ANI_GARMENT_JOB_QUEUE_TRACE").as_deref()==Ok("1"))
}
fn ordered_policy<T:Sync,R:Send,F:Fn(&T)->R+Sync>(
    jobs:&[T],costs:&[usize],max_total:usize,heavy:usize,reserve:Option<(usize,usize)>,queue:bool,work:&F)->Vec<R>{
    assert_eq!(jobs.len(),costs.len());
    let heavy_jobs=costs.iter().filter(|&&c|c>=heavy).count();
    let n=max_total.clamp(1,5).min(jobs.len()).min(heavy_jobs.max(1));
    let reservation=reserve.filter(|&(i,_)|i<jobs.len()).and_then(|(i,cap)|{
        let spare=cap.min(5).saturating_sub(n).min(2);
        (spare>0).then_some((i,1+spare))
    });
    let job=|i:usize|{
        if let Some((selected,budget))=reservation.filter(|&(selected,_)|selected==i){
            debug_assert_eq!(selected,i);
            with_reserved_contact_lanes(budget,||work(&jobs[i]))
        }else{work(&jobs[i])}
    };
    if n<=1 {#[cfg(test)] record_lanes(1);return (0..jobs.len()).map(job).collect();}
    let mut ranked=(0..jobs.len()).collect::<Vec<_>>();
    ranked.sort_unstable_by_key(|&i|(Reverse(costs[i]),i));
    // Keep the original cap and cost rank, but a freed lane claims the next
    // entire independent material instead of waiting for its static lane.
    // A real nested reservation always uses the legacy scheduler: no inner
    // queue, new workers, split ranges, or changed reservation admission.
    if queue&&reservation.is_none()&&ranked.len()>n{
        #[cfg(test)] record_queue();
        if queue_trace(){eprintln!("ANI_GARMENT_JOB_QUEUE event=dispatch jobs={} cap={n}",ranked.len());}
        return ranked_queue(&ranked,n,n-1,&job);
    }
    if queue&&queue_trace(){eprintln!("ANI_GARMENT_JOB_QUEUE event=static jobs={} cap={n} reserved={}",ranked.len(),reservation.is_some());}
    let mut lanes=(0..n).map(|_|Vec::<usize>::new()).collect::<Vec<_>>();
    let mut loads=vec![0usize;n];
    for i in ranked {let lane=(0..n).min_by_key(|&k|(loads[k],k)).unwrap();lanes[lane].push(i);loads[lane]=loads[lane].saturating_add(costs[i]);}
    let compute=|ids:&[usize]|ids.iter().map(|&i|(i,job(i))).collect::<Vec<_>>();
    std::thread::scope(|scope|{
        let mut handles=vec![]; let mut finished=vec![];
        for lane in &lanes[1..] {
            let compute=&compute;
            match std::thread::Builder::new().spawn_scoped(scope,move||compute(lane)) {
                Ok(handle)=>handles.push(handle),
                // Resource exhaustion must not drop an independent task.
                Err(_)=>finished.extend(compute(lane)),
            }
        }
        #[cfg(test)] record_lanes(handles.len()+1);
        finished.extend(compute(&lanes[0]));
        for h in handles { finished.extend(h.join().unwrap_or_else(|p|std::panic::resume_unwind(p))); }
        let mut output=(0..jobs.len()).map(|_|None).collect::<Vec<_>>();
        for (i,r) in finished{assert!(output[i].is_none());output[i]=Some(r);}
        output.into_iter().map(Option::unwrap).collect()
    })
}

// Scoped workers share one ranked claim cursor, not mutable model results.
// Each claim is unique; all jobs finish before returning original-index output.
// Failed spawns stop adding lanes: caller and already-created workers drain
// the unclaimed suffix, with no replay, duplicate state mutation or nested wait.
// spawn_limit only allows the test to exercise the same reduced-lane path.
fn ranked_queue<R:Send,F:Fn(usize)->R+Sync>(ranked:&[usize],n:usize,spawn_limit:usize,job:&F)->Vec<R>{
    use std::sync::atomic::{AtomicUsize,Ordering};
    let next=AtomicUsize::new(0);
    let compute=||{
        let mut local=Vec::new();
        loop{
            let slot=next.fetch_add(1,Ordering::Relaxed);
            let Some(&i)=ranked.get(slot)else{break};
            local.push((i,job(i)));
        }
        local
    };
    std::thread::scope(|scope|{
        let mut handles=Vec::new();
        for _ in 1..n{
            if handles.len()>=spawn_limit{break;}
            let compute=&compute;
            match std::thread::Builder::new().spawn_scoped(scope,move||compute()){
                Ok(handle)=>handles.push(handle),
                Err(_)=>break,
            }
        }
        #[cfg(test)] record_lanes(handles.len()+1);
        if queue_trace(){eprintln!("ANI_GARMENT_JOB_QUEUE event=lanes actual={} cap={n}",handles.len()+1);}
        let mut finished=compute();
        for h in handles{finished.extend(h.join().unwrap_or_else(|p|std::panic::resume_unwind(p)));}
        let mut output=(0..ranked.len()).map(|_|None).collect::<Vec<_>>();
        for(i,r)in finished{assert!(output[i].is_none());output[i]=Some(r);}
        output.into_iter().map(Option::unwrap).collect()
    })
}

/// Reuse the ordinary bounded worker infrastructure. The reservation is
/// consumed by this call, so neither the caller nor spawned lane can recursively
/// request another contact split. Outer siblings retain their original lanes.
pub(crate) fn ordered_reserved_contact<T:Sync,R:Send,F:Fn(&T)->R+Sync>(
    jobs:&[T],costs:&[usize],work:&F)->Vec<R>{
    let budget=reserved_contact_lanes();
    with_reserved_contact_lanes(1,||ordered(jobs,costs,budget,1,work))
}
#[cfg(test)]thread_local!{
    static MAX_LANES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
    static QUEUE_BATCHES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};
}
#[cfg(test)]fn record_queue(){QUEUE_BATCHES.with(|v|v.set(v.get()+1));}
#[cfg(test)]pub(super) fn take_queue_batches()->usize{QUEUE_BATCHES.with(|v|v.replace(0))}
#[cfg(test)]fn record_lanes(n:usize){MAX_LANES.with(|v|v.set(v.get().max(n)));}
#[cfg(test)]pub(super) fn take_lanes()->usize{MAX_LANES.with(|v|v.replace(0))}

#[cfg(test)]mod tests{
    use super::*;
    use std::sync::atomic::{AtomicUsize,Ordering};
    #[test]fn ranked_material_queue_exact_once_original_order_with_same_cap(){
        let jobs=(0..17).collect::<Vec<_>>();let costs=(0..17).map(|i|(i*7%11+1)*2000).collect::<Vec<_>>();
        let each=jobs.iter().map(|_|AtomicUsize::new(0)).collect::<Vec<_>>();
        let live=AtomicUsize::new(0);let peak=AtomicUsize::new(0);
        let work=|&i:&usize|{
            assert_eq!(reserved_contact_lanes(),1);
            each[i].fetch_add(1,Ordering::SeqCst);
            let n=live.fetch_add(1,Ordering::SeqCst)+1;peak.fetch_max(n,Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_micros((i%5*70+20)as u64));
            let value=(i,((i as f32+0.031)*0.71).sin().to_bits());
            live.fetch_sub(1,Ordering::SeqCst);value
        };
        let expected=ordered(&jobs,&costs,5,1500,&work);
        for e in &each{assert_eq!(e.swap(0,Ordering::SeqCst),1);}
        take_queue_batches();take_lanes();peak.store(0,Ordering::SeqCst);
        assert_eq!(expected,ordered_material(&jobs,&costs,5,1500,None,true,&work));
        assert_eq!(take_queue_batches(),1);assert!(take_lanes()<=5);assert!(peak.load(Ordering::SeqCst)<=5);
        for e in &each{assert_eq!(e.swap(0,Ordering::SeqCst),1);}
        // Force no/partial spawns using the exact same reduced-lane drain
        // path used by a resource-exhausted spawn. No job is lost/replayed.
        let mut rank=(0..jobs.len()).collect::<Vec<_>>();rank.sort_unstable_by_key(|&i|(Reverse(costs[i]),i));
        for limit in [0,1,2]{
            take_lanes();peak.store(0,Ordering::SeqCst);
            assert_eq!(expected,ranked_queue(&rank,5,limit,&|i|work(&jobs[i])));
            assert!(take_lanes()<=limit+1);assert!(peak.load(Ordering::SeqCst)<=limit+1);
            for e in &each{assert_eq!(e.swap(0,Ordering::SeqCst),1);}
        }
        assert_eq!(live.load(Ordering::SeqCst),0);
    }
    #[test]fn shared_material_queue_never_replaces_real_inner_reservation_or_light_path(){
        let jobs=[0,1,2,3,4];let costs=[3000;5];take_queue_batches();
        let observed=ordered_material(&jobs,&costs,3,1500,Some((0,5)),true,&|_|reserved_contact_lanes());
        assert_eq!(observed,vec![3,1,1,1,1]);assert_eq!(take_queue_batches(),0);
        let observed=ordered_material(&jobs,&costs,5,1500,Some((0,5)),true,&|_|reserved_contact_lanes());
        assert_eq!(observed,vec![1;5]);assert_eq!(take_queue_batches(),0); // equal jobs and lanes
        let current=std::thread::current().id();
        let observed=ordered_material(&jobs,&[1;5],5,1500,None,true,&|_|std::thread::current().id());
        assert!(observed.iter().all(|&id|id==current));assert_eq!(take_queue_batches(),0);
    }
    #[test]fn ordered_geometry_math_and_metadata_are_identical_across_worker_counts(){
        let jobs=(0..17).map(|id|(id as u32,[id as f32*0.1,0.2,-0.5])).collect::<Vec<_>>();
        let costs=(0..jobs.len()).map(|i|(i*7%11+1)*100).collect::<Vec<_>>();
        let f=|(id,p):&(u32,[f32;3])|{(*id,p.map(|x|((x+0.031)*0.71).sin().to_bits()))};
        let expected=ordered(&jobs,&costs,1,100,&f);
        for workers in [2,3,4,5]{assert_eq!(expected,ordered(&jobs,&costs,workers,100,&f));}
    }
    #[test]fn single_contact_reservation_never_oversubscribes_global_cap_and_resets(){
        let jobs=[0,1,2];let costs=[3000,2000,2000];
        let live=AtomicUsize::new(0);let peak=AtomicUsize::new(0);
        let work=|_:usize|{
            assert_eq!(reserved_contact_lanes(),1);
            let n=live.fetch_add(1,Ordering::SeqCst)+1;peak.fetch_max(n,Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(2));
            live.fetch_sub(1,Ordering::SeqCst);
        };
        let observed=ordered_with_contact_reservation(&jobs,&costs,3,1500,Some((0,5)),&|&i|{
            let budget=reserved_contact_lanes();
            if i==0{
                assert_eq!(budget,3);
                let inner=[0,1,2];let out=ordered_reserved_contact(&inner,&[100;3],&|&j|{work(j);j});
                assert_eq!(out,inner);assert_eq!(reserved_contact_lanes(),3);
            }else{assert_eq!(budget,1);work(i);}
            budget
        });
        assert_eq!(observed,vec![3,1,1]);
        assert!(peak.load(Ordering::SeqCst)<=5);assert_eq!(live.load(Ordering::SeqCst),0);
        assert_eq!(reserved_contact_lanes(),1);
        let observed=ordered_with_contact_reservation(&jobs,&costs,3,1500,Some((0,3)),&|_|reserved_contact_lanes());
        assert_eq!(observed,vec![1,1,1]);
        let observed=ordered_with_contact_reservation(&[0,1,2,3,4],&[2000;5],5,1500,Some((0,5)),&|_|reserved_contact_lanes());
        assert_eq!(observed,vec![1;5]);
    }
    #[test]fn fewer_heavy_jobs_never_spawn_extra_workers_and_hot_jobs_are_serial(){
        let jobs=[0,1,2,3,4,5];take_lanes();
        assert_eq!(ordered(&jobs,&[4000,4000,0,0,0,0],5,1500,&|&i|i),jobs);
        assert!(take_lanes()<=2);
        assert_eq!(ordered(&jobs,&[0;6],5,1500,&|&i|i),jobs);assert_eq!(take_lanes(),1);
    }
    #[test]fn only_caller_for_light_tasks_and_parallel_budget_is_bounded(){
        let jobs=[0,1,2,3,4,5];let current=std::thread::current().id();
        let ids=ordered(&jobs,&[1;6],3,100,&|_|std::thread::current().id());assert!(ids.iter().all(|id|*id==current));
        let live=AtomicUsize::new(0);let peak=AtomicUsize::new(0);let total=AtomicUsize::new(0);
        let result=ordered(&jobs,&[100;6],64,10,&|&i|{let n=live.fetch_add(1,Ordering::SeqCst)+1;peak.fetch_max(n,Ordering::SeqCst);std::thread::sleep(std::time::Duration::from_millis(1));total.fetch_add(1,Ordering::SeqCst);live.fetch_sub(1,Ordering::SeqCst);i});
        assert_eq!(result,jobs);assert_eq!(total.load(Ordering::SeqCst),6);assert_eq!(live.load(Ordering::SeqCst),0);assert!(peak.load(Ordering::SeqCst)<=5);assert!(take_lanes()<=5);
    }
}