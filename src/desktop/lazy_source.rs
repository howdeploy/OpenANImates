//! Certified, current-frame source rows for warm DX12 geometry. The original
//! classification is deferred as work, not approximated or omitted.
//! All regular CPU consumers obtain the same full rows on first demand.
use super::{Face,Model};
use super::super::{rig::source_classify::{self,Context},wardrobe::Role};
use crate::{Companion,Target};
use eframe::egui::Color32;
use glam::{Quat,Vec3};
use std::{collections::HashMap,sync::{Arc,OnceLock,Mutex}};

pub(crate) const COPY_LIMIT:usize=256*1024;
// R36 observed current complete referenced snapshots max1,144,152B;
// gather p95 .105ms, so a separate bounded 1.25MiB point budget is sound.
// It must NEVER raise the original whole-local copy cap.
pub(crate) const REFERENCED_COPY_LIMIT:usize=5*1024*1024/4;
// Static triangle remaps are optional and bounded per immutable owner.
const REMAP_LIMIT:usize=5*1024*1024;
use super::super::gpu_skin::Section;
#[cfg(test)]
thread_local!{
    static SLOT_TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};
    static ADAPTIVE_TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};
    static STAGE_TEST:std::cell::Cell<Option<u8>>=const{std::cell::Cell::new(None)};
}
#[cfg(test)]
pub(crate) fn test_referenced(value:Option<bool>){SLOT_TEST.with(|v|v.set(value));}
pub(crate) fn referenced_enabled()->bool{
    #[cfg(test)]
    if let Some(v)=SLOT_TEST.with(|v|v.get()){return v;}
    static ENABLE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ENABLE.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_SOURCE_REFERENCED_SLOTS"))
}
#[cfg(test)]
pub(crate) fn test_adaptive(value:Option<bool>){ADAPTIVE_TEST.with(|v|v.set(value));}
#[cfg(test)]
pub(crate) fn test_geometry_stage(value:Option<u8>){STAGE_TEST.with(|v|v.set(value));}
pub(crate) fn adaptive_enabled()->bool{
    #[cfg(test)]
    if let Some(v)=ADAPTIVE_TEST.with(|v|v.get()){return v;}
    static ENABLE:OnceLock<bool>=OnceLock::new();
    *ENABLE.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_SOURCE_ADAPTIVE"))
}
fn geometry_stage()->u8{
    #[cfg(test)]
    if let Some(v)=STAGE_TEST.with(|v|v.get()){return v.min(3);}
    static STAGE:OnceLock<u8>=OnceLock::new();
    *STAGE.get_or_init(||crate::ui::perf_level(std::env::var("ANI_LAZY_SOURCE_GEOMETRY_STAGE"), 3))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum CopyMode{Disabled,Full,Referenced}
// Prefer the existing contiguous full copy WHEN it fits the original cap.
// A complete retained run has the same part/start and immutable point count.
// Only the referenced extension may use its separate larger slot budget.
// The two cost functions are lazy so the affordable legacy path never scans
// slot sizes, and the historical modes retain their one-scan behavior.
pub(crate) fn choose_copy_mode(request:bool,referenced:bool,adaptive:bool,
    full:impl FnOnce()->Option<usize>,slots:impl FnOnce()->Option<usize>)->CopyMode{
    if !request{return CopyMode::Disabled}
    if !referenced || adaptive{
        match full(){
            Some(n) if n<=COPY_LIMIT=>return CopyMode::Full,
            _ if !referenced=>return CopyMode::Disabled,
            _=>{},
        }
    }
    if slots().is_some_and(|n|n<=REFERENCED_COPY_LIMIT){CopyMode::Referenced}else{CopyMode::Disabled}
}
// Separate ledge-only experiment. Requires the existing DX12 lazy source
// request and all its current-frame topology/metadata/permission checks.
#[cfg(test)]
thread_local!{static SEAT_TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
#[cfg(test)]
pub(crate) fn test_seated(value:Option<bool>){SEAT_TEST.with(|v|v.set(value));}
pub(crate) fn seated_enabled()->bool{
    #[cfg(test)]
    if let Some(v)=SEAT_TEST.with(|v|v.get()){return v;}
    static ENABLE:OnceLock<bool>=OnceLock::new();
    *ENABLE.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_SEATED_SOURCE"))
}
// Independently opt in to the old, cheap full-copy route for a genuine
// R38 seat request, never changing the backing for standing/intermediate poses.
#[cfg(test)]
thread_local!{static FULL_SEAT_TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
#[cfg(test)]
pub(crate) fn test_full_seated(value:Option<bool>){FULL_SEAT_TEST.with(|v|v.set(value));}
pub(crate) fn seated_full_only()->bool{
    #[cfg(test)]
    if let Some(v)=FULL_SEAT_TEST.with(|v|v.get()){return v;}
    static ENABLE:OnceLock<bool>=OnceLock::new();
    *ENABLE.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_SEATED_FULL_ONLY"))
}
pub(crate) fn select_referenced(referenced:bool,seated_lazy:bool,full_only:bool)->bool{
    referenced && !(seated_lazy && full_only)
}
pub(crate) fn copy_cap(referenced:bool)->usize{
    if referenced{REFERENCED_COPY_LIMIT}else{COPY_LIMIT}
}
// Exact previous retained-run cost, including duplicate local accessors in
// separate unindexed parts. This is only an early denial; current append
// independently checks the selected cap against the actual posed slice.
pub(crate) fn copy_cost(counts:impl IntoIterator<Item=Option<usize>>)->Option<usize>{
    counts.into_iter().try_fold(0usize,|sum,n|sum.checked_add(n?.checked_mul(std::mem::size_of::<Vec3>())?))
}
pub(crate) fn seated_trace()->bool{
    static TRACE:OnceLock<bool>=OnceLock::new();
    *TRACE.get_or_init(||std::env::var("ANI_LAZY_SEAT_TRACE").as_deref()==Ok("1"))
}
fn verify_seated()->bool{
    #[cfg(test)]
    if SEAT_TEST.with(|v|v.get())==Some(true){return true;}
    static VERIFY:OnceLock<bool>=OnceLock::new();
    *VERIFY.get_or_init(||std::env::var("ANI_VERIFY_LAZY_SEAT").as_deref()==Ok("1"))
}
fn within_budget(copied:usize,points:usize,cap:usize)->Option<usize>{
    let bytes=points.checked_mul(std::mem::size_of::<Vec3>())?;
    (copied.checked_add(bytes)?<=cap).then_some(bytes)
}
// Once per immutable owner/section, not per pose. A retained run's
// original triangle IDs and exact slot inverse must agree, no split,
// missing vertex or source reassignment is accepted.
fn valid_slot_certificate(section:&Section,points_len:usize,indices:&[u32])->bool{
    section.slot.len()==points_len && !section.vertices.is_empty()
        && section.vertices.iter().enumerate().all(|(slot,&id)|
            section.slot.get(id).is_some_and(|&v|v as usize==slot))
        && indices.iter().all(|&id|section.slot.get(id as usize).is_some_and(|&slot|
            section.vertices.get(slot as usize)==Some(&(id as usize))))
}
// Membership/inverse alone would not preserve ties. The first occurrence
// of every referenced ID must be exactly the order of the stored Section;
// no additional or unreferenced position is accepted. Immutable owner and
// section Arc identity are checked once, with the original authored indices.
fn valid_support_order(section:&Section,points_len:usize,indices:&[u32])->bool{
    if section.slot.len()!=points_len || section.vertices.is_empty() || indices.len()%3!=0{return false}
    let mut next=0usize;
    for &id in indices{
        let i=id as usize;
        let Some(&slot)=section.slot.get(i) else{return false};
        let slot=slot as usize;
        if section.vertices.get(slot)!=Some(&i){return false}
        if slot==next{next+=1;}else if slot>next{return false}
    }
    next==section.vertices.len()
}
// Exact original support predicate. After a successful visit the low.y only
// decreases (the geometric predicate excludes NaN); a repeated ID is either
// always geometrically rejected or cannot lower the already-seen height.
// Hence first-use iteration preserves the complete Vec3, not just its y.
fn support_reduce(mut low:Option<Vec3>,vertices:impl Iterator<Item=Vec3>,
    center:Vec3,length:f32,front:Vec3,lying:bool)->Option<Vec3>{
    for p in vertices{
        if p.y>=low.map_or(center.y,|old|old.y){continue;}
        let d=p-center;
        if d.length_squared()<=(0.29*length).powi(2) && (lying || d.dot(front)<=0.08*length){
            low=Some(p);
        }
    }
    low
}
pub(crate) fn reduce_seated_support(low:Option<Vec3>,points:&[Vec3],indices:&[u32],
    section:&Section,center:Vec3,length:f32,front:Vec3,lying:bool)->Option<Vec3>{
    let reduced=support_reduce(low,section.vertices.iter().map(|&id|points[id]),center,length,front,lying);
    if verify_seated(){
        let legacy=support_reduce(low,indices.iter().map(|&id|points[id as usize]),center,length,front,lying);
        let bits=|p:Vec3|p.to_array().map(f32::to_bits);
        assert_eq!(legacy.map(bits),reduced.map(bits),"exact ledge support first-use order violated");
    }
    reduced
}
#[cfg(test)]
thread_local!{static TEST:std::cell::Cell<Option<bool>>=const{std::cell::Cell::new(None)};}
#[cfg(test)]
pub(crate) fn test_enable(value:Option<bool>){TEST.with(|v|v.set(value));}
pub(crate) fn enabled()->bool{
    #[cfg(test)]
    if let Some(v)=TEST.with(|v|v.get()){return v;}
    static ENABLE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ENABLE.get_or_init(||crate::ui::perf_enabled("ANI_LAZY_SOURCE_FACES"))
}
fn trace(event:&str){
    static TRACE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *TRACE.get_or_init(||std::env::var("ANI_LAZY_SOURCE_TRACE").as_deref()==Ok("1")){
        eprintln!("ANI_LAZY_SOURCE event={event}");
    }
}
#[derive(Clone,Copy)]
struct Permissions{
    limb:bool,
    hem:[bool;24],
    stocking:bool,
}
impl Permissions{
    fn new(state:&Companion)->Self{
        Self{limb:!state.on_ledge(),hem:std::array::from_fn(|k|state.permits_target(Target::Hem(k as u8))),stocking:state.has_stockings()}
    }
    fn permits(self,t:Target)->bool{
        match t {
            t if t.is_limb()=>self.limb,
            Target::Hem(k)=>self.hem.get(k as usize).copied().unwrap_or(false),
            Target::Stocking{..}=>self.stocking,
            _=>true,
        }
    }
}
fn majority(ids:[usize;3],targets:&[Option<Target>])->Option<Target>{
    let [a,b,c]=ids.map(|i|targets[i]);
    if a==b || a==c{a}else if b==c{b}else{
        [a,b,c].into_iter().flatten().find(|t|matches!(t,Target::Hem(_)))
    }
}
struct PartPlan{
    labels:Vec<(Option<Target>,Option<Target>)>,
    feet:Vec<(usize,usize)>,
}
impl PartPlan{
    fn new(indices:&[u32],targets:&[Option<Target>],cloth:impl Fn(usize)->Option<Target>)->Self{
        let mut labels=Vec::with_capacity(indices.len()/3);
        let mut feet=Vec::new();
        for (fi,t) in indices.chunks_exact(3).enumerate(){
            let ids=[t[0]as usize,t[1]as usize,t[2]as usize];
            let base=majority(ids,targets);
            if let Some(t @ (Target::LeftFoot|Target::RightFoot))=base{
                feet.push((fi,usize::from(t==Target::RightFoot)));
            }
            labels.push((base,cloth(fi)));
        }
        Self{labels,feet}
    }
}
struct Run{
    first:usize,
    n:usize,
    part:usize,
    start:Option<u32>,
    owned:Vec<Vec3>,
    slot_section:Option<Arc<Section>>,
    // Exact triangle-local corners minted once from the same immutable owner.
    slot_triangles:Option<Arc<Vec<[u32;3]>>>,
    plan:Arc<PartPlan>,
    role:Role,
    color:Color32,
    context:Context,
    permissions:Permissions,
}
impl Run{
    fn vertices(&self,model:&Model,i:usize)->[Vec3;3]{
        let tag=&model.fragment_faces[i];
        debug_assert_eq!(tag.part,self.part);
        // Preserve the original materialize/reference path verbatim.
        match self.start {
            Some(start)=>tag.ids.map(|v|model.unique[start as usize+v]),
            None=>match &self.slot_section{
                Some(section)=>tag.ids.map(|v|self.owned[section.slot[v]as usize]),
                None=>tag.ids.map(|v|self.owned[v]),
            },
        }
    }
    fn vertices_tag(&self,model:&Model,i:usize,ids:[usize;3])->[Vec3;3]{
        match self.start {
            Some(start)=>ids.map(|v|model.unique[start as usize+v]),
            None=>match &self.slot_section{
                Some(section)=>match &self.slot_triangles{
                    Some(rows)=>rows[i-self.first].map(|s|self.owned[s as usize]),
                    None=>ids.map(|v|self.owned[section.slot[v]as usize]),
                },
                None=>ids.map(|v|self.owned[v]),
            },
        }
    }
    fn face(&self,model:&Model,i:usize)->Face{
        let vertices=self.vertices(model,i);
        let (target,cloth)=self.plan.labels[i-self.first];
        let cloth=cloth.filter(|&t|self.permissions.permits(t));
        Face{vertices,color:self.color,target:source_classify::resolve(self.context,self.role,target,cloth,vertices,vertices,|t|self.permissions.permits(t))}
    }
}
struct SlotCertificate{
    section:Arc<Section>,
    triangles:Option<Arc<Vec<[u32;3]>>>,
}
// Paint-owned scratch. Only stage3 + actual warm GPU geometry fills this.
// Each slot is rotated once for this exact current view; the exact previous
// bound encounter order and duplicate corner visits are still retained.
#[derive(Default)]
pub(crate) struct RotatedSlots{
    points:Vec<Vec3>,
    spans:Vec<(usize,usize)>,
}
#[derive(Default)]
pub(crate) struct Source{
    enabled:bool,
    count:usize,
    copied:usize,
    referenced:bool,
    stage:u8,
    runs:Vec<Run>,
    run_by_part:Vec<Option<usize>>,
    plans:HashMap<usize,Arc<PartPlan>>,
    // Indexed by immutable primitive ID, no per-frame hash for slot proof.
    slot_certs:Vec<Option<SlotCertificate>>,
    remap_bytes:usize,
    seat_certs:Vec<Option<Arc<Section>>>,
    expanded:OnceLock<Vec<Face>>,
    spare:Mutex<Option<Vec<Face>>>,
    #[cfg(test)]
    fallback_rows:usize,
}
impl Source{
    pub(crate) fn active(&self)->bool{self.enabled}
    pub(crate) fn count(&self)->usize{self.count}
    pub(crate) fn copied_bytes(&self)->usize{self.copied}
    #[cfg(test)]
    pub(crate) fn begin(&mut self,eager:&mut Vec<Face>,requested:bool){
        let mode=if !requested{CopyMode::Disabled}else if referenced_enabled(){CopyMode::Referenced}else{CopyMode::Full};
        self.begin_mode(eager,mode);
    }
    pub(crate) fn begin_mode(&mut self,eager:&mut Vec<Face>,mode:CopyMode){
        debug_assert!(eager.is_empty()&&self.count==0&&!self.enabled);
        #[cfg(test)]
        {self.fallback_rows=0;}
        if mode!=CopyMode::Disabled{
            self.enabled=true;
            self.referenced=mode==CopyMode::Referenced;
            self.stage=if self.referenced{geometry_stage()}else{0};
            *self.spare.get_mut().unwrap()=Some(std::mem::take(eager));
        }
    }
    pub(crate) fn clear_owner(&mut self){self.plans.clear();self.slot_certs.clear();self.remap_bytes=0;self.seat_certs.clear();}
    pub(crate) fn certify_seat_support(&mut self,part:usize,section:&Arc<Section>,indices:&[u32],points_len:usize)->bool{
        if section.slot.len()!=points_len{return false}
        if let Some(cert)=self.seat_certs.get(part).and_then(Option::as_ref){return Arc::ptr_eq(cert,section)}
        if !valid_support_order(section,points_len,indices){return false}
        if part>=self.seat_certs.len(){self.seat_certs.resize_with(part+1,||None);}
        self.seat_certs[part]=Some(section.clone());true
    }
    pub(crate) fn recycle(&mut self,eager:&mut Vec<Face>){
        if let Some(mut rows)=self.expanded.take().or_else(||self.spare.get_mut().unwrap().take()){
            rows.clear();*eager=rows;
        }
        self.enabled=false;self.count=0;self.copied=0;self.referenced=false;self.stage=0;
        self.runs.clear();self.run_by_part.clear();
    }
    fn run_index(&self,i:usize)->usize{
        self.runs.partition_point(|r|r.first+r.n<=i)
    }
    fn run(&self,i:usize)->&Run{
        let run=&self.runs[self.run_index(i)];
        debug_assert!(i>=run.first&&i<run.first+run.n);
        run
    }
    fn run_tag_index(&self,i:usize,part:usize)->usize{
        if let Some(j)=self.run_by_part.get(part).copied().flatten(){
            // Even synthetic duplicate parts or any unexpected range fail
            // back to the original source-order search, never stale slot IDs.
            if self.runs.get(j).is_some_and(|r|r.part==part&&i>=r.first&&i<r.first+r.n){return j}
        }
        self.run_index(i)
    }
    pub(crate) fn vertices(&self,model:&Model,i:usize)->[Vec3;3]{
        if let Some(ids)=model.indexed.get(i).filter(|v|v[0]!=u32::MAX){
            return ids.map(|id|model.unique[id as usize]);
        }
        if self.stage>=1{
            let tag=&model.fragment_faces[i];
            self.runs[self.run_tag_index(i,tag.part)].vertices_tag(model,i,tag.ids)
        }else{self.run(i).vertices(model,i)}
    }
    pub(crate) fn prepare_rotated_slots(&self,scratch:&mut RotatedSlots,rotation:Quat)->bool{
        scratch.points.clear();scratch.spans.clear();
        if !self.enabled || !self.referenced || self.stage<3{return false}
        // Preflight before populating spans: every copied run has its own
        // validated immutable remap, and no whole-accessor run can enter.
        if self.runs.iter().any(|r|r.start.is_none()&&(r.slot_section.is_none()||r.slot_triangles.is_none())){return false}
        scratch.points.reserve(self.copied/std::mem::size_of::<Vec3>());
        scratch.spans.reserve(self.runs.len());
        for r in &self.runs{
            let first=scratch.points.len();
            if r.start.is_none(){scratch.points.extend(r.owned.iter().map(|&p|rotation*p));}
            scratch.spans.push((first,scratch.points.len()));
        }
        !scratch.points.is_empty()
    }
    pub(crate) fn rotated_slot_vertices(&self,model:&Model,i:usize,scratch:&RotatedSlots)->Option<[Vec3;3]>{
        let tag=model.fragment_faces.get(i)?;
        let j=self.run_tag_index(i,tag.part);
        let r=self.runs.get(j)?;
        let (first,end)=*scratch.spans.get(j)?;
        let rows=r.slot_triangles.as_ref()?;
        let ids=*rows.get(i.checked_sub(r.first)?)?;
        let slots=scratch.points.get(first..end)?;
        Some([*slots.get(ids[0]as usize)?,*slots.get(ids[1]as usize)?,*slots.get(ids[2]as usize)?])
    }
    #[cfg(test)]
    pub(crate) fn test_mode(&self)->(CopyMode,u8){
        (if !self.enabled{CopyMode::Disabled}else if self.referenced{CopyMode::Referenced}else{CopyMode::Full},self.stage)
    }
    /// Current source-order hardware mask visitor: color alpha and rotated
    /// corners only. Never resolves the target/normal or fills `expanded`.
    /// Callers certify every source face has a hardware fragment. Match
    /// View::project_into(false,false) exactly, including mixed indexed and
    /// owned/referenced unindexed sources. Split only whole index ranges.
    pub(crate) fn visit_mask_rotated(&self,model:&Model,rotated:&[Vec3],rotation:glam::Quat,
        range:std::ops::Range<usize>,mut visit:impl FnMut(usize,[Vec3;3])){
        debug_assert!(self.enabled&&range.end<=self.count);
        for run in self.runs.iter().rev(){
            // Source::materialize_into emits a contiguous run in this exact
            // order. Mask skips fully alpha-zero face colors, just like the
            // original Raster/Projected loop. No per-face label lookup.
            if run.color.a()==0{continue;}
            let start=run.first.max(range.start);
            let end=(run.first+run.n).min(range.end);
            for i in (start..end).rev(){
                let corners=match model.indexed.get(i){
                    Some(ids) if ids[0]!=u32::MAX=>ids.map(|j|rotated[j as usize]),
                    _=>run.vertices(model,i).map(|p|rotation*p),
                };
                visit(i,corners);
            }
        }
    }
    fn materialize_into(&self,model:&Model,rows:&mut Vec<Face>){
        rows.clear();rows.reserve(self.count);
        for run in &self.runs{
            rows.extend((run.first..run.first+run.n).map(|i|run.face(model,i)));
        }
        assert_eq!(rows.len(),self.count);
    }
    pub(crate) fn materialized<'a>(&'a self,model:&Model)->&'a[Face]{
        self.expanded.get_or_init(||{
            trace("materialize");
            let mut rows=self.spare.lock().unwrap().take().unwrap_or_default();
            self.materialize_into(model,&mut rows);rows
        })
    }
    pub(crate) fn into_eager(&mut self,model:&Model)->Vec<Face>{
        #[cfg(test)]
        {self.fallback_rows=self.count;}
        if let Some(rows)=self.expanded.take(){return rows}
        let mut rows=self.spare.get_mut().unwrap().take().unwrap_or_default();
        self.materialize_into(model,&mut rows);rows
    }
    // A caller can try this only after the actual retained source metadata /
    // owner / source order / GPU normal / pristine topology certificate.
    // On any failure, the caller restores the already captured prefix before
    // modifying the next authored rows; it never re-runs pose/physics.
    pub(crate) fn append(&mut self,model:&Model,part:usize,indices:&[u32],targets:&[Option<Target>],
        cloth:impl Fn(usize)->Option<Target>,points:&[Vec3],start:Option<u32>,role:Role,
        color:Color32,context:Context,state:&Companion,section:Option<&Arc<Section>>)->Option<[Option<f32>;2]>{
        if !self.enabled{return None}
        let n=indices.len()/3;
        let first=self.count;
        let end=first.checked_add(n)?;
        if n==0 || indices.len()%3!=0 || targets.len()!=points.len() ||
            end>model.fragment_faces.len() || end>model.indexed.len() || end>model.surfaces.len(){return None}
        let slot_section=if start.is_none() && self.referenced{
            // The caller supplies the current immutable owner's section.
            // If absent/ineligible, fall back eagerly, not to the larger
            // referenced budget while copying a whole local accessor.
            let section=section?;
            if section.slot.len()!=points.len(){return None}
            Some(section)
        }else{None};
        let count=if start.is_some(){0}else if let Some(sec)=slot_section{sec.vertices.len()}else{points.len()};
        let limit=copy_cap(self.referenced);
        let copied=if let Some(n)=within_budget(self.copied,count,limit){n}else{trace("copy_budget_fallback");return None};
        if start.is_some_and(|s|(s as usize).checked_add(points.len()).is_none_or(|e|e>model.unique.len())){return None}
        // Static per-triangle labels/sole candidate IDs are built once from
        // the successfully loaded rig. Reuse only under the caller's exact
        // run/owner proof; validate all source IDs on first plan creation.
        let plan=if let Some(plan)=self.plans.get(&part).filter(|p|p.labels.len()==n){plan.clone()}else{
            for (fi,t) in indices.chunks_exact(3).enumerate(){
                let tag=&model.fragment_faces[first+fi];
                let [a,b,c]=[t[0]as usize,t[1]as usize,t[2]as usize];
                if tag.part!=part||tag.blend.is_some()||tag.ids!=[a,b,c]||[a,b,c].iter().any(|&i|i>=points.len()){return None}
            }
            let p=Arc::new(PartPlan::new(indices,targets,cloth));
            self.plans.insert(part,p.clone());p
        };
        let mut soles=model.soles;
        for &(fi,side) in &plan.feet{
            if let Some((ankle,_,length))=model.feet[side]{
                for &id in &indices[fi*3..fi*3+3]{
                    let p=points[id as usize];
                    if p.y<=ankle.y && p.distance_squared(ankle)<=(0.50*length).powi(2){
                        soles[side]=Some(soles[side].map_or(p.y,|y|y.min(p.y)));
                    }
                }
            }
        }
        // A part may be indexed at first and only later need unindexed
        // backing. Certify the stable Section once on that first demand.
        let (slot_section,slot_triangles)=if let Some(section)=slot_section{
            if let Some(cert)=self.slot_certs.get(part).and_then(Option::as_ref){
                if !Arc::ptr_eq(&cert.section,section){return None}
            }else{
                if !valid_slot_certificate(section,points.len(),indices){return None}
                if part>=self.slot_certs.len(){self.slot_certs.resize_with(part+1,||None);}
                self.slot_certs[part]=Some(SlotCertificate{section:section.clone(),triangles:None});
            }
            let cert=self.slot_certs[part].as_mut().unwrap();
            if self.stage>=2 && cert.triangles.is_none(){
                if let Some(total)=n.checked_mul(std::mem::size_of::<[u32;3]>())
                    .and_then(|bytes|self.remap_bytes.checked_add(bytes)).filter(|&n|n<=REMAP_LIMIT){
                    // The exact section inverse and all source corners were
                    // certified above. Owner topology cannot mutate in place.
                    let rows=indices.chunks_exact(3).map(|t|[
                        section.slot[t[0]as usize],section.slot[t[1]as usize],section.slot[t[2]as usize]
                    ]).collect();
                    cert.triangles=Some(Arc::new(rows));self.remap_bytes=total;
                }
            }
            if cert.triangles.as_ref().is_some_and(|r|r.len()!=n){return None}
            (Some(section.clone()),if self.stage>=2{cert.triangles.clone()}else{None})
        }else{(None,None)};
        let owned=if start.is_some(){Vec::new()}else if let Some(section)=&slot_section{
            section.vertices.iter().map(|&id|points[id]).collect()
        }else{points.to_vec()};
        if self.stage>=1 && start.is_none(){
            if part>=self.run_by_part.len(){self.run_by_part.resize(part+1,None);}
            self.run_by_part[part]=Some(self.runs.len());
        }
        self.runs.push(Run{first,n,part,start,owned,slot_section,slot_triangles,
            plan,role,color,context,permissions:Permissions::new(state)});
        self.count=end;self.copied+=copied;
        Some(soles)
    }
    pub(crate) fn trace_completed(&self){if self.enabled{trace("complete")}}
    #[cfg(test)]
    pub(crate) fn test_state(&self)->(bool,bool,usize){(self.enabled,self.expanded.get().is_some(),self.copied)}
    #[cfg(test)]
    pub(crate) fn test_fallback_rows(&self)->usize{self.fallback_rows}
    #[cfg(test)]
    pub(crate) fn test_uses_referenced(&self)->bool{self.enabled&&self.referenced}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn adaptive_copy_prefers_old_cap_and_never_uses_slots_to_copy_full_accessors(){
        assert_eq!(choose_copy_mode(false,true,true,||panic!("disabled"),||panic!("disabled")),CopyMode::Disabled);
        assert_eq!(choose_copy_mode(true,true,true,||Some(COPY_LIMIT),||panic!("full preferred")),CopyMode::Full);
        assert_eq!(choose_copy_mode(true,true,true,||Some(COPY_LIMIT+1),||Some(REFERENCED_COPY_LIMIT)),CopyMode::Referenced);
        assert_eq!(choose_copy_mode(true,true,true,||Some(COPY_LIMIT+1),||Some(REFERENCED_COPY_LIMIT+1)),CopyMode::Disabled);
        assert_eq!(choose_copy_mode(true,true,true,||None,||None),CopyMode::Disabled);
        assert_eq!(choose_copy_mode(true,false,true,||Some(COPY_LIMIT+1),||panic!("no reference permission")),CopyMode::Disabled);
        assert_eq!(choose_copy_mode(true,true,false,||panic!("historical R36"),||Some(0)),CopyMode::Referenced);
    }
    #[test]
    fn exact_slot_stages_preserve_duplicate_corners_and_current_rotation(){
        struct Reset;
        impl Drop for Reset{fn drop(&mut self){test_referenced(None);test_geometry_stage(None);}}
        let _reset=Reset;test_referenced(Some(true));
        let ids=[3u32,0,3];let points=[Vec3::new(-0.,0.25,0.5),Vec3::Y,Vec3::X,Vec3::new(0.2,-0.,0.3)];
        let second=[Vec3::new(0.1,-0.,0.5),Vec3::Y,Vec3::X,Vec3::new(-0.,0.9,0.4)];
        let section=Arc::new(Section::new(points.len(),&ids));let targets=[Some(Target::LeftHand);4];
        let state=Companion::default();let context=Context{anatomy:None,torso_box:None,chest:None,seat:false,permits_breast:false,scale:1.,center:Vec3::ZERO};
        let bits=|v:Vec3|v.to_array().map(f32::to_bits);
        for stage in 0..=3{
            test_geometry_stage(Some(stage));let mut model=Model::default();
            model.indexed=vec![[u32::MAX;3];2];model.surfaces=vec![None,None];
            model.fragment_faces=(0..2).map(|_|super::super::super::surface_gl::Face{
                part:0,ids:[3,0,3],blend:None,normals:[Vec3::ZERO;3],double_sided:false,skin:false,
            }).collect();
            model.begin_lazy_source(true);
            for ps in [&points,&second]{assert!(model.append_lazy_run(0,&ids,&targets,|_|None,ps,None,Role::Plain,
                Color32::WHITE,context,&state,Some(&section)));}
            assert_eq!(model.lazy_source.test_mode(),(CopyMode::Referenced,stage));
            let mut scratch=RotatedSlots::default();
            for rotation in [Quat::IDENTITY,Quat::from_euler(glam::EulerRot::XYZ,0.213,-0.47,0.113)]{
                assert_eq!(model.lazy_source.prepare_rotated_slots(&mut scratch,rotation),stage==3);
                for (i,ps) in [&points,&second].into_iter().enumerate(){
                    let expected=ids.map(|id|ps[id as usize]);
                    assert_eq!(model.face_vertices_at(i).map(bits),expected.map(bits));
                    if stage==3{assert_eq!(model.lazy_source.rotated_slot_vertices(&model,i,&scratch).unwrap().map(bits),
                        expected.map(|p|bits(rotation*p)));}
                }
            }
            assert!(!model.lazy_source.test_state().1);
            model.force_eager_faces();assert_eq!(model.lazy_source.test_fallback_rows(),2);
            for(i,ps)in [&points,&second].into_iter().enumerate(){assert_eq!(model.faces()[i].vertices.map(bits),ids.map(|id|bits(ps[id as usize])));}
        }
    }
    #[test]
    fn seated_full_only_preserves_standing_and_original_exact_cap(){
        let stride=std::mem::size_of::<Vec3>();
        for referenced in [false,true]{for genuine_seat in [false,true]{for full_only in [false,true]{
            let selected=select_referenced(referenced,genuine_seat,full_only);
            let expected=if genuine_seat&&full_only{false}else{referenced};
            assert_eq!(selected,expected);
            assert_eq!(copy_cap(selected),if expected{REFERENCED_COPY_LIMIT}else{COPY_LIMIT});
        }}}
        assert_eq!(copy_cost([]),Some(0));
        assert_eq!(copy_cost([Some(5),Some(7)]),Some(12*stride));
        assert_eq!(copy_cost([Some(COPY_LIMIT/stride)]),Some(COPY_LIMIT/stride*stride));
        assert!(copy_cost([Some(COPY_LIMIT/stride+1)]).unwrap()>COPY_LIMIT);
        assert!(copy_cost([Some(1),None]).is_none());
        assert!(copy_cost([Some(usize::MAX)]).is_none());
        assert!(copy_cost([Some(usize::MAX/stride),Some(1)]).is_none());
        // Force the selected full backing with R36 requested too. A small
        // current unindexed accessor fits; a second accessor with only three
        // referenced IDs exceeds the old whole-copy limit. The current cap,
        // not an optimistic previous layout or the larger slot cap, decides.
        let mut m=Model::default();
        m.indexed=vec![[u32::MAX;3];2];m.surfaces=vec![None,None];
        m.fragment_faces=(0..2).map(|part|super::super::super::surface_gl::Face{
            part,ids:[0,1,2],blend:None,normals:[Vec3::ZERO;3],double_sided:false,skin:false,
        }).collect();
        let mut state=Companion::default();state.ledge_seated=true;
        let context=Context{anatomy:None,torso_box:None,chest:None,seat:true,permits_breast:false,scale:1.,center:Vec3::ZERO};
        let points=[Vec3::new(0.08,-0.22,-0.01),Vec3::new(-0.08,-0.22,-0.01),Vec3::ZERO];
        let ids=[0u32,1,2];let section=Arc::new(Section::new(points.len(),&ids));
        let targets=[Some(Target::LeftHand);3];
        let mode=choose_copy_mode(true,select_referenced(true,true,true),true,||Some(3*stride),||panic!("full-only must not attempt slots"));
        assert_eq!(mode,CopyMode::Full);
        assert_eq!(choose_copy_mode(true,select_referenced(true,true,true),true,||Some(COPY_LIMIT+1),||panic!("no reference fallback")),CopyMode::Disabled);
        m.begin_lazy_source_mode(mode);
        assert_eq!(m.lazy_source.test_mode(),(CopyMode::Full,0));
        assert!(!m.lazy_source.test_uses_referenced());
        assert!(m.lazy_source.certify_seat_support(0,&section,&ids,points.len()));
        assert!(m.append_lazy_run(0,&ids,&targets,|_|None,&points,None,Role::Plain,Color32::WHITE,context,&state,Some(&section)));
        assert_eq!(m.lazy_source.copied_bytes(),3*stride);
        m.ledge_support=support_reduce(None,points.into_iter(),Vec3::ZERO,1.,Vec3::Z,false);
        let prefix_low=m.ledge_support;
        let mut large=vec![Vec3::ZERO;COPY_LIMIT/stride];
        large[0]=Vec3::new(0.04,-0.26,0.01);large[1]=points[1];large[2]=points[2];
        let labels=vec![None;large.len()];let large_section=Arc::new(Section::new(large.len(),&ids));
        assert!(within_budget(m.lazy_source.copied_bytes(),large_section.vertices.len(),REFERENCED_COPY_LIMIT).is_some());
        assert!(within_budget(m.lazy_source.copied_bytes(),large.len(),COPY_LIMIT).is_none());
        assert!(m.lazy_source.certify_seat_support(1,&large_section,&ids,large.len()));
        assert!(!m.append_lazy_run(1,&ids,&labels,|_|None,&large,None,Role::Plain,Color32::WHITE,context,&state,Some(&large_section)));
        m.force_eager_faces();
        assert_eq!(m.lazy_source.test_fallback_rows(),1);assert!(!m.lazy_source.active());
        let bits=|p:Vec3|p.to_array().map(f32::to_bits);
        assert_eq!(m.ledge_support.map(bits),prefix_low.map(bits));
        assert_eq!(m.faces()[0].vertices.map(bits),points.map(bits));
        // Continue with the same original eager predicate on the denied run.
        m.ledge_support=support_reduce(m.ledge_support,ids.into_iter().map(|id|large[id as usize]),Vec3::ZERO,1.,Vec3::Z,false);
        let all=support_reduce(None,points.into_iter().chain(ids.into_iter().map(|id|large[id as usize])),Vec3::ZERO,1.,Vec3::Z,false);
        assert_eq!(m.ledge_support.map(bits),all.map(bits));
        assert_eq!(m.ledge_support.map(bits),Some(bits(large[0])));
    }
    #[test]
    fn seated_support_certificate_keeps_strict_first_tie_and_exact_nonfinite_predicate(){
        let points=[Vec3::new(0.08,-0.22,-0.01),Vec3::new(0.0,-0.55,0.0),
            Vec3::new(-0.08,-0.22,-0.01),Vec3::new(f32::NAN,-0.28,0.0),
            Vec3::new(0.0,f32::NAN,0.0),Vec3::new(-0.0,-0.0,0.0),
            Vec3::new(0.0,-0.24,0.3),Vec3::new(0.0,f32::NEG_INFINITY,0.0)];
        // 1 (lower but out of radius) unreferenced, 2 wins equal-height tie
        // ahead of 0; NaN/Inf geometric checks reject, duplicates do not move it.
        let ids=[2u32,2,3,4,0,5,6,7,2,0,0,6];
        let section=Section::new(points.len(),&ids);
        assert_eq!(section.vertices,[2,3,4,0,5,6,7]);
        assert!(valid_support_order(&section,points.len(),&ids));
        let mut permuted=Section::new(points.len(),&ids);
        permuted.vertices.swap(0,3);permuted.slot[2]=3;permuted.slot[0]=0;
        assert!(valid_slot_certificate(&permuted,points.len(),&ids));
        assert!(!valid_support_order(&permuted,points.len(),&ids));
        assert!(!valid_support_order(&section,points.len(),&[2,3,999]));
        assert!(!valid_support_order(&section,points.len(),&[2,3,4]));
        assert!(!valid_support_order(&section,points.len()+1,&ids));
        let mut owner=Source::default();let certified=Arc::new(section);
        assert!(owner.certify_seat_support(0,&certified,&ids,points.len()));
        assert!(!owner.certify_seat_support(0,&Arc::new(Section::new(points.len(),&ids)),&ids,points.len()));
        let bits=|p:Vec3|p.to_array().map(f32::to_bits);
        let low=support_reduce(None,certified.vertices.iter().map(|&id|points[id]),Vec3::ZERO,1.,Vec3::Z,false);
        assert_eq!(low.map(bits),Some(bits(points[2])));
        let zero=[Vec3::new(-0.0,-0.0,0.0),Vec3::new(0.0,0.0,-0.0)];
        let zero_ids=[0u32,1,1,1,0,0];let zero_section=Section::new(zero.len(),&zero_ids);
        assert_eq!(support_reduce(None,zero_section.vertices.iter().map(|&id|zero[id]),Vec3::Y*0.1,1.,Vec3::Z,false).map(bits),Some(bits(zero[0])));
        // Compare all strict branches, arbitrary prior prefix and pathological
        // envelopes against the authored corner sequence, including lying.
        for center in [Vec3::ZERO,Vec3::Y*0.1,Vec3::splat(f32::NAN),Vec3::splat(f32::INFINITY)]{
            for length in [0.,1.,2.,f32::INFINITY,f32::NAN]{for lying in [false,true]{
                for prior in [None,Some(points[0]),Some(zero[0]),Some(Vec3::splat(f32::NAN))]{
                    let mut expected=prior;
                    for &id in &ids{
                        let p=points[id as usize];
                        if p.y>=expected.map_or(center.y,|p|p.y){continue;}
                        let d=p-center;
                        if d.length_squared()<=(0.29*length).powi(2) && (lying || d.dot(Vec3::Z)<=0.08*length){expected=Some(p);}
                    }
                    let actual=support_reduce(prior,certified.vertices.iter().map(|&id|points[id]),center,length,Vec3::Z,lying);
                    // A nonfinite prior is not produced by the real reducer;
                    // its first eligible visit either repairs it or preserves the prior bits.
                    assert_eq!(actual.map(bits),expected.map(bits));
                }
            }}
        }
        owner.clear_owner();
        assert!(!owner.certify_seat_support(0,&Arc::new(permuted),&ids,points.len()));
    }
    #[test]
    fn referenced_slots_inverse_budget_owner_and_late_prefix_are_exact(){
        struct Reset;
        impl Drop for Reset{fn drop(&mut self){test_referenced(None);}}
        let _reset=Reset;test_referenced(Some(true));
        let stride=std::mem::size_of::<Vec3>();
        assert_eq!(within_budget(0,COPY_LIMIT/stride,COPY_LIMIT),Some(COPY_LIMIT/stride*stride));
        assert!(within_budget(0,COPY_LIMIT/stride+1,COPY_LIMIT).is_none());
        assert_eq!(within_budget(0,REFERENCED_COPY_LIMIT/stride,REFERENCED_COPY_LIMIT),
            Some(REFERENCED_COPY_LIMIT/stride*stride));
        assert!(within_budget(0,REFERENCED_COPY_LIMIT/stride+1,REFERENCED_COPY_LIMIT).is_none());
        assert!(within_budget(usize::MAX,1,REFERENCED_COPY_LIMIT).is_none());
        let points=[Vec3::new(-0.,0.25,0.5),Vec3::Y,Vec3::new(0.2,-0.,0.3),Vec3::Z,Vec3::ONE];
        let ids=[3u32,0,2];
        let section=Arc::new(Section::new(points.len(),&ids));
        assert_eq!(section.vertices,[3,0,2]);assert!(valid_slot_certificate(&section,points.len(),&ids));
        let mut bad=Section::new(points.len(),&ids);bad.slot[0]=0;
        assert!(!valid_slot_certificate(&bad,points.len(),&ids));
        assert!(!valid_slot_certificate(&section,points.len(),&[1]));
        let targets=[Some(Target::LeftHand);5];
        let mut m=Model::default();m.indexed=vec![[u32::MAX;3];2];m.surfaces=vec![None,None];
        m.fragment_faces=(0..2).map(|_|super::super::super::surface_gl::Face{
            part:0,ids:[3,0,2],blend:None,normals:[Vec3::ZERO;3],double_sided:false,skin:false,
        }).collect();
        let state=Companion::default();
        let context=Context{anatomy:None,torso_box:None,chest:None,seat:false,permits_breast:false,scale:1.,center:Vec3::ZERO};
        m.begin_lazy_source(true);
        assert!(m.append_lazy_run(0,&ids,&targets,|_|None,&points,None,Role::Plain,
            Color32::WHITE,context,&state,Some(&section)));
        assert_eq!(m.lazy_source.test_state().2,3*stride);
        let bits=|v:Vec3|v.to_array().map(f32::to_bits);
        let expected=ids.map(|id|bits(points[id as usize]));
        assert_eq!(m.face_vertices_at(0).map(bits),expected);
        assert!(!m.lazy_source.test_state().1);
        // Even equivalent numeric slots from an unverified owner cannot
        // silently replace the frozen certificate inside a captured frame.
        let other=Arc::new(Section::new(points.len(),&ids));
        assert!(!m.append_lazy_run(0,&ids,&targets,|_|None,&points,None,Role::Plain,
            Color32::WHITE,context,&state,Some(&other)));
        m.force_eager_faces();
        assert_eq!(m.lazy_source.test_fallback_rows(),1);assert_eq!(m.face_count(),1);
        assert_eq!(m.faces()[0].vertices.map(bits),expected);
        assert_eq!(m.faces()[0].target,Some(Target::LeftHand));
    }
    #[test]
    fn late_copy_budget_keeps_exact_already_captured_prefix(){
        test_referenced(Some(false));
        let mut m=Model::default();
        m.unique=vec![Vec3::new(0.1,-0.2,0.3),Vec3::X,Vec3::Y];
        m.indexed=vec![[0,1,2],[u32::MAX;3]];
        m.surfaces=vec![None,None];
        m.fragment_faces=(0..2).map(|part|super::super::super::surface_gl::Face{
            part,ids:[0,1,2],blend:None,normals:[Vec3::ZERO;3],double_sided:false,skin:false,
        }).collect();
        let state=Companion::default();
        let context=Context{anatomy:None,torso_box:None,chest:None,seat:false,permits_breast:false,scale:1.,center:Vec3::ZERO};
        let points=m.unique.clone();let targets=[Some(Target::LeftHand);3];
        m.begin_lazy_source(true);
        assert!(m.append_lazy_run(0,&[0,1,2],&targets,|_|None,&points,Some(0),Role::Plain,Color32::WHITE,context,&state,None));
        assert_eq!(m.face_count(),1);
        assert_eq!(m.face_vertices_at(0),[points[0],points[1],points[2]]);
        assert!(!m.lazy_source.test_state().1);
        let big=vec![Vec3::ZERO;COPY_LIMIT/std::mem::size_of::<Vec3>()+1];
        let labels=vec![None;big.len()];
        assert!(!m.append_lazy_run(1,&[0,1,2],&labels,|_|None,&big,None,Role::Plain,Color32::WHITE,context,&state,None));
        m.force_eager_faces();
        assert_eq!(m.lazy_source.test_fallback_rows(),1);
        assert!(!m.lazy_source.active());assert_eq!(m.face_count(),1);
        assert_eq!(m.faces()[0].vertices,[points[0],points[1],points[2]]);
        assert_eq!(m.faces()[0].target,Some(Target::LeftHand));
        test_referenced(None);
    }
}
