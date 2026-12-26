//! Ordinary bathroom telemetry. Only an owned, pinned manual slot may enable it.
 //! Queries are timestamp-only; poll final availability; never glFinish, read pixels, or force a swap.
 use super::{glow,HasContext,Frame};
 use std::collections::VecDeque;
 const FILE:&str="bathtrace577-game.tsv";
 const K:usize=10;
 const FULL:u16=(1<<K)-1;
 const SLOTS:usize=8;
 fn ev(tag:&'static str,values:[u64;8]){super::super::doortrace565::event(FILE,tag,values);}
 fn bits(v:f32)->u64{u64::from(v.to_bits())}
 pub(super) fn reject_mask<const N:usize>(checks:[bool;N])->u64{
     checks.into_iter().enumerate().fold(0,|m,(i,ok)|m|if ok{0}else{1u64<<i})
 }
 pub(super) fn actual_outcome(root:u64,mode:bool,reason:u64,n:u64,indices:u64,backup:u64,bath_n:u64,bath_indices:u64){
     if super::super::doortrace565::bath577_running(){
         ev("bath577_outcome",[root,u64::from(mode),reason,n,indices,backup,bath_n,bath_indices]);
     }
 }
 pub(super) fn actual_tub583(root:u64,reason:u64,n:u64,indices:u64,special_n:u64,special_indices:u64,generic_n:u64,generic_indices:u64){
    if super::super::doortrace565::bath577_running(){
        ev("bath583_outcome",[root,reason,n,indices,special_n,special_indices,generic_n,generic_indices]);
    }
}
#[derive(Clone,Copy)] struct Ticket{slot:usize,mask:u16,root:u64,pass:u64}
 #[derive(Default)] pub(super) struct Probe{
     slots:Vec<[glow::Query;K]>,used:[bool;SLOTS],pending:VecDeque<Ticket>,active:Option<Ticket>,
     frame:Option<(u64,u64)>,sequence:u64, supported:Option<bool>, qbo:bool,
 }
 impl Probe{
     pub(super) fn active(&self)->bool{self.frame.is_some()}
     pub(super) unsafe fn begin(&mut self,gl:&glow::Context,eligible:bool,root:Option<u64>,pass:u64,frame:&Frame,width:i32,height:i32){
         // A new renderer callback must not silently replace an open query.
         if self.active.is_some(){self.end(gl,false);}
         self.frame=None;
         if self.supported==Some(true)&&!self.pending.is_empty(){self.poll(gl);}
         if !eligible||root.is_none()||!super::ordinary478_guard::bath574_allowed()||!super::super::doortrace565::bath577_start(){return;}
         let root=root.unwrap();
         self.frame=Some((root,pass));
         self.sequence+=1;
         ev("bath577_frame",[root,pass,bits(frame.eye.x),bits(frame.eye.y),bits(frame.eye.z),u64::from(frame.visible_wings),width as u64,height as u64]);
         ev("bath577_state",[root,pass,bits(frame.pose.home[0]),bits(frame.pose.home[1]),bits(frame.light.sources[2]),bits(frame.light.zones[3]),u64::from(frame.bath_mirror_enabled),bits(frame.light.rain)]);
         ev("bath577_state2",[root,pass,bits(frame.pose.bath_access192[0]),bits(frame.pose.bath_access192[1]),bits(frame.pose.bath_access192[2]),bits(frame.light.sky),bits(frame.light.ceiling),u64::from(frame.pose.variants)]);
         ev("bath577_state3",[root,pass,bits(frame.bath_aux192[0]),bits(frame.bath_aux192[1]),bits(frame.bath_privacy203),bits(frame.pose.shower_flow),u64::from(frame.anisotropy),u64::from(frame.shadow_quality)]);
         let m=frame.matrix.to_cols_array();
         for (i,v) in m.chunks_exact(4).enumerate(){
             ev("bath577_matrix",[root,pass,i as u64,bits(v[0]),bits(v[1]),bits(v[2]),bits(v[3]),0]);
         }
         if self.supported.is_none(){
             let v=gl.version();
             self.supported=Some(!v.is_embedded&&(v.major>3||(v.major==3&&v.minor>=3)||gl.supported_extensions().contains("GL_ARB_timer_query")));
             self.qbo=v.major>4||(v.major==4&&v.minor>=4)||gl.supported_extensions().contains("GL_ARB_query_buffer_object");
             ev("bath577_caps",[root,pass,u64::from(self.supported==Some(true)),u64::from(self.qbo),4,SLOTS as u64,K as u64,0]);
         }
         if self.supported!=Some(true)||self.sequence%4!=0{return;}
         // Sample bathroom-visible frames and sparse corridor controls; don't sample unrelated room locations.
         let relevant=frame.visible_wings&super::interior::BATH!=0||(3.0..=7.0).contains(&frame.eye.x)&&(3.5..=7.0).contains(&frame.eye.z);
         if !relevant{return;}
         let Some(slot)=self.used.iter().position(|b|!*b)else{ev("bath577_gpu_skip",[root,pass,1,0,0,0,0,0]);return;};
         if slot==self.slots.len(){
             let mut q=Vec::with_capacity(K);
             for _ in 0..K{
                 match gl.create_query(){Ok(id)=>q.push(id),Err(_)=>{for id in q{gl.delete_query(id);}ev("bath577_gpu_skip",[root,pass,2,0,0,0,0,0]);return;}}
             }
             let Ok(q)=q.try_into()else{return;};
             self.slots.push(q);
         }
         self.used[slot]=true;
         self.active=Some(Ticket{slot,mask:0,root,pass});
         self.mark(gl,0);
     }
     pub(super) unsafe fn mark(&mut self,gl:&glow::Context,i:usize){
         if let Some(t)=&mut self.active{
             if t.mask&(1u16<<i)==0{gl.query_counter(self.slots[t.slot][i],glow::TIMESTAMP);t.mask|=1u16<<i;}
         }
     }
     pub(super) fn scope583(&self,admitted:bool,warming:bool,mask:u64,direct:bool){
         if let Some((root,pass))=self.frame{
             ev("bath583_scope",[root,pass,u64::from(admitted),u64::from(warming),mask,u64::from(direct),0,0]);
             if admitted&&!direct{ev("bath583_outcome",[root,256,0,0,0,0,0,0]);}
         }
     }
     pub(super) fn mirror581(&self,admitted:bool,rendered:bool,raster:[i32;2],packets:[i32;2],rect_alias:bool){
         if let Some((root,pass))=self.frame{
             let flags=u64::from(admitted)|(u64::from(rendered)<<1)|(u64::from(rect_alias)<<2);
             ev("mirror581_state",[root,pass,flags,raster[0] as u64,raster[1] as u64,packets[0] as u64,packets[1] as u64,0]);
         }
     }
     pub(super) fn mirror598(&self,on:bool,work:[u64;8]){if let Some((root,pass))=self.frame{ev("mirror598_state",[root,pass,u64::from(on),work[0],work[1],work[2],work[3],0]);ev("mirror598_state2",[root,pass,work[4],work[5],work[6],work[7],0,0]);}}
     pub(super) fn mirror589(&self,admitted:[bool;3],rendered:bool,raster:[i32;2],packets:[i32;2]){
         if rendered&&matches!(raster,[384,384]|[384,512]|[256,512]){
             if let Some((root,pass))=self.frame{
                 let flags=u64::from(admitted[0])|(u64::from(admitted[1])<<1)|(u64::from(admitted[2])<<2);
                 ev("mirror589_state",[root,pass,flags,raster[0] as u64,raster[1] as u64,packets[0] as u64,packets[1] as u64,0]);
             }
         }
     }
     pub(super) fn scope593(&self,reject:u64,broad:bool,outer:bool,legacy:bool,empty:bool,qa_valid:bool){
         if let Some((root,pass))=self.frame{ev("bath593_scope",[root,pass,reject,u64::from(broad),u64::from(outer),u64::from(legacy),u64::from(empty),u64::from(qa_valid)]);}
     }
     pub(super) fn scope580(&self,expanded:bool,state:[bool;3]){
         if let Some((root,pass))=self.frame{
             ev("bath580_scope",[root,pass,u64::from(expanded),u64::from(state[0]),u64::from(state[1]),u64::from(state[2]),0,0]);
         }
     }
     pub(super) fn gate(&self,bath_mask:u64,direct_mask:u64,bath_on:bool,direct_on:bool,actual_mirror:bool,mirror_alias:bool){
         if let Some((root,pass))=self.frame{
             ev("bath577_gate",[root,pass,bath_mask,direct_mask,u64::from(bath_on),u64::from(direct_on),u64::from(actual_mirror),u64::from(mirror_alias)]); if !direct_on{ev("bath577_outcome",[root,u64::from(bath_on),256,0,0,0,0,0]);}
         }
     }
     pub(super) unsafe fn end(&mut self,gl:&glow::Context,complete:bool){
         if let Some((root,pass))=self.frame.take(){ev("bath577_end",[root,pass,u64::from(complete),0,0,0,0,0]);}
         self.mark(gl,K-1);
         if let Some(mut t)=self.active.take(){if !complete{t.mask=0;}self.pending.push_back(t);}
     }
     unsafe fn poll(&mut self,gl:&glow::Context){
         if self.pending.is_empty(){return;}
         // Preserve the bound query buffer, just like phase277; availability precedes result reads.
         let previous=if self.qbo{gl.get_parameter_buffer(glow::QUERY_BUFFER_BINDING)}else{None};
         if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,None);}
         while let Some(t)=self.pending.front().copied(){
             let q=self.slots[t.slot];
             if gl.get_query_parameter_u32(q[K-1],glow::QUERY_RESULT_AVAILABLE)==0{break;}
             self.pending.pop_front();self.used[t.slot]=false;
             if t.mask!=FULL{ev("bath577_gpu_skip",[t.root,t.pass,3,u64::from(t.mask),0,0,0,0]);continue;}
             let mut times=[0u64;K];
             for (id,value) in q.into_iter().zip(&mut times){gl.get_query_parameter_u64_with_offset(id,glow::QUERY_RESULT,value as *mut u64 as usize);}
             if times[0]==0||times.windows(2).any(|p|p[1]<p[0]){
                 ev("bath577_gpu_skip",[t.root,t.pass,4,0,0,0,0,0]);continue;
             }
             // Nanoseconds, exact same-stream timestamp deltas. Original root/pass survive polling.
             let d=|a:usize,b:usize|times[b]-times[a];
             ev("bath577_gpu",[t.root,t.pass,d(0,9),d(1,2),d(3,4),d(5,6),d(7,8),u64::from(t.mask)]);
             ev("bath577_gpu_span",[t.root,t.pass,d(0,1),d(2,3),d(4,5),d(6,7),d(8,9),0]);
         }
         if previous.is_some(){gl.bind_buffer(glow::QUERY_BUFFER,previous);}
     }
     pub(super) unsafe fn destroy(mut self,gl:&glow::Context){
         // Do not block on pending slots at shutdown. Report missing tail explicitly.
         self.poll(gl);
         for t in self.pending.drain(..){ev("bath577_gpu_skip",[t.root,t.pass,5,u64::from(t.mask),0,0,0,0]);}
         for id in self.slots.into_iter().flatten(){gl.delete_query(id);}
     }
 }
