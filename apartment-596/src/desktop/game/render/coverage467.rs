// Private CPU shadow of exact stock default-block uniforms. Ordinary setters
// still call the original GL function. No stock uniform readback in timing.
use super::{glow,HasContext};
 // Family mirror core: one canonical stock ledger, independently synchronized alias subsets.
 // CPU-only data structures, exercised by unit tests below without GL or a window.
 #[cfg(all(target_os="windows",feature="room-dev"))]
 mod family_core {
    use std::collections::{HashMap,HashSet};
    use std::hash::Hash;
    #[derive(Clone)]
    pub(super) struct Seed<L>{pub key:u32,pub loc:L,pub name:String,pub width:usize,pub int:bool,pub bits:[u32;16]}
    #[derive(Clone)]
    pub(super) struct GroupSeed<L>{pub base:String,pub width:usize,pub int:bool,pub fields:Vec<Seed<L>>}
    #[derive(Clone)]
    pub(super) struct AliasSeed<L>{pub src:u32,pub dst_key:u32,pub dst:L,pub name:String,pub width:usize,pub int:bool}
    #[derive(Clone)]
    pub(super) struct Stock<L>{pub seed:Seed<L>,version:u64}
    #[derive(Clone)]
    struct Group{base:String,width:usize,int:bool,slots:Vec<u32>}
    #[derive(Clone)]
    struct AliasField<L>{seed:AliasSeed<L>,seen:Option<u64>}
    #[derive(Clone)]
    struct Alias<L>{fields:Vec<AliasField<L>>,last_epoch:Option<u64>,error:Option<String>}
    #[derive(Clone)]
    pub(super) struct Ledger<L,A>{stock:HashMap<u32,Stock<L>>,groups:Vec<Group>,starts:HashMap<u32,(usize,usize)>,aliases:HashMap<A,Alias<L>>,epoch:u64,error:Option<String>}
    pub(super) enum SyncFault {Stock(String), Alias(String)}
    impl<L:Copy+Eq,A:Copy+Eq+Hash> Ledger<L,A>{
        pub fn new()->Self{Self{stock:HashMap::new(),groups:Vec::new(),starts:HashMap::new(),aliases:HashMap::new(),epoch:0,error:None}}
        pub fn register(&mut self,alias:A,groups:Vec<GroupSeed<L>>,fields:Vec<AliasSeed<L>>)->Result<(),String>{
            if self.error.is_some(){return Err("family stock invalidated".into());}
            if self.aliases.contains_key(&alias){return Err("family alias already registered".into());}
            // Transactional insertion: a rejected alias cannot corrupt working siblings.
            let mut trial=self.clone();
            let mut bases=HashSet::new();
            for g in groups{
                if !bases.insert(g.base.clone())||g.fields.is_empty()||!matches!(g.width,1|2|3|4|16){return Err("family invalid stock group".into());}
                let indices=g.fields.iter().map(|s|s.key).collect::<Vec<_>>();
                if indices.iter().collect::<HashSet<_>>().len()!=indices.len(){return Err("family duplicate stock location".into());}
                if g.fields.iter().any(|s|s.width!=g.width||s.int!=g.int){return Err("family stock field shape".into());}
                if let Some(old)=trial.groups.iter().find(|old|old.base==g.base){
                    if old.width!=g.width||old.int!=g.int||old.slots!=indices{return Err("family stock group schema changed".into());}
                    for s in &g.fields{
                        let prev=trial.stock.get(&s.key).ok_or("family missing stock field")?;
                        if prev.seed.name!=s.name||prev.seed.loc!=s.loc||prev.seed.bits[..s.width]!=s.bits[..s.width]{
                            // Real stock readback disagrees with already tracked values:
                            // existing alias synchronization can no longer be trusted.
                            self.error=Some(format!("family stock seed mismatch {}",s.name));
                            return Err(self.error.clone().unwrap());
                        }
                    }
                }else{
                    let n=trial.groups.len();
                    for (j,s) in g.fields.into_iter().enumerate(){
                        if trial.starts.contains_key(&s.key)||trial.stock.contains_key(&s.key){return Err("family stock location overlaps group".into());}
                        trial.starts.insert(s.key,(n,j));trial.stock.insert(s.key,Stock{seed:s,version:trial.epoch});
                    }
                    trial.groups.push(Group{base:g.base,width:g.width,int:g.int,slots:indices});
                }
            }
            if fields.is_empty(){return Err("family empty alias".into());}
            let (mut srcs,mut dsts)=(HashSet::new(),HashSet::new());
            let mut alias_fields=Vec::new();
            for f in fields{
                let s=trial.stock.get(&f.src).ok_or("family alias not in stock")?;
                if f.name!=s.seed.name||f.width!=s.seed.width||f.int!=s.seed.int||!srcs.insert(f.src)||!dsts.insert(f.dst_key){return Err("family alias schema/duplicate location".into());}
                alias_fields.push(AliasField{seed:f,seen:None});
            }
            trial.aliases.insert(alias,Alias{fields:alias_fields,last_epoch:None,error:None});*self=trial;Ok(())
        }
        pub fn write<F:Fn(usize)->u32>(&mut self,key:u32,width:usize,int:bool,len:usize,transpose:bool,bits:F){
            if self.error.is_some(){return;}
            let Some(&(g,start))=self.starts.get(&key)else{return;};
            let group=&self.groups[g];
            if width==0||transpose||group.width!=width||group.int!=int||len%width!=0{
                self.error=Some(format!("family setter shape key={key}"));return;
            }
            for j in 0..(len/width).min(group.slots.len()-start){
                let s=self.stock.get_mut(&group.slots[start+j]).expect("family stock schema");
                let changed=(0..width).any(|i|s.seed.bits[i]!=bits(j*width+i));
                if !changed{continue;}
                let Some(next)=self.epoch.checked_add(1)else{self.error=Some("family generation exhausted".into());return;};
                self.epoch=next;s.version=next;
                for i in 0..width{s.seed.bits[i]=bits(j*width+i);}
            }
        }
        pub fn ready(&self,alias:A)->bool{self.error.is_none()&&self.aliases.get(&alias).is_some_and(|a|a.error.is_none()&&!a.fields.is_empty())}
        pub fn pending(&self,alias:A,quality:bool)->Result<bool,String>{
            if !self.ready(alias){return Err("family alias invalid/unregistered".into());}
            Ok(quality||self.aliases[&alias].last_epoch!=Some(self.epoch))
        }
        pub fn sync<F>(&mut self,alias:A,quality:bool,mut apply:F)->Result<(usize,usize),String>
        where F:FnMut(&Seed<L>,&L,bool,bool)->Result<(),SyncFault>{
            if !self.pending(alias,quality)?{return Ok((0,0));}
            let a=self.aliases.get_mut(&alias).ok_or("family alias absent")?;
            let check=quality||a.last_epoch.is_none();
            let(mut sent,mut checked)=(0,0);
            for f in &mut a.fields{
                let s=self.stock.get(&f.seed.src).expect("family stock schema");
                let dirty=f.seen!=Some(s.version);
                if check||dirty{
                    if let Err(e)=apply(&s.seed,&f.seed.dst,dirty,check){
                        let message=match e{
                            SyncFault::Stock(s)=>{self.error=Some(s.clone());s},
                            SyncFault::Alias(s)=>{a.error=Some(s.clone());s},
                        };
                        return Err(message);
                    }
                    if dirty{sent+=1;}if check{checked+=1;}f.seen=Some(s.version);
                }
            }
            a.last_epoch=Some(self.epoch);Ok((sent,checked))
        }
        pub fn invalidate_alias(&mut self,alias:A,why:String){if let Some(a)=self.aliases.get_mut(&alias){a.error=Some(why);}}
        pub fn unregister(&mut self,alias:A){self.aliases.remove(&alias);}
        pub fn is_empty(&self)->bool{self.aliases.is_empty()}
    }
    #[cfg(test)]
    mod tests{
        use super::*;
        fn field(key:u32,name:&str,value:u32)->Seed<u32>{
            let mut bits=[0;16];bits[0]=value;
            Seed{key,loc:key,name:name.into(),width:1,int:true,bits}
        }
        fn groups(a:u32,b:u32,c:u32)->Vec<GroupSeed<u32>>{
            vec![GroupSeed{base:"arr".into(),width:1,int:true,fields:vec![field(4,"arr[0]",a),field(5,"arr[1]",b)]},
                 GroupSeed{base:"v".into(),width:1,int:true,fields:vec![field(9,"v",c)]}]
        }
        fn alias(src:u32,dst:u32,name:&str)->AliasSeed<u32>{AliasSeed{src,dst_key:dst,dst,name:name.into(),width:1,int:true}}
        #[test]
        fn family_shared_stock_routes_independent_dirty_and_invalidation(){
            let mut l=Ledger::<u32,u32>::new();
            l.register(10,groups(1,2,3),vec![alias(4,33,"arr[0]"),alias(5,34,"arr[1]")]).unwrap();
            l.register(20,groups(1,2,3),vec![alias(4,44,"arr[0]"),alias(9,45,"v")]).unwrap();
            assert!(l.register(10,groups(1,2,3),vec![alias(4,77,"arr[0]")]).is_err());
            let mut sent=Vec::new();
            let first=l.sync(10,false,|s,d,dirty,check|{assert!(dirty&&check);sent.push((*d,s.bits[0]));Ok(())}).unwrap();
            assert_eq!(first,(2,2));assert_eq!(sent,vec![(33,1),(34,2)]);
            let first=l.sync(20,false,|s,d,dirty,check|{assert!(dirty&&check);sent.push((*d,s.bits[0]));Ok(())}).unwrap();
            assert_eq!(first,(2,2));assert_eq!(sent,vec![(33,1),(34,2),(44,1),(45,3)]);
            assert!(!l.pending(10,false).unwrap());assert!(!l.pending(20,false).unwrap());
            l.write(5,1,true,1,false,|_| 99);
            sent.clear();
            assert_eq!(l.sync(10,false,|s,d,dirty,check|{assert!(dirty&&!check);sent.push((*d,s.bits[0]));Ok(())}).unwrap(),(1,0));
            assert_eq!(sent,vec![(34,99)]);
            assert_eq!(l.sync(20,false,|_,_,_,_| panic!("unrelated field upload")).unwrap(),(0,0));
            l.write(4,1,true,2,false,|j|[8,99][j]);
            assert_eq!(l.sync(10,false,|s,d,_,_|{assert_eq!((*d,s.bits[0]),(33,8));Ok(())}).unwrap(),(1,0));
            assert_eq!(l.sync(20,false,|s,d,_,_|{assert_eq!((*d,s.bits[0]),(44,8));Ok(())}).unwrap(),(1,0));
            // Alias fault cannot poison independent sibling. Schema errors cannot overwrite an alias.
            l.invalidate_alias(10,"bad driver alias".into());assert!(!l.ready(10));assert!(l.ready(20));
            assert!(l.register(30,groups(8,99,3),vec![alias(4,77,"wrong")]).is_err());assert!(l.ready(20));
            l.unregister(10);assert!(!l.ready(10));assert!(l.ready(20));
            l.write(9,1,true,1,true,|_| 5);assert!(!l.ready(20)); // malformed stock setter invalidates entire canonical cohort
            assert!(!l.is_empty());l.unregister(20);assert!(l.is_empty());
        }
        #[test]
        fn family_registration_stock_seed_drift_fails_all_and_alias_fault_is_local(){
            let mut l=Ledger::<u32,u32>::new();
            l.register(10,groups(1,2,3),vec![alias(4,33,"arr[0]")]).unwrap();
            l.register(20,groups(1,2,3),vec![alias(4,44,"arr[0]")]).unwrap();
            assert!(l.sync(10,true,|_,_,_,_|Err(SyncFault::Alias("bad alias".into()))).is_err());
            assert!(!l.ready(10));assert!(l.ready(20));
            assert!(l.register(30,groups(7,2,3),vec![alias(4,55,"arr[0]")]).is_err());
            assert!(!l.ready(20));assert!(!l.ready(30));
        }
    }
 }

#[cfg(all(target_os="windows",feature="room-dev"))]
mod native {
    use super::*;
    use std::{cell::RefCell,collections::HashMap,sync::OnceLock};
    pub(crate) fn enabled()->bool{static ON:OnceLock<bool>=OnceLock::new();*ON.get_or_init(||domain521_enabled()||super::super::assembly541::enabled()||super::super::ordinary478_guard::warm_requested()||matches!(std::env::var("OPENANI_PERF_COVERAGE467").as_deref(),Ok("quality")|Ok("timing")))}
    #[derive(Clone)]
    struct Elem{src:glow::UniformLocation,dst:glow::UniformLocation,name:String,width:usize,int:bool,bits:[u32;16],dirty:bool}
    struct Group{width:usize,int:bool,slots:Vec<Option<usize>>}
    struct Shadow{depth:glow::Program,elems:Vec<Elem>,groups:Vec<Group>,starts:HashMap<u32,(usize,usize)>,error:Option<String>,writes:u64,dirty_count:usize}
    thread_local!{
        static SHADOW:RefCell<HashMap<(usize,glow::Program),Shadow>>=RefCell::new(HashMap::new());
        static SHADOW521:RefCell<HashMap<(usize,glow::Program),Shadow>>=RefCell::new(HashMap::new()); static SHADOW541:RefCell<HashMap<(usize,glow::Program),Shadow>>=RefCell::new(HashMap::new());
    }
    fn domain521_enabled()->bool{super::super::domain521::enabled()}
    fn ctx(gl:&glow::Context)->usize{gl as *const _ as usize}
    use super::family_core::{AliasSeed,GroupSeed,Ledger,Seed,SyncFault};
    // Separate API: legacy depth / 521 / 541 proof ledgers stay untouched.
    thread_local!{static FAMILY:RefCell<HashMap<(usize,glow::Program),Ledger<glow::UniformLocation,glow::Program>>>=RefCell::new(HashMap::new());}
    fn family_active()->bool{FAMILY.with(|x|!x.borrow().is_empty())}
    unsafe fn inspect_family(gl:&glow::Context,stock:glow::Program,alias:glow::Program)->Result<(Vec<GroupSeed<glow::UniformLocation>>,Vec<AliasSeed<glow::UniformLocation>>,String),String>{
        use sha2::{Digest,Sha256};
        if stock==alias{return Err("family alias equals stock".into());}
        let mut src=HashMap::new();
        for i in 0..gl.get_active_uniforms(stock){
            let u=gl.get_active_uniform(stock,i).ok_or("family stock schema missing")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name).to_owned();
            if src.insert(base,(u.utype,u.size,u.name.ends_with("[0]"))).is_some(){return Err("family duplicate stock uniform".into());}
        }
        let(mut groups,mut fields,mut schema)=(Vec::new(),Vec::new(),Vec::<String>::new());
        for i in 0..gl.get_active_uniforms(alias){
            let u=gl.get_active_uniform(alias,i).ok_or("family alias schema missing")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name);
            let (ty,size,arr)=src.get(base).copied().ok_or_else(||format!("family unknown uniform {base}"))?;
            let(width,int)=shape(ty).ok_or("family unsupported uniform shape")?;
            if ty!=u.utype||size<u.size||u.size<1||u.size>1&&!arr{return Err(format!("family uniform shape {base}"));}
            schema.push(format!("{base}|{ty:08x}|{size}|{}|{arr}|{width}|{int}",u.size));
            let mut stock_fields=Vec::new();
            for j in 0..size{
                let name=if arr||size>1{format!("{base}[{j}]")}else{base.to_owned()};
                let sl=gl.get_uniform_location(stock,&name).ok_or_else(||format!("family stock loc {name}"))?;
                let bits=read(gl,stock,&sl,width,int);
                stock_fields.push(Seed{key:sl.0,loc:sl,name:name.clone(),width,int,bits});
                if j<u.size{
                    let dl=gl.get_uniform_location(alias,&name).ok_or_else(||format!("family alias loc {name}"))?;
                    fields.push(AliasSeed{src:sl.0,dst_key:dl.0,dst:dl,name,width,int});
                }
            }
            groups.push(GroupSeed{base:base.into(),width,int,fields:stock_fields});
        }
        if fields.is_empty()||gl.get_error()!=glow::NO_ERROR{return Err("family empty schema or GL error".into());}
        schema.sort_unstable();
        let digest=format!("{:x}",Sha256::digest(schema.join("\n").as_bytes()));
        Ok((groups,fields,digest))
    }
    // Diagnostic discovery only; must pin both count and digest in per-alias proof/manifest.
    pub(crate) unsafe fn family_schema(gl:&glow::Context,stock:glow::Program,alias:glow::Program)->Result<(usize,String),String>{
        let(_,fields,sha)=inspect_family(gl,stock,alias)?;Ok((fields.len(),sha))
    }
    pub(crate) unsafe fn register_family(gl:&glow::Context,stock:glow::Program,alias:glow::Program,expected_elements:usize,expected_schema_sha:&str)->Result<(),String>{
        let(groups,fields,sha)=inspect_family(gl,stock,alias)?;
        if fields.len()!=expected_elements||!sha.eq_ignore_ascii_case(expected_schema_sha){return Err(format!("family linked schema mismatch count={} expected={} schema={sha}",fields.len(),expected_elements));}
        FAMILY.with(|m|{
            let mut m=m.borrow_mut();
            let key=(ctx(gl),stock);
            if let Some(ledger)=m.get_mut(&key){ledger.register(alias,groups,fields)?;}
            else{let mut ledger=Ledger::new();ledger.register(alias,groups,fields)?;m.insert(key,ledger);}
            eprintln!("FAMILY545 UNIFORM_REGISTER stock={stock:?} alias={alias:?} elems={expected_elements} schema={sha} canonical_stock=true");
            Ok(())
        })
    }
    pub(crate) fn ready_family(gl:&glow::Context,stock:glow::Program,alias:glow::Program)->bool{
        FAMILY.with(|m|m.borrow().get(&(ctx(gl),stock)).is_some_and(|s|s.ready(alias)))
    }
    pub(crate) fn unregister_family_alias(gl:&glow::Context,stock:glow::Program,alias:glow::Program){
        FAMILY.with(|m|{let mut m=m.borrow_mut();let key=(ctx(gl),stock);if let Some(l)=m.get_mut(&key){l.unregister(alias);if l.is_empty(){m.remove(&key);}}});
    }
    pub(crate) fn unregister_family_stock(gl:&glow::Context,stock:glow::Program){FAMILY.with(|m|{m.borrow_mut().remove(&(ctx(gl),stock));});}
    pub(crate) fn unregister_family_context(gl:&glow::Context){FAMILY.with(|m|m.borrow_mut().retain(|(c,_),_|*c!=ctx(gl)));}
    pub(crate) unsafe fn flush_family(gl:&glow::Context,stock:glow::Program,alias:glow::Program,quality:bool)->Result<usize,String>{
        FAMILY.with(|m|{
            let mut m=m.borrow_mut();
            let l=m.get_mut(&(ctx(gl),stock)).ok_or("family stock ledger absent")?;
            if !l.pending(alias,quality)?{return Ok(0);}
            // Only invoked with caller-established actual stock program / legal ordinary pass.
            if gl.get_parameter_program(glow::CURRENT_PROGRAM)!=Some(stock){return Err("family current stock program mismatch".into());}
            gl.use_program(Some(alias));
            let result=l.sync(alias,quality,|s,d,dirty,check|{
                if check&&read(gl,stock,&s.loc,s.width,s.int)[..s.width]!=s.bits[..s.width]{
                    return Err(SyncFault::Stock(format!("family actual stock mismatch {}",s.name)));
                }
                if dirty{
                    if s.int{gl.uniform_1_i32(Some(d),s.bits[0] as i32);}
                    else{let v=s.bits.map(f32::from_bits);match s.width{
                        1=>gl.uniform_1_f32(Some(d),v[0]),
                        2=>gl.uniform_2_f32_slice(Some(d),&v[..2]),
                        3=>gl.uniform_3_f32_slice(Some(d),&v[..3]),
                        4=>gl.uniform_4_f32_slice(Some(d),&v[..4]),
                        16=>gl.uniform_matrix_4_f32_slice(Some(d),false,&v),
                        _=>return Err(SyncFault::Alias("family unsupported upload".into())),
                    }}
                }
                if check&&read(gl,alias,d,s.width,s.int)[..s.width]!=s.bits[..s.width]{
                    return Err(SyncFault::Alias(format!("family actual alias mismatch {}",s.name)));
                }
                Ok(())
            });
            // Stock is restored on every Result path before the caller falls back.
            gl.use_program(Some(stock));
            if gl.get_error()!=glow::NO_ERROR{
                let why="family uniform sync GL error".to_owned();l.invalidate_alias(alias,why.clone());return Err(why);
            }
            let(uploaded,verified)=result?;
            if verified!=0{eprintln!("FAMILY545 UNIFORM_SYNC stock={stock:?} alias={alias:?} uploaded={uploaded} verified={verified} canonical_stock=true");}
            Ok(uploaded)
        })
    }

    fn shape(t:u32)->Option<(usize,bool)>{
        match t{0x8b5e|0x1404|0x8b56=>Some((1,true)),0x1406=>Some((1,false)),0x8b50=>Some((2,false)),0x8b51=>Some((3,false)),0x8b52=>Some((4,false)),0x8b5c=>Some((16,false)),_=>None}
    }
    unsafe fn read(gl:&glow::Context,p:glow::Program,l:&glow::UniformLocation,n:usize,int:bool)->[u32;16]{
        let mut bits=[0u32;16];
        if int{let mut v=[0i32;1];gl.get_uniform_i32(p,l,&mut v);bits[0]=v[0] as u32;}
        else{let mut v=[0f32;16];gl.get_uniform_f32(p,l,&mut v[..n]);for i in 0..n{bits[i]=v[i].to_bits();}}
        bits
    }
    pub(crate) unsafe fn register(gl:&glow::Context,stock:glow::Program,depth:glow::Program)->Result<(),String>{register_target(gl,stock,depth,0)}
    pub(crate) unsafe fn register521(gl:&glow::Context,stock:glow::Program,candidate:glow::Program)->Result<(),String>{
        if !domain521_enabled()||!enabled(){return Err("505 typed mirror mode disabled".into());}
        if candidate==stock{return Err("505 candidate equals stock".into());}
        register_target(gl,stock,candidate,1)
    }
    unsafe fn register_target(gl:&glow::Context,stock:glow::Program,depth:glow::Program,channel:u8)->Result<(),String>{let domain=channel!=0;
        if !enabled(){return Ok(());}
        let mut elems=Vec::new();let mut groups=Vec::new();let mut starts=HashMap::new();
        let mut src=HashMap::new();
        for i in 0..gl.get_active_uniforms(stock){
            let u=gl.get_active_uniform(stock,i).ok_or("467 stock schema missing")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name).to_owned();
            if src.insert(base,(u.utype,u.size,u.name.ends_with("[0]"))).is_some(){return Err("467 duplicate stock uniform".into());}
        }
        for i in 0..gl.get_active_uniforms(depth){
            let u=gl.get_active_uniform(depth,i).ok_or("467 depth schema missing")?;
            let base=u.name.strip_suffix("[0]").unwrap_or(&u.name);
            let (ty,size,arr)=src.get(base).copied().ok_or_else(||format!("467 unknown uniform {base}"))?;
            let (width,int)=shape(ty).ok_or("467 unsupported uniform shape")?;
            if ty!=u.utype||size<u.size||u.size<1{return Err(format!("467 shape {base}"));}
            let group=groups.len();let mut slots=vec![None;size as usize];
            for j in 0..size {
                let name=if arr||size>1{format!("{base}[{j}]")}else{base.to_owned()};
                let sl=gl.get_uniform_location(stock,&name).ok_or_else(||format!("467 stock loc {name}"))?;
                if starts.insert(sl.0,(group,j as usize)).is_some(){return Err(format!("467 stock location alias {name}"));}
                if j<u.size{
                    let dl=gl.get_uniform_location(depth,&name).ok_or_else(||format!("467 depth loc {name}"))?;
                    let bits=read(gl,stock,&sl,width,int);
                    slots[j as usize]=Some(elems.len());elems.push(Elem{src:sl,dst:dl,name,width,int,bits,dirty:true});
                }
            }
            groups.push(Group{width,int,slots});
        }
        if elems.is_empty()||gl.get_error()!=glow::NO_ERROR{return Err("467 registration empty or GL error".into());}
        if channel==2&&elems.len()!=443{return Err("541 actual typed elements changed".into());} if channel==2{eprintln!("ASSEMBLY541 CPU_REGISTER stock={stock:?} alias={depth:?} elements={} separate_candidate_map=true",elems.len());}else if domain{eprintln!("DOMAIN521 CPU_REGISTER stock={stock:?} candidate={depth:?} elements={} groups={} exact_link_seed=true separate_depth=true",elems.len(),groups.len());}
        else{eprintln!("COVERAGE467 CPU_REGISTER stock={stock:?} depth={depth:?} elements={} groups={} exact_link_seed=true",elems.len(),groups.len());}
        let dirty_count=elems.len();
        let shadow=Shadow{depth,elems,groups,starts,error:None,writes:0,dirty_count};
        if channel==2{SHADOW541.with(|m|m.borrow_mut().insert((ctx(gl),stock),shadow));}else if domain{SHADOW521.with(|m|m.borrow_mut().insert((ctx(gl),stock),shadow));}
        else{SHADOW.with(|m|m.borrow_mut().insert((ctx(gl),stock),shadow));}
        Ok(())
    }
    pub(super) fn record<F:Fn(usize)->u32>(gl:&glow::Context,stock:glow::Program,loc:Option<&glow::UniformLocation>,width:usize,int:bool,len:usize,transpose:bool,bits:F){
        let legacy=enabled();if !legacy&&!family_active(){return;}let Some(loc)=loc else{return;};
        let write=|m:&RefCell<HashMap<(usize,glow::Program),Shadow>>|{
            let mut m=m.borrow_mut();let Some(s)=m.get_mut(&(ctx(gl),stock))else{return;};
            let Some(&(group,start))=s.starts.get(&loc.0)else{return;};
            let g=&s.groups[group];
            if transpose||g.width!=width||g.int!=int||len%width!=0{
                s.error=Some(format!("467 setter shape loc={loc:?} width={width} int={int} len={len} transpose={transpose}"));return;
            }
            // Stock active array may be shorter than supplied declared data.
            // Map only linked elements, verified against actual stock in quality.
            let count=(len/width).min(g.slots.len()-start);
            for j in 0..count{if let Some(slot)=g.slots[start+j]{
                let e=&mut s.elems[slot];let mut changed=false;
                for i in 0..width{let v=bits(j*width+i);changed|=e.bits[i]!=v;e.bits[i]=v;}
                if changed&&!e.dirty{s.dirty_count+=1;}e.dirty|=changed;s.writes+=1;
            }}
        };
        if legacy{SHADOW.with(&write);
        if domain521_enabled(){SHADOW521.with(&write);}if super::super::assembly541::enabled(){SHADOW541.with(write);}}FAMILY.with(|m|{if let Some(l)=m.borrow_mut().get_mut(&(ctx(gl),stock)){l.write(loc.0,width,int,len,transpose,&bits);}});
    }
    pub(crate) unsafe fn register541(gl:&glow::Context,stock:glow::Program,alias:glow::Program)->Result<(),String>{
        if !super::super::assembly541::enabled()||!enabled()||stock==alias{return Err("541 separate candidate mirror disabled".into());}
        register_target(gl,stock,alias,2)
    }
    pub(crate) fn unregister541(gl:&glow::Context,stock:glow::Program){SHADOW541.with(|m|{m.borrow_mut().remove(&(ctx(gl),stock));});}
    pub(crate) fn ready541(gl:&glow::Context,stock:glow::Program,alias:glow::Program)->bool{
        super::super::assembly541::enabled()&&SHADOW541.with(|m|m.borrow().get(&(ctx(gl),stock)).is_some_and(|s|s.depth==alias&&s.error.is_none()&&s.elems.len()==443))
    }
    pub(crate) unsafe fn flush541(gl:&glow::Context,stock:glow::Program,alias:glow::Program,quality:bool)->Result<usize,String>{
        if !ready541(gl,stock,alias){return Err("541 exact separate mirror not ready".into());}flush_target(gl,stock,alias,!quality,quality,2)
    }
    pub(crate) fn unregister521(gl:&glow::Context,stock:glow::Program){SHADOW521.with(|m|{m.borrow_mut().remove(&(ctx(gl),stock));});}
    pub(crate) fn ready521(gl:&glow::Context,stock:glow::Program,candidate:glow::Program)->bool{
        domain521_enabled()&&SHADOW521.with(|m|m.borrow().get(&(ctx(gl),stock)).is_some_and(|s|s.depth==candidate&&s.error.is_none()&&!s.elems.is_empty()))
    }
    pub(crate) fn ready(gl:&glow::Context,stock:glow::Program,depth:glow::Program)->bool{
        SHADOW.with(|m|m.borrow().get(&(ctx(gl),stock)).is_some_and(|s|s.depth==depth&&s.error.is_none()&&!s.elems.is_empty()))
    }
    pub(crate) unsafe fn flush(gl:&glow::Context,stock:glow::Program,depth:glow::Program,dynamic:bool,quality:bool)->Result<usize,String>{
        flush_target(gl,stock,depth,dynamic,quality,0)
    }
    pub(crate) unsafe fn flush521(gl:&glow::Context,stock:glow::Program,candidate:glow::Program,quality:bool)->Result<usize,String>{
        if !ready521(gl,stock,candidate){return Err("505 typed mirror not ready".into());}
        flush_target(gl,stock,candidate,!quality,quality,1)
    }
    unsafe fn flush_target(gl:&glow::Context,stock:glow::Program,depth:glow::Program,dynamic:bool,quality:bool,channel:u8)->Result<usize,String>{let domain=channel!=0;
        let perform=|m:&RefCell<HashMap<(usize,glow::Program),Shadow>>|{
            let mut m=m.borrow_mut();let s=m.get_mut(&(ctx(gl),stock)).ok_or("467 missing CPU shadow")?;
            if s.depth!=depth{return Err("467 stale linked program".into());}
            if let Some(e)=s.error.as_ref(){return Err(e.clone());}
            if !quality&&s.dirty_count==0{return Ok(0);}let mut uploaded=0;let mut verified=0;
            // Source readback ONLY in quality. Actual stock remains untouched.
            if quality{for e in &s.elems{
                if domain||!dynamic||e.dirty||matches!(e.name.as_str(),"southStage"|"pieceBase"){
                    let actual=read(gl,stock,&e.src,e.width,e.int);
                    if actual[..e.width]!=e.bits[..e.width]{
                        return Err(format!("467 CPU stock mismatch stock={stock:?} name={} expected={:?} actual={:?}",e.name,&e.bits[..e.width],&actual[..e.width]));
                    }verified+=1;
                }
            }}
            gl.use_program(Some(depth));
            let result=(||->Result<(),String>{
                for e in &mut s.elems{
                    let send=e.dirty||(!domain&&!dynamic&&quality);
                    if send{
                        if e.int{gl.uniform_1_i32(Some(&e.dst),e.bits[0] as i32);}
                        else{let v=e.bits.map(f32::from_bits);
                            match e.width{1=>gl.uniform_1_f32(Some(&e.dst),v[0]),2=>gl.uniform_2_f32_slice(Some(&e.dst),&v[..2]),3=>gl.uniform_3_f32_slice(Some(&e.dst),&v[..3]),4=>gl.uniform_4_f32_slice(Some(&e.dst),&v[..4]),16=>gl.uniform_matrix_4_f32_slice(Some(&e.dst),false,&v),_=>return Err("467 unsupported upload".into())}
                        }
                        if e.dirty{s.dirty_count-=1;}e.dirty=false;uploaded+=1;
                    }
                    if quality&&(domain||send||matches!(e.name.as_str(),"southStage"|"pieceBase")){
                        let d=read(gl,depth,&e.dst,e.width,e.int);
                        if d[..e.width]!=e.bits[..e.width]{return Err(format!("467 CPU destination mismatch name={}",e.name));}
                    }
                }
                if gl.get_error()!=glow::NO_ERROR{return Err("467 upload/readback GL error".into());}Ok(())
            })();
            gl.use_program(Some(stock));result?;
            if quality&&!dynamic{
                if channel==2{eprintln!("ASSEMBLY541 CPU_MATCH stock={stock:?} alias={depth:?} elements={} verified={verified} uploaded={uploaded} recorded={} bitwise=true separate_candidate_map=true",s.elems.len(),s.writes);}else if domain{eprintln!("DOMAIN521 CPU_MATCH stock={stock:?} candidate={depth:?} elements={} verified={verified} uploaded={uploaded} recorded={} bitwise=true",s.elems.len(),s.writes);}
                else{eprintln!("COVERAGE467 CPU_MATCH stock={stock:?} elements={} verified={verified} uploaded={uploaded} recorded={} bitwise=true",s.elems.len(),s.writes);}
            }
            Ok(uploaded)
        };
        if channel==2{SHADOW541.with(perform)}else if domain{SHADOW521.with(perform)}else{SHADOW.with(perform)}
    }
}
#[cfg(all(target_os="windows",feature="room-dev"))]
pub(super) use native::{enabled,register,flush,ready,register521,ready521,flush521,unregister521,register541,ready541,flush541,unregister541,register_family,ready_family,flush_family,unregister_family_alias,unregister_family_stock,unregister_family_context,family_schema};
macro_rules! rec{
    ($g:expr,$p:expr,$l:expr,$w:expr,$int:expr,$len:expr,$tr:expr,$bits:expr)=>{
        #[cfg(all(target_os="windows",feature="room-dev"))]
        native::record($g,$p,$l,$w,$int,$len,$tr,$bits);
    }
}
#[inline] pub(super) unsafe fn uniform_1_i32(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,v:i32){gl.uniform_1_i32(l,v);rec!(gl,p,l,1,true,1,false,|_|v as u32);}
#[inline] pub(super) unsafe fn uniform_1_i32_slice(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,v:&[i32]){gl.uniform_1_i32_slice(l,v);rec!(gl,p,l,1,true,v.len(),false,|i:usize|v[i] as u32);}
#[inline] pub(super) unsafe fn uniform_1_f32(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,v:f32){gl.uniform_1_f32(l,v);rec!(gl,p,l,1,false,1,false,|_|v.to_bits());}
#[inline] pub(super) unsafe fn uniform_2_f32(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,a:f32,b:f32){gl.uniform_2_f32(l,a,b);rec!(gl,p,l,2,false,2,false,|i:usize|[a,b][i].to_bits());}
#[inline] pub(super) unsafe fn uniform_3_f32(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,a:f32,b:f32,c:f32){gl.uniform_3_f32(l,a,b,c);rec!(gl,p,l,3,false,3,false,|i:usize|[a,b,c][i].to_bits());}
#[inline] pub(super) unsafe fn uniform_4_f32(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,a:f32,b:f32,c:f32,d:f32){gl.uniform_4_f32(l,a,b,c,d);rec!(gl,p,l,4,false,4,false,|i:usize|[a,b,c,d][i].to_bits());}
macro_rules! slice{($name:ident,$w:expr)=>{#[inline] pub(super) unsafe fn $name(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,v:&[f32]){gl.$name(l,v);rec!(gl,p,l,$w,false,v.len(),false,|i:usize|v[i].to_bits());}}}
slice!(uniform_1_f32_slice,1);slice!(uniform_2_f32_slice,2);slice!(uniform_3_f32_slice,3);slice!(uniform_4_f32_slice,4);
#[inline] pub(super) unsafe fn uniform_matrix_4_f32_slice(gl:&glow::Context,p:glow::Program,l:Option<&glow::UniformLocation>,transpose:bool,v:&[f32]){gl.uniform_matrix_4_f32_slice(l,transpose,v);rec!(gl,p,l,16,false,v.len(),transpose,|i:usize|v[i].to_bits());}