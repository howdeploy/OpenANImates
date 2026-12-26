//! Recreational fridge stock. Doors and drawers control physical access; no chores are mandatory.
use super::{Action,Object,Room,Mat4,Quat,Vec3,vec3,smooth};

const TRAVEL:f32=0.36;
const OPEN:f32=0.99;
const THRESHOLD:[f32;2]=[0.93,0.72];
const LAND:Vec3=vec3(-3.465,0.965,6.590);
#[derive(Clone,Copy,PartialEq,Eq)]
enum StockPrep {Sealed,Open,Used}
#[derive(Clone,Copy)]
struct Parked {id:usize,stage:StockPrep}
fn parked_point(i:usize)->Vec3{LAND+Vec3::Y*(PARCELS[i].size.y*0.5)}
fn detached_y(i:usize)->f32{match i {0=>0.160,1=>0.030,2|4=>0.076,3=>0.035,7=>0.048,8=>0.087,9=>0.051,_=>0.025}}
const HAND:Vec3=vec3(-0.21,-0.39,-0.37);
pub(super) const COUNT:usize=12;

#[derive(Clone,Copy)]
struct Parcel {p:Vec3, size:Vec3, drawer:Option<usize>, names:(&'static str,&'static str)}
const PARCELS:[Parcel;COUNT]=[
    Parcel{p:vec3(-3.451,1.696,4.328),size:vec3(0.086,0.173,0.085),drawer:None,names:("Молоко","Milk")},
    Parcel{p:vec3(-3.382,1.696,4.414),size:vec3(0.102,0.052,0.119),drawer:None,names:("Яйца","Eggs")},
    Parcel{p:vec3(-3.415,1.696,4.518),size:vec3(0.085,0.080,0.083),drawer:None,names:("Йогурт","Yogurt")},
    Parcel{p:vec3(-3.490,1.085,4.430),size:vec3(0.104,0.041,0.086),drawer:None,names:("Сыр","Cheese")},
    Parcel{p:vec3(-3.380,0.154,4.150),size:vec3(0.100,0.080,0.100),drawer:Some(0),names:("Мороженое","Ice cream")},
    Parcel{p:vec3(-3.385,0.154,4.280),size:vec3(0.115,0.049,0.124),drawer:Some(0),names:("Ягоды","Frozen berries")},
    Parcel{p:vec3(-3.380,0.575,4.445),size:vec3(0.105,0.045,0.099),drawer:Some(2),names:("Овощи","Frozen greens")},
    Parcel{p:vec3(-3.560,1.414,4.505),size:vec3(0.120,0.056,0.082),drawer:None,names:("Свежая лапша","Fresh noodles")},
    Parcel{p:vec3(-3.416,1.414,3.922),size:vec3(0.044,0.108,0.070),drawer:None,names:("Кулинарный шоколад","Baking chocolate")},
    Parcel{p:vec3(-3.416,1.414,4.026),size:vec3(0.046,0.059,0.102),drawer:None,names:("Сливочное масло","Cultured butter")},
    Parcel{p:vec3(-3.351,1.696,4.109),size:vec3(0.073,0.079,0.073),drawer:None,names:("Яблоко","Apple")},
    Parcel{p:vec3(-3.370,1.696,4.204),size:vec3(0.078,0.074,0.078),drawer:None,names:("Апельсин","Orange")},
];

fn resealable144(i:usize)->bool{matches!(i,0|1|4|9)}

pub(super) fn name(i:usize)->(&'static str,&'static str){PARCELS[i].names}
const fn door(p:Parcel)->usize{if p.drawer.is_some(){0}else{1}}
fn centre(p:Parcel)->Vec3{super::kitchen::fridge(p.p)+Vec3::Y*(p.size.y*0.5)}

#[derive(Default)]
pub(super) struct Stock {
    pub held:Option<usize>,
    parked:Option<Parked>,
    removed:u16,
    pub slide:[f32;3],
}

impl Stock {
    pub fn reset_hold(&mut self){self.held=None;self.parked=None;}
    pub fn board_busy(&self)->bool{self.parked.is_some_and(|p|p.stage!=StockPrep::Used)}
    fn free_slot(&self)->bool{!self.board_busy()}
    pub fn lower_clear(&self)->bool{self.slide.iter().all(|&v|v<0.001)}
    pub fn step(&mut self,doors:[f32;2]){
        for (i,p) in PARCELS.iter().enumerate(){
            // Optional restock only behind a fully closed door. A hand-held parcel
            // remains unique across close/reopen, never clones onto its shelf.
            if doors[door(*p)]<0.001{self.removed&=!(1<<i);}
        }
    }
    fn at(&self,i:usize,_doors:[f32;2])->Vec3{
        let p=PARCELS[i];
        centre(p)+Vec3::X*p.drawer.map_or(0.,|d|self.slide[d]*TRAVEL)
    }
    pub fn grip(&self,d:usize)->Vec3{
        let y=[0.309,0.519,0.701][d];
        super::kitchen::fridge(vec3(-3.3045+self.slide[d]*TRAVEL,y,4.218))
    }
    // Front GLB after the baked relocation: clear glass x=-3.310, and
    // full-width metal above it x=-3.315..=-3.305, z=3.554..=4.181.
    // A point on the visible glass can authorize a pull even when the
    // upper cabinet door hides the center of the metal lip from high angles.
    pub(super) fn tray_grab_anchor171(&self,d:usize,pick:Vec3)->Vec3{
        let lip=self.grip(d);
        if !(3.54..=4.20).contains(&pick.z){return lip;}
        let top=lip.y;
        let y=if self.slide[d]<0.99 {pick.y.clamp([0.150,0.363,0.575][d],top)}
            else {top};
        vec3(-3.305+self.slide[d]*TRAVEL,y,pick.z.clamp(3.555,4.180))
    }
    pub fn drawer_box(&self,d:usize)->Option<(Vec3,Vec3)>{
        let f=self.slide[d];
        if f<=0.001{return None;}
        let lo=-3.27;
        let hi=-3.300+TRAVEL*f;
        let y=[0.225,0.437,0.633][d];
        Some((super::kitchen::fridge(vec3((lo+hi)*0.5,y,4.217)),vec3((hi-lo).max(0.)*0.5,0.098,0.340)))
    }
    pub(super) fn load_blender(&mut self)->Option<u8>{
        let bit=match self.held? {5|10|11=>1,2=>2,_=>return None};
        self.removed|=1<<self.held.take()?;
        Some(bit)
    }
    pub(super) fn cancel_blender115(&mut self,loaded:u16){self.removed&=!loaded;}
    pub(super) fn restock_needed(&self,i:usize)->bool{self.removed&(1<<i)!=0}
    // Prefer an already reachable ingredient; otherwise use a stocked one
    // before asking the player to close a door for restock.
    pub(super) fn smoothie_fruit112(&self,doors:[f32;2])->usize{
        let ids=if doors[0]>THRESHOLD[0]{[5,10,11]}else{[10,11,5]};
        ids.into_iter().find(|&id|self.ready(id,doors))
            .or_else(||ids.into_iter().find(|&id|!self.restock_needed(id)))
            .unwrap_or(ids[0])
    }
    pub(super) fn fruit_prompt145(&self,doors:[f32;2])->(&'static str,&'static str){
        match (self.ready(10,doors),self.ready(11,doors)){
            (true,true)=>("Возьми яблоко или апельсин","Take an apple or orange"),
            (true,false)=>("Возьми яблоко","Take the apple"),
            (false,true)=>("Возьми апельсин","Take the orange"),
            _=>("Открой холодильник","Open the fridge"),
        }
    }
    fn ready(&self,i:usize,doors:[f32;2])->bool{
        let Some(&p)=PARCELS.get(i)else{return false;};
        doors[door(p)]>THRESHOLD[door(p)]
            && p.drawer.is_none_or(|d|self.slide[d]>OPEN) && self.removed&(1<<i)==0
    }
    pub fn targets(&self,doors:[f32;2])->impl Iterator<Item=(Object,Vec3,Vec3)>+'_{
        let drawers=(0..3).filter(move|&d|doors[0]>THRESHOLD[0] &&
            (self.slide[d]>0.001 || self.lower_clear())).flat_map(move|d|{
            let o=Object::FreezerTray(d);
            let lip=self.grip(d);
            // Authored moving metal lip in FridgeContents material 152:
            // x=-3.315..-3.305, z=3.554..4.181 and 21mm high on each drawer.
            // Include the thin centre plaque, but do not occlude open food
            // with the old 46mm-high / 24mm-deep invisible selection box.
            let top=(o,vec3(-3.3095+self.slide[d]*TRAVEL,[0.3085,0.5185,0.7005][d],3.8675),
                vec3(0.0055,0.0112,0.314));
            let lo=[0.150,0.363,0.575][d];
            let hi=[0.305,0.515,0.697][d];
            // A shut tray's transparent face is a safe fallback grab.
            // Once the tray is out, accessible packages behind it keep
            // their own E rays; only the actual metal lip closes the tray.
            let glass=(self.slide[d]<0.99).then_some((o,
                vec3(lip.x-0.006,(lo+hi)*0.5,lip.z),vec3(0.010,(hi-lo)*0.5,0.3125)));
            [Some(top),glass].into_iter().flatten()
        });
        let packages=PARCELS.iter().enumerate().filter(move|(i,_)|self.ready(*i,doors) && self.free_slot()
            && self.held.is_none_or(|h|h==*i) && self.parked.is_none_or(|p|p.id!=*i))
            .map(move|(i,p)|{
                (Object::StockFood(i),self.at(i,doors),p.size*0.5+Vec3::splat(0.004))
            });
        let counter=self.held.or(self.parked.map(|p|p.id)).map(|i|{
            let p=PARCELS[i];
            (Object::StockLanding,parked_point(i)+Vec3::Y*0.010,p.size*0.5+vec3(0.024,0.030,0.030))
        });
        drawers.chain(packages).chain(counter)
    }
    fn reaches_drawer(&self,d:usize,eye:Vec3)->bool{
        let Some((c,h))=self.drawer_box(d)else{return true;};
        // Require clearance at the actual moving drawer, not the whole aisle.
        (eye.x-c.x).abs()>h.x+0.19 || (eye.z-c.z).abs()>h.z+0.19
    }
}

pub(super) struct Draw {
    pub state:[f32;4],
    pub drawers:[f32;4],
    pub transform:Mat4,
    pub unpack:[f32;4],
    pub lid_pivot:Vec3,
    pub wrist:Option<(Vec3,Quat,f32,super::HandSide)>,
}

impl Room {
    pub(super) fn smoothie_visible_fruit144(&self,id:usize)->bool{
        matches!(id,5|10|11)&&self.kitchen.stock.held.is_none()&&!self.kitchen.stock.board_busy()
            &&self.kitchen.stock.ready(id,self.kitchen.doors)
    }
    pub(super) fn stock_choices(&self,o:Object)->Vec<Action>{
        use Action::*;
        use Object::*;
        let s=&self.kitchen.stock;
        if self.seat.is_some() || self.motion.is_some(){return vec![];}
        if s.held.is_none() && self.busy_hand() && !(matches!(o,Object::FreezerTray(_))
            && self.kitchen.beverages.flavor_hand.is_some()){return vec![];}
        match o {
            // Returning the exact held package must remain available even
            // when the prep board has become occupied.
            StockFood(i) if s.ready(i,self.kitchen.doors) && (s.held==Some(i) || s.held.is_none() && s.free_slot())
                && s.parked.is_none_or(|p|p.id!=i)=>vec![Inspect],
            StockLanding if s.held.is_some()=>if s.held.is_some_and(|id|self.stock_board_clear109(id)){vec![Inspect]}else{vec![]},
            StockLanding if s.parked.is_some_and(|p|p.stage==StockPrep::Sealed)=>vec![Inspect,Move],
            StockLanding if s.parked.is_some_and(|p|p.stage==StockPrep::Open)=>if s.parked.is_some_and(|p|resealable144(p.id)){
                vec![Inspect,Close,Move]
            }else{vec![Inspect,Move]},
            StockLanding if s.parked.is_some()=>vec![Inspect],
            FreezerTray(d) if d<3 && self.kitchen.doors[0]>THRESHOLD[0] && !self.decor.visible=>{
                if s.slide[d]>0.001 {vec![Close]}
                else if s.lower_clear(){vec![Open]}else{vec![]}
            }
            _=>vec![],
        }
    }
    pub(super) fn stock_begin(&mut self,o:Object,a:Action)->bool{
        if !self.stock_choices(o).contains(&a){return false;}
        if let (Object::FreezerTray(d),Action::Open)=(o,a){
            let mut future=Stock::default();future.slide[d]=1.;
            if !future.reaches_drawer(d,self.eye){
                self.notice(if super::russian(){"Отойди немного от морозилки."}else{"Step back from the freezer tray."}.into());
                return false;
            }
        }
        true
    }
    pub(super) fn stock_board_clear109(&self,id:usize)->bool{
        let p=PARCELS[id];
        self.kitchen.phase!=super::kitchen::Phase::Board
            && !self.kitchen.stock.board_busy()
            && !self.loose_blocks_placement109(LAND,super::free_placement::Foot{
                radius:p.size.x.max(p.size.z)*0.5,height:p.size.y,
            },None)
    }

    pub(super) fn stock_dimensions124(&self)->Option<(f32,f32,f32,bool)>{
        let id=self.kitchen.stock.held?;
        let p=PARCELS.get(id)?;
        Some((p.size.x*0.5,p.size.z*0.5,p.size.y*0.5,matches!(id,0|2|10|11)))
    }

    pub(super) fn stock_board_preview109(&self)->Option<(Vec3,f32)>{
        let i=self.kitchen.stock.held?;
        let p=PARCELS[i];
        self.stock_board_clear109(i).then_some((LAND,p.size.x.max(p.size.z)*0.5))
    }

    pub(super) fn stock_prompt_anchor108(&self,obj:Object)->Option<Vec3>{
        let s=&self.kitchen.stock;
        match obj {
            Object::StockFood(i) if i<COUNT=>Some(s.at(i,self.kitchen.doors)),
            Object::StockLanding=>s.held.or(s.parked.map(|p|p.id)).map(parked_point),
            Object::FreezerTray(i) if i<3=>Some(s.grip(i)),
            _=>None,
        }
    }
    pub(super) fn stock_landing_title108(&self)->&'static str{
        let s=&self.kitchen.stock;
        if let Some(i)=s.held.or(s.parked.map(|p|p.id)){
            let (ru,en)=name(i);
            return if super::russian(){ru}else{en};
        }
        if super::russian(){"Разделочная доска"}else{"Prep board"}
    }
    pub(super) fn held_package_goal123(&self,prefer_board:bool)->Option<((&'static str,&'static str),Object,Vec3)>{
        let k=&self.kitchen;
        let id=k.stock.held?;
        if prefer_board && self.stock_board_clear109(id){
            return Some((("Положи упаковку на доску","Set the package on the prep board"),Object::StockLanding,parked_point(id)));
        }
        let p=*PARCELS.get(id)?;
        let d=door(p);
        if k.doors[d]<=THRESHOLD[d]{
            let line=if d==0 {("Открой морозилку, чтобы вернуть упаковку","Open the freezer to return the package")}
                else{("Открой холодильник, чтобы вернуть упаковку","Open the fridge to return the package")};
            return Some((line,Object::Fridge(d),k.grip(d)));
        }
        if let Some(drawer)=p.drawer.filter(|&i|k.stock.slide[i]<=OPEN){
            if let Some(other)=(0..3).find(|&j|j!=drawer && k.stock.slide[j]>0.001){
                return Some((("Задвинь открытый ящик","Close the open drawer"),Object::FreezerTray(other),k.stock.grip(other)));
            }
            return Some((("Выдвини нужный ящик","Open the matching drawer"),Object::FreezerTray(drawer),k.stock.grip(drawer)));
        }
        Some((("Верни упаковку на место","Return the package to its spot"),Object::StockFood(id),k.stock.at(id,k.doors)))
    }

    pub(super) fn stock_carried_hint108(&self)->Option<&'static str>{
        if self.motion.is_some(){return None;}
        let ((ru,en),_,_)=self.held_package_goal123(true)?;
        Some(if super::russian(){ru}else{en})
    }
    pub(super) fn stock_label(&self,a:Action)->(&'static str,&'static str){
        use StockPrep::*;
        match (self.kitchen.stock.parked,a){
            (Some(Parked{stage:Sealed,..}),Action::Move)=>("Взять обратно","Pick back up"),
            (Some(Parked{stage:Open,..}),Action::Close)=>("Закрыть упаковку","Close the package"),
            (Some(Parked{stage:Open,..}),Action::Move)=>("Убрать, не используя","Clear without using"),
            (_,_) if self.kitchen.stock.held.is_some()=>("Положить на доску","Set on prep board"),
            (Some(Parked{id,stage:Sealed}),_)=>match id {
                0=>("Отвинтить крышку","Unscrew cap"),
                1=>("Открыть лоток","Flip carton open"),
                2=>("Снять фольгу","Peel foil lid"),
                3=>("Развернуть обёртку","Unwrap cheese"),
                4=>("Снять крышку","Remove tub lid"),
                7=>("Вскрыть лоток лапши","Peel noodle tray seal"),
                8=>("Развернуть шоколад","Unwrap chocolate"),
                9=>("Снять крышку с масла","Open butter tub"),
                10=>("Разрезать яблоко","Slice the apple"),
                11=>("Очистить апельсин","Peel the orange"),
                _=>("Открыть пакет","Tear open sachet"),
            },
            (Some(Parked{stage:Open,..}),_)=>("Добавить в запас","Add to stock"),
            _=>("Убрать упаковку","Clear empty package"),
        }
    }
    pub(super) fn stock_commit(&mut self,o:Object,a:Action){
        match o {
            Object::StockFood(i) if self.kitchen.stock.ready(i,self.kitchen.doors)=>{
                self.kitchen.stock.held=if self.kitchen.stock.held==Some(i){None}else{
                    if self.kitchen.stock.parked.is_some_and(|p|p.stage==StockPrep::Used){self.kitchen.stock.parked=None;}
                    Some(i)
                };
            }
            Object::StockLanding=>{
                if let Some(id)=self.kitchen.stock.held {
                    if !self.stock_board_clear109(id){return;}
                    self.kitchen.stock.held=None;
                    self.kitchen.stock.parked=Some(Parked{id,stage:StockPrep::Sealed});
                    self.sound("SoftTouch",LAND);
                }else if let Some(mut p)=self.kitchen.stock.parked{
                    match (p.stage,a){
                        (StockPrep::Sealed,Action::Move)=>{
                            self.kitchen.stock.parked=None;self.kitchen.stock.held=Some(p.id);
                        }
                        (StockPrep::Sealed,_)=>{p.stage=StockPrep::Open;self.kitchen.stock.parked=Some(p);}
                        (StockPrep::Open,Action::Close) if resealable144(p.id)=>{
                            p.stage=StockPrep::Sealed;
                            self.kitchen.stock.parked=Some(p);
                        }
                        (StockPrep::Open,Action::Move)=>{self.kitchen.stock.removed|=1<<p.id;self.kitchen.stock.parked=None;}
                        (StockPrep::Open,_)=>{
                            if let Some((quantity,ru,en))=self.kitchen.galley.snacks.stock_fridge_parcel(p.id){
                                p.stage=StockPrep::Used;self.kitchen.stock.parked=Some(p);
                                self.kitchen.stock.removed|=1<<p.id;
                                self.notice(if super::russian(){format!("{ru}: +{quantity} в запас рецептов")}
                                            else{format!("{en}: +{quantity} to recipe stock")});
                            }
                        }
                        (StockPrep::Used,_)=>{self.kitchen.stock.parked=None;}
                    }
                }
            }
            _=>{}
        }
    }
    #[cfg(feature="room-dev")]
    pub(super) fn verify_reseal144(){
        let mut stock=Stock::default();
        let doors=[0.,1.];
        for (bits,expected,label) in [(0,10,"Take an apple or orange"),(1<<10,11,"Take the orange"),(1<<11,10,"Take the apple")] {
            stock.removed=bits;
            assert_eq!(stock.smoothie_fruit112(doors),expected);
            assert_eq!(stock.fruit_prompt145(doors).1,label);
        }
        stock.removed=(1<<10)|(1<<11);
        assert_eq!(stock.smoothie_fruit112(doors),5);
        eprintln!("FRUIT145_OK paired / apple / orange / freezer");
        let mut r=Room::default();r.kitchen.doors[1]=1.;
        for i in [0,1,4,9]{
            r.kitchen.stock.parked=Some(Parked{id:i,stage:StockPrep::Open});
            assert!(r.stock_choices(Object::StockLanding).contains(&Action::Close));
            r.stock_commit(Object::StockLanding,Action::Close);
            assert!(r.kitchen.stock.parked.is_some_and(|p|p.id==i && p.stage==StockPrep::Sealed));
            r.stock_commit(Object::StockLanding,Action::Move);
            assert_eq!(r.kitchen.stock.held,Some(i));
            r.kitchen.stock.held=None;
        }
        r.kitchen.stock.parked=Some(Parked{id:2,stage:StockPrep::Open});
        assert!(!r.stock_choices(Object::StockLanding).contains(&Action::Close));
        eprintln!("STOCK144_RESEAL_OK four reusable closures, same package, foil cannot reseal");
    }
    pub(super) fn stock_draw(&self)->Draw{
        let s=&self.kitchen.stock;
        let doors=self.kitchen.doors;
        let m=self.motion.as_ref().filter(|m|matches!(m.action,Action::Inspect|Action::Move|Action::Close) &&
            matches!(m.object,Object::StockFood(_)|Object::StockLanding));
        let o=m.map(|m|m.object);
        let picking=if let Some(Object::StockFood(i))=o {s.held.is_none().then_some(i)}else{None};
        let i=s.held.or(picking).or(s.parked.map(|p|p.id));
        let mut out=Draw {
            state:[0.,s.removed as f32,doors[0],doors[1]],
            drawers:[s.slide[0]*TRAVEL,s.slide[1]*TRAVEL,s.slide[2]*TRAVEL,0.],
            transform:Mat4::IDENTITY,wrist:None,unpack:[0.;4],lid_pivot:Vec3::ZERO,
        };
        if let Some(i)=i {
            let p=PARCELS[i];
            let yaw=Quat::from_rotation_y(self.yaw);
            let carry=self.eye+yaw*(HAND+Vec3::Y*p.size.y*0.21);
            let from=s.at(i,doors);
            let drop=parked_point(i);
            let parked=s.parked.filter(|parked|parked.id==i && s.held.is_none() && picking.is_none());
            let mut grip=1.;
            let mut handling=super::HandSide::Left;
            let mut hand_at=None;
            let mut turn_amount=0.;
            let mut shrink=0.;
            let mut hide=false;
            let opened=parked.is_some_and(|p|p.stage!=StockPrep::Sealed);
            let emptied=parked.is_some_and(|p|p.stage==StockPrep::Used);
            let (at,turn)=if let Some(m)=m {
                let u=(m.time/m.duration).clamp(0.,1.);
                match m.object {
                    Object::StockFood(_) if picking.is_some()=>{
                        grip=smooth((u/0.34).clamp(0.,1.));
                        let t=smooth(((u-0.34)/0.66).clamp(0.,1.));
                        // Lead out of the shelf before raising or turning the package.
                        let clear=from+Vec3::X*0.17;
                        let at=from.lerp(clear,smooth((t/0.44).clamp(0.,1.))).lerp(carry,smooth(((t-0.38)/0.62).clamp(0.,1.)));
                        (at,Quat::IDENTITY.slerp(yaw,t))
                    }
                    Object::StockFood(_)=>{
                        let t=smooth((u/0.88).clamp(0.,1.));
                        let clear=from+Vec3::X*0.17;
                        let at=carry.lerp(clear,smooth((t/0.62).clamp(0.,1.))).lerp(from,smooth(((t-0.54)/0.46).clamp(0.,1.)));
                        grip=1.-0.25*smooth(((u-0.88)/0.12).clamp(0.,1.));
                        (at,yaw.slerp(Quat::IDENTITY,t))
                    }
                    Object::StockLanding if parked.is_none()=>{
                        let v=smooth((u/0.91).clamp(0.,1.));
                        (carry.lerp(drop,v)+Vec3::Y*(0.045*(std::f32::consts::PI*v).sin()),yaw.slerp(Quat::IDENTITY,v))
                    }
                    Object::StockLanding if m.action==Action::Move && !opened=>{
                        grip=smooth((u/0.34).clamp(0.,1.));
                        let v=smooth(((u-0.35)/0.65).clamp(0.,1.));
                        (drop.lerp(carry,v)+Vec3::Y*(0.04*(std::f32::consts::PI*v).sin()),Quat::IDENTITY.slerp(yaw,v))
                    }
                    Object::StockLanding=>{
                        handling=super::HandSide::Right;
                        grip=smooth((u.min(1.-u)/0.22).clamp(0.,1.));
                        let transfer=smooth(((u-0.25)/0.53).clamp(0.,1.));
                        if m.action==Action::Close && opened{
                            turn_amount=1.-transfer;
                            hand_at=Some(LAND+Vec3::Y*detached_y(i)+lid_motion(i,turn_amount));
                        }else if !opened{
                            turn_amount=transfer;
                            hand_at=Some(LAND+Vec3::Y*detached_y(i)+lid_motion(i,transfer));
                        } else {
                            if emptied || m.action==Action::Move {hide=u>0.84;}
                            else {shrink=transfer;}
                            hand_at=Some(LAND+vec3(0.02,p.size.y*0.76+0.07*transfer,0.04*transfer));
                        }
                        (drop,Quat::IDENTITY)
                    }
                    _=>(carry,yaw),
                }
            } else if let Some(u)=self.kitchen.session.and_then(|v|v.blend_pour112()).filter(|_|s.held.is_some()){
                let reach=smooth((u/0.47).clamp(0.,1.));
                let tilt=smooth(((u-0.35)/0.40).clamp(0.,1.));
                turn_amount=tilt;
                shrink=tilt;
                let end=vec3(-3.717,1.308,6.470);
                let drop=if i>=10 {0.21*tilt*tilt}else{0.};
                let above=carry.lerp(end,reach)+Vec3::Y*(0.089*(std::f32::consts::PI*reach).sin()-drop);
                (above,yaw.slerp(Quat::from_rotation_z(2.62*tilt),reach))
            } else if parked.is_some() {grip=0.;(drop,Quat::IDENTITY)} else {(carry,yaw)};
            if hide {return out;}
            out.state[0]=(i+1) as f32;
            let blend=self.kitchen.session.and_then(|s|s.blend_pour112()).unwrap_or(0.);
            out.unpack=[if opened{1.}else{turn_amount},if emptied{1.}else{shrink},blend,0.];
            let mut pivot=super::kitchen::fridge(p.p)+Vec3::Y*detached_y(i);
            if i==0{pivot.z-=p.size.z*0.19;}
            if i==1{pivot.x-=p.size.x*0.45;}
            out.lid_pivot=pivot;
            out.transform=Mat4::from_rotation_translation(turn,at)*Mat4::from_translation(-centre(p));
            let grasp=if picking.is_some(){from.lerp(at,grip)}else{at};
            let wrist=hand_at.map(|p|p+vec3(0.031,0.012,0.016))
                .unwrap_or(grasp+turn*vec3(-0.033,-p.size.y*0.36,-0.020));
            let relaxed=self.eye+yaw*vec3(0.26*handling.sign(),-0.44,-0.16);
            if grip>0.001{out.wrist=Some((relaxed.lerp(wrist,grip),yaw,grip,handling));}
        }
        out
    }
}

// Same local motion used by the shader, so the hand follows the part it manipulates.
fn lid_motion(i:usize,t:f32)->Vec3{
    let arc=0.052*(std::f32::consts::PI*t).sin();
    if i==1{vec3(-0.060*t,0.080*t,0.)}
    else{let offset=match i{0=>vec3(0.028,-0.151,-0.092),2=>vec3(-0.055,-0.070,0.100),
        3=>vec3(-0.046,-0.028,0.097),4=>vec3(-0.052,-0.067,0.104),7=>vec3(-0.042,-0.044,0.109),
        8=>vec3(-0.050,-0.069,0.103),9=>vec3(-0.052,-0.045,0.102),_=>vec3(-0.051,-0.018,0.110)};
        let p=smooth(((t-0.18)/0.82).clamp(0.,1.));
        let lift=0.026*smooth((t/0.20).clamp(0.,1.))*(1.-p);
        offset*p+Vec3::Y*(arc+lift)
    }
}
#[cfg(feature="room-dev")]
pub(super) fn qa_cycle(out:&std::path::Path){
    use Action::*;
    use Object::*;
    fn run(r:&mut Room,o:Object,a:Action){
        assert!(r.available(o).contains(&a),"stock QA unavailable");
        r.act(o,super::actions::Step::plain(a),r.settings.gesture);
        assert!(r.motion.is_some(),"stock QA no motion");
        for _ in 0..160 {r.tick(0.016);}
        assert!(r.motion.is_none(),"stock QA incomplete motion");
    }
    fn aim(r:&mut Room,at:Vec3,obj:Object){
        let v=(at-r.eye).normalize();
        r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
        assert!(r.target()==Some(obj),"stock scene ray missed the visual interaction");
    }
    let mut r=Room::default();
    for i in [8,9]{
        assert_eq!(r.kitchen.stock.at(i,[0.,0.]),r.kitchen.stock.at(i,[0.,1.]),"baking reserves are now fixed shelves");
        assert!(!r.kitchen.stock.ready(i,[0.,0.]));
        assert!(r.kitchen.stock.ready(i,[0.,1.]));
    }
    for i in 0..COUNT {
        let p=PARCELS[i];
        let d=door(p);
        let o=StockFood(i);
        assert!(r.available(o).is_empty());
        r.kitchen.doors[d]=1.;
        r.eye=super::kitchen::fridge(vec3(-2.43,1.58,4.23));
        if let Some(j)=p.drawer{
            assert!(r.available(o).is_empty());
            run(&mut r,FreezerTray(j),Open);
            assert!(r.available(Fridge(0)).is_empty(),"close interlock");
            assert!(r.kitchen.stock.slide[j]>OPEN);
            assert!(r.available(FreezerTray((j+1)%3)).is_empty(),"second drawer interlock");
        }
        r.eye=match i {
            3=>vec3(-2.42,1.58,4.16),
            4|5=>vec3(-2.53,1.58,3.99),
            6=>vec3(-2.53,1.58,3.65),
            7=>vec3(-2.46,1.58,4.27),
            8|9=>vec3(-2.43,1.58,4.13),
            _=>vec3(-2.42,1.58,3.99),
        };
        let point=r.kitchen.stock.at(i,r.kitchen.doors);aim(&mut r,point,o);
        let before=r.kitchen.galley.snacks.stock_qa_count(i);
        assert!(r.kitchen.stock.targets(r.kitchen.doors).any(|(target,at,_)|
            target==o && at.distance(r.kitchen.stock.at(i,r.kitchen.doors))<0.0001));
        run(&mut r,o,Inspect);
        assert_eq!(r.kitchen.stock.held,Some(i));
        assert!(!r.kitchen_hands_ready());
        assert_eq!(r.stock_draw().state[0],(i+1) as f32);
        if let Some(j)=p.drawer{assert!(r.kitchen.stock.drawer_box(j).is_some());}
        run(&mut r,o,Inspect);
        assert!(r.kitchen.stock.held.is_none());
        assert_eq!(r.kitchen.galley.snacks.stock_qa_count(i),before);
        run(&mut r,o,Inspect);
        let moved=r.stock_draw().transform.transform_point3(centre(p));
        assert!(moved.distance(r.eye)<0.8);
        r.eye=LAND+vec3(0.73,0.62,0.);
        aim(&mut r,LAND+Vec3::Y*0.035,StockLanding);
        run(&mut r,StockLanding,Inspect);
        assert!(r.kitchen.stock.held.is_none());
        assert!(r.kitchen.stock.parked.is_some_and(|p|p.stage==StockPrep::Sealed));
        assert_eq!(r.kitchen.galley.snacks.stock_qa_count(i),before);
        run(&mut r,StockLanding,Move);
        assert_eq!(r.kitchen.stock.held,Some(i));
        run(&mut r,StockLanding,Inspect);
        run(&mut r,StockLanding,Inspect);
        assert_eq!(r.stock_draw().unpack,[1.,0.,0.,0.]);
        assert_eq!(r.kitchen.galley.snacks.stock_qa_count(i),before);
        run(&mut r,StockLanding,Inspect);
        assert_eq!(r.stock_draw().unpack,[1.,1.,0.,0.]);
        assert!(r.kitchen.stock.held.is_none());
        assert!(r.available(o).is_empty());
        assert_eq!(r.kitchen.galley.snacks.stock_qa_count(i),before+if i==2{1}else{2});
        if let Some(j)=p.drawer{
            r.eye=super::kitchen::fridge(vec3(-2.43,1.58,4.23));
            run(&mut r,FreezerTray(j),Close);
            assert!(r.kitchen.stock.lower_clear());
        }
        r.eye=LAND+vec3(0.73,0.62,0.);
        run(&mut r,StockLanding,Inspect);
        assert!(r.kitchen.stock.parked.is_none());
        r.kitchen.doors[d]=0.;
        r.tick(0.016);
        assert!(r.available(o).is_empty());
        assert_eq!(r.kitchen.stock.removed & (1<<i),0);
    }
    std::fs::write(out.join("fridge-stock-87-actions.txt"),
        "Twelve foods including fresh apple and orange: native pickup/return, sealed board placement / pickup, visible opening state, one measured ingredient credit, empty package and clear.\n").expect("stock QA report");
    qa_trays263(out);
}

#[cfg(feature="room-dev")]
pub(super) fn qa_view(r:&mut Room,mode:&str){
    // Kitchen107 model QA: independent state fixtures; gameplay actions remain
    // exercised by qa_cycle (including visual raycast, opening and stock credits).
    if let Some(id)=mode.strip_prefix("board178-held:").and_then(|s|s.parse::<usize>().ok()).filter(|id|*id<COUNT){
        r.kitchen.stock.held=Some(id);
        assert!(r.stock_board_preview109().is_some(),"board QA candidate cannot be placed");
        return;
    }
    if mode=="food107-stock" {
        r.kitchen.doors=[0.,1.];
        return;
    }
    if let Some(j)=mode.strip_prefix("food107-drawer:").and_then(|n|n.parse::<usize>().ok()).filter(|j|*j<3){
        r.kitchen.doors=[1.,0.];
        r.kitchen.stock.slide=std::array::from_fn(|i|if i==j{1.}else{0.});
        return;
    }
    if let Some((state,id))=mode.strip_prefix("food107-").and_then(|v|v.split_once(':')){
        if let Some(i)=id.parse::<usize>().ok().filter(|i|*i<COUNT){
            let stage=match state {
                "sealed"=>Some(StockPrep::Sealed),
                "open"=>Some(StockPrep::Open),
                "used"=>Some(StockPrep::Used),
                _=>None,
            };
            if let Some(stage)=stage {
                r.kitchen.stock.held=None;
                r.kitchen.stock.parked=Some(Parked{id:i,stage});
                if stage==StockPrep::Used{r.kitchen.stock.removed|=1<<i;}
                return;
            }
        }
    }
    match mode {
        "stock-full"=>r.kitchen.doors=[0.,1.],
        "stock-open"|"stock-used"=>{
            if r.kitchen.stock.parked.is_none(){
                r.kitchen.stock.held=Some(8);
                r.stock_commit(Object::StockLanding,Action::Inspect);
                r.stock_commit(Object::StockLanding,Action::Inspect);
                if mode=="stock-used"{r.stock_commit(Object::StockLanding,Action::Inspect);}
            }
        }
        "freezer-open"=>{r.kitchen.doors=[1.,0.]; r.kitchen.stock.slide=[1.,0.,0.];}
        "freezer-bottom"=>{r.kitchen.doors=[1.,0.]; r.kitchen.stock.slide=[0.,0.,1.];}
        "freezer-midway"=>{r.kitchen.doors=[1.,0.]; r.kitchen.stock.slide=[0.52,0.,0.];}
        "freezer-ice"=>{r.kitchen.doors=[1.,0.]; r.kitchen.stock.slide=[0.,1.,0.];}
        _=>{}
    }
}
#[cfg(feature="room-dev")]
pub(super) fn qa_camera(mode:&str)->Option<(Vec3,Vec3)>{
    match mode {
        "stock-full"=>Some((vec3(-1.87,1.63,4.14),vec3(-3.33,1.43,3.87))),
        "stock-open"|"stock-used"=>Some((vec3(-2.91,1.40,6.72),LAND+Vec3::Y*0.045)),
        "freezer-open"|"freezer-ice"|"freezer-bottom"|"freezer-midway"=>Some((vec3(-2.10,0.93,4.04),vec3(-3.22,0.41,3.87))),
        _=>None,
    }
}


impl Room {
    /// Typed package-stage semantics for the interaction wheel; no translated strings.
    pub(super) fn stock_wheel_icon167(&self,a:Action)->super::super::icons::Icon {
        use super::super::icons::Icon as I;
        match (self.kitchen.stock.held,self.kitchen.stock.parked,a) {
            (_,_,Action::Close)=>I::WkPackageSeal,
            (Some(_),_,_)=>I::WkIngredientIn,
            (_,Some(Parked{stage:StockPrep::Sealed,..}),Action::Move)=>I::WkDishTake,
            (_,Some(Parked{stage:StockPrep::Sealed,id:10}),_)=>I::WkSlice,
            (_,Some(Parked{stage:StockPrep::Sealed,id:11}),_)=>I::WkCitrus,
            (_,Some(Parked{stage:StockPrep::Sealed,..}),_)=>I::WkPackageOpen,
            (_,Some(Parked{stage:StockPrep::Open,..}),Action::Move)=>I::WkClear,
            (_,Some(Parked{stage:StockPrep::Open,..}),_)=>I::WkIngredientIn,
            _=>I::WkClear,
        }
    }
}



#[cfg(feature="room-dev")]
fn qa_trays263(out:&std::path::Path){
    use eframe::egui::{self,Event,Key,Modifiers,RawInput};
    use Action::*;
    use Object::*;
    fn look(r:&mut Room,o:Vec3,p:Vec3){
        r.eye=o;
        let n=(p-o).normalize();r.yaw=(-n.x).atan2(-n.z);r.pitch=n.y.asin();
    }
    // Use the measured native target volumes, not the outside hand-animation
    // anchor. Centre + interior samples on the real metal/see-through glass
    // only; every candidate still goes through ordinary nearest-hit aiming.
    fn physical(r:&mut Room,eye:Vec3,tray:usize)->bool{
        let target=Object::FreezerTray(tray);
        let surfaces:Vec<_>=r.kitchen.stock.targets(r.kitchen.doors)
            .filter(|(obj,_,_)|*obj==target).collect();
        for (_,center,half) in surfaces {
            for (dy,dz) in [(0.,0.),(-0.55,0.),(0.55,0.),(0.,0.48),(0.,-0.48),
                            (-0.56,0.58),(-0.56,-0.58),(0.5,0.66),(0.5,-0.66)]{
                let p=center+vec3(0.,half.y*dy,half.z*dz);
                look(r,eye,p);
                if r.target()==Some(target){return true;}
            }
        }
        false
    }
    fn e(r:&mut Room){
        let ctx=egui::Context::default();
        let rect=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1100.,710.));
        let _=ctx.run(RawInput{events:vec![Event::Key{key:Key::E,physical_key:Some(Key::E),
            pressed:true,repeat:false,modifiers:Modifiers::NONE}],..Default::default()},
            |cx|cx.input(|i|r.compact_interaction_input(i,rect)));
    }
    fn settle(r:&mut Room){for _ in 0..140{r.tick(0.016);}assert!(r.motion.is_none());}
    let mut cases=0;
    for (ii,eye) in [vec3(-2.43,1.58,4.23),vec3(-2.41,1.58,3.84)].into_iter().enumerate() {
        for d in 0..3{
            let mut r=Room::default();r.has_resident=false;
            let o=FreezerTray(d);
            let p=r.kitchen.stock.grip(d);
            let code=|r:&Room|match r.target(){
                Some(FreezerTray(j))=>j as i32,
                Some(Fridge(j))=>10+j as i32,
                Some(StockFood(j))=>20+j as i32,
                Some(Solid)=>90,
                Some(_)=>99,
                None=>-1,
            };
            look(&mut r,eye,p);
            assert!(r.walkable(eye),"tray stance {ii} is not walkable");
            assert!(r.available(o).is_empty() && r.target()!=Some(o));
            r.kitchen.doors[0]=THRESHOLD[0]-0.01;
            assert!(r.available(o).is_empty() && r.target()!=Some(o));
            r.kitchen.doors[0]=1.;
            // In this ordinary standing stance the closed upper door covers
            // the middle tray's upper metal edge. Keep it as a negative test,
            // not as a reason to bypass a real occluder.
            if d==1 && ii==0{
                assert!(r.target()==Some(Fridge(1)),"upper leaf occlusion must remain truthful");
            }
            // Comparing the same actual metal lip in all three positions
            // requires the upper leaf open. The lower door gate was checked
            // above separately, with that upper leaf shut.
            r.kitchen.doors[1]=1.;
            assert!(r.walkable(eye) && r.available(o)==[Open] && physical(&mut r,eye,d),
                "drawer {d} stance {ii} shut physical aim actual code {}",code(&r));
            e(&mut r);settle(&mut r);
            assert!(r.kitchen.stock.slide[d]>OPEN);
            assert!(r.available(Fridge(0)).is_empty() && r.available(FreezerTray((d+1)%3)).is_empty());
            assert!(r.walkable(eye) && r.available(o)==[Close] && physical(&mut r,eye,d),
                "drawer {d} stance {ii} open physical aim actual code {}",code(&r));
            e(&mut r);settle(&mut r);
            assert!(r.kitchen.stock.lower_clear());
            r.kitchen.stock.slide[d]=0.52;
            assert!(r.walkable(eye) && r.available(o)==[Close] && physical(&mut r,eye,d),
                "drawer {d} stance {ii} partial physical aim actual code {}",code(&r));
            assert!(r.available(FreezerTray((d+1)%3)).is_empty() && r.available(Fridge(0)).is_empty());
            for (i,p) in PARCELS.iter().enumerate().filter(|(_,p)|p.drawer==Some(d)){
                let _=p;
                assert!(r.available(StockFood(i)).is_empty());
                assert!(!r.kitchen.stock.targets(r.kitchen.doors).any(|(o,_,_)|o==StockFood(i)));
            }
            e(&mut r);settle(&mut r);
            assert!(r.kitchen.stock.lower_clear());cases+=1;
        }
    }
    for (k,eye) in [vec3(-2.53,1.58,3.65),vec3(-2.67,1.58,4.07)].into_iter().enumerate(){
        let mut r=Room::default();r.has_resident=false;r.kitchen.doors[0]=1.;r.kitchen.stock.slide[2]=1.;
        let id=6;let p=r.kitchen.stock.at(id,r.kitchen.doors);
        look(&mut r,eye,p);
        assert!(r.walkable(eye) && r.target()==Some(StockFood(id)),"greens original and close near side ray {k}");
        let count=r.kitchen.galley.snacks.stock_qa_count(id);
        e(&mut r);settle(&mut r);assert_eq!(r.kitchen.stock.held,Some(id));
        look(&mut r,eye,p);
        assert!(r.target()==Some(StockFood(id)) && r.available(StockFood(id))==[Inspect]);
        e(&mut r);settle(&mut r);assert!(r.kitchen.stock.held.is_none());
        assert_eq!(r.kitchen.galley.snacks.stock_qa_count(id),count);
    }
    std::fs::write(out.join("freezer263-native.txt"),format!("PASS {cases} actual native E closed→open→close and partial→close routes, 3 drawers from 2 walkable stances, closed/partial door guards, blocked second drawer & door, no partial stock exposure, and greens pickup + exact return from 2 stances.")).unwrap();
}
