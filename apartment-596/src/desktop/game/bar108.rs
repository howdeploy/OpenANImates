//! Optional manual top-up at the real bar glass. Ordinary ice, garnish and
//! measured pour use their physical animations with a single E.
use super::*;

pub(super) fn owns(t:Task)->bool{t==Pour}

#[derive(Clone,Copy,Default)]
struct Input {
    held:bool, delta:egui::Vec2, confirm:bool, cancel:bool,
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Result108 {Pending,Finish,Cancel}

fn play(game:&mut Session,i:Input)->Result108{
    if i.cancel{return Result108::Cancel;}
    if i.confirm{return Result108::Finish;}
    if i.held{game.drag(i.delta,egui::Vec2::ZERO);}
    if game.amount>=1.{Result108::Finish}else{Result108::Pending}
}

impl Room {
    fn bar108_commit(&mut self,game:Session,result:Result108){
        if result!=Result108::Finish || self.motion.is_some()
            || !self.available(game.object).contains(&game.action){return;}
        self.act(game.object,actions::Step::plain(game.action),self.settings.gesture);
    }

    pub(super) fn bar108_view(&mut self,ui:&mut egui::Ui,rect:Rect,matrix:Mat4,mut game:Session){
        let s=(rect.width()/700.).min(rect.height()/440.).clamp(0.67,1.11);
        let input=ui.ctx().input(|i| Input{
            held:i.pointer.primary_down() && i.pointer.interact_pos().is_some_and(|p|rect.contains(p)),
            delta:i.pointer.delta()/s,
            confirm:i.key_pressed(Key::Enter),
            cancel:i.key_pressed(Key::Escape),
        });
        let result=play(&mut game,input);
        if result!=Result108::Pending {
            self.kitchen.session=None;
            self.bar108_commit(game,result);
            return;
        }
        self.kitchen.session=Some(game);
        let p=ui.painter().with_clip_rect(rect);
        prep_keys118(self,&p,rect,if russian(){
            "Зажми ЛКМ и потяни вправо · Enter  Налить · Esc  Отмена"
        }else{"Hold LMB and drag right · Enter  Pour · Esc  Cancel"});
        if self.show_interaction_hints {
            if let Some(at)=self.drink_prompt_anchor108(game.object){
                let caption=if russian(){"Наклонить"}else{"Tilt"};
                super::super::wheel::world_hint108(&p,rect,matrix,at,caption,1.);
            }
        }
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify(){
    use super::super::beverages::{self,MIXED};
    use Object::{BarFlavor,Beverage};
    use Action::{Inspect,On,Move};

    fn aim(r:&mut Room,at:Vec3){
        let v=(at-r.eye).normalize();
        r.yaw=(-v.x).atan2(-v.z);r.pitch=v.y.asin();
    }
    fn finish(r:&mut Room){
        for _ in 0..170{r.tick(0.016);}
        assert!(r.motion.is_none());
    }
    let mut r=Room::default();
    r.eye=vec3(-2.50,1.58,4.00);
    r.kitchen_choice(BarFlavor(0),Inspect);
    assert!(r.kitchen.session.is_none() && r.motion.is_none());
    r.kitchen.doors[0]=1.;
    r.kitchen.stock.slide[1]=1.;
    aim(&mut r,kitchen::fridge(vec3(-3.085,0.378,4.438)));
    assert!(r.target()==Some(BarFlavor(0)));
    r.kitchen_choice(BarFlavor(0),Inspect);
    assert!(r.kitchen.session.is_none() && r.motion.is_some());
    finish(&mut r);
    assert_eq!(r.kitchen.beverages.flavor_hand,Some(0));
    r.eye=vec3(-2.63,1.58,8.31);
    aim(&mut r,beverages::centre(MIXED));
    r.kitchen_choice(Beverage(MIXED),Inspect);
    assert!(r.kitchen.session.is_none() && r.motion.is_some());
    finish(&mut r);
    assert!(r.kitchen.beverages.flavor_hand.is_none() && r.flavor_pose().0[1]>0.5);

    r.kitchen.beverages.held=Some(8);
    r.kitchen_choice(Beverage(MIXED),On);
    assert!(r.motion.is_some() && r.kitchen.session.is_none());
    finish(&mut r);
    assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[2],1);

    r.kitchen_choice(Beverage(MIXED),Move);
    let mut pour=r.kitchen.session.take().expect("optional manual top-up");
    let p=Input{held:true,delta:vec2(40.,0.),..Input::default()};
    assert!(play(&mut pour,p)==Result108::Pending);
    assert!(pour.bar_tilt_preview108()>0. && r.kitchen.beverages.cookbook_drink_stock()[2]==1);
    let cancel=Input{confirm:true,cancel:true,..Input::default()};
    assert!(play(&mut pour,cancel)==Result108::Cancel);
    r.bar108_commit(pour,Result108::Cancel);
    assert!(r.motion.is_none() && r.kitchen.beverages.cookbook_drink_stock()[2]==1);
    r.kitchen_choice(Beverage(MIXED),Move);
    let mut pour=r.kitchen.session.take().expect("top-up restart");
    assert!(play(&mut pour,Input{held:true,delta:vec2(120.,0.),..Input::default()})==Result108::Finish);
    r.bar108_commit(pour,Result108::Finish);
    finish(&mut r);
    assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[2],3);
    eprintln!("BAR108_OK direct physical ice and garnish, direct 60 mL, optional real tilt, preserved stock on cancellation");
}

#[cfg(feature="room-dev")]
pub(super) fn verify_swap182() {
    use super::super::beverages::{self, MIXED};
    use Object::{BarFlavor,Beverage};
    use Action::Inspect;
    use super::Vec3;
    let aim=|r:&mut Room,at:Vec3| {
        let ray=(at-r.eye).normalize_or_zero();
        r.yaw=(-ray.x).atan2(-ray.z); r.pitch=ray.y.asin();
    };
    let settle=|r:&mut Room| { for _ in 0..170 {r.tick(0.016);} assert!(r.motion.is_none()); };
    for (i,z) in [(1,8.097),(2,8.152)] {
        let mut r=Room::default();
        let wedge=r.flavor_origin(i)+Vec3::Y*0.006;
        assert!((wedge-vec3(-3.694,0.950,z)).length()<0.000002,"garnish model target diverged");
        // Test without shooting the ray through the adjacent glass.
        let z=if i==1 {7.89} else {8.45};
        let mut reachable=false;
        for eye in [vec3(-2.63,1.58,z),vec3(-2.71,1.58,z),
                    vec3(-2.63,1.58,7.85),vec3(-2.52,1.58,8.52)] {
            if !r.walkable(eye){continue;}
            r.eye=eye;aim(&mut r,wedge);
            if r.target()==Some(BarFlavor(i)){reachable=true;break;}
        }
        assert!(reachable,"garnish no longer ray-targetable from the open counter side");
        r.kitchen_choice(BarFlavor(i),Inspect);
        assert!(r.motion.is_some());settle(&mut r);
        assert_eq!(r.kitchen.beverages.flavor_hand,Some(i));
        let glass=beverages::centre(MIXED);
        assert!((glass.z-8.140).abs()<0.000002);
        r.eye=vec3(-2.63,1.58,8.14);
        assert!(r.walkable(r.eye));
        aim(&mut r,glass);
        assert!(r.target()==Some(Beverage(MIXED)));
        r.kitchen_choice(Beverage(MIXED),Inspect);
        assert!(r.motion.is_some());settle(&mut r);
        assert_eq!(r.kitchen.beverages.flavor_hand,None);
        assert!((r.flavor_pose().0[2]-i as f32).abs()<0.002);
    }
    eprintln!("COUNTER182_RAY_OK moved glass, lime and lemon, real pick/add actions");
}
