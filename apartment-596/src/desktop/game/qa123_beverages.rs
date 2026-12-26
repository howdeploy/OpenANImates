//! Native beverage matrix: real target rays, compact E, wheel and raw mouse events.
use super::*;
use super::super::beverages::{self as bottles, MIXED, RACK_HOME108};
use egui::{Event, Modifiers, PointerButton, RawInput};

struct Driver {
    ctx: egui::Context,
    time: f64,
    pointer: Pos2,
}
impl Default for Driver {
    fn default() -> Self {
        Self { ctx: egui::Context::default(), time: 0., pointer: Pos2::new(400., 300.) }
    }
}
impl Driver {
    fn frame(&mut self, r: &mut Room, events: Vec<Event>) {
        self.time += 0.016;
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(960., 600.));
        let raw = RawInput {
            screen_rect: Some(rect), predicted_dt: 0.016, time: Some(self.time), events,
            ..Default::default()
        };
        let _ = self.ctx.run(raw, |ctx| {
            let modal = r.prep_input(ctx, true);
            if r.wheel.is_none() && !modal {
                ctx.input(|i| {
                    if !r.held_drink_primary119(i) {
                        r.compact_interaction_input(i, rect);
                    }
                });
            }
            // As in the game, radial/menu gestures use a UI pass. No GL render.
            let eye = r.eye;
            egui::CentralPanel::default().show(ctx, |ui| {
                if r.kitchen.session.is_some() && !r.kitchen.galley.recipe_hud.picking {
                    r.prep_view(ui, rect, Mat4::IDENTITY);
                }
                if r.wheel.is_some() { r.hud(ui, rect, true, true, eye, Mat4::IDENTITY); }
            });
        });
        r.tick(0.016);
    }
    fn key(&mut self, r: &mut Room, key: Key) {
        for pressed in [true, false] {
            self.frame(r, vec![Event::Key {
                key, physical_key: Some(key), pressed, repeat: false, modifiers: Modifiers::NONE
            }]);
        }
    }
    fn mouse(&mut self, r: &mut Room, pressed: bool) {
        self.frame(r, vec![Event::PointerMoved(self.pointer), Event::PointerButton {
            pos: self.pointer, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE
        }]);
    }
    fn wait(&mut self, r: &mut Room, ticks: usize) {
        for _ in 0..ticks { self.frame(r, vec![]); }
    }
    fn settle(r: &mut Room) {
        for _ in 0..215 {
            if r.motion.is_none() { break; }
            r.tick(0.016);
        }
        assert!(r.motion.is_none(), "beverage action failed to settle");
    }
    #[track_caller]
    fn action(&mut self, r: &mut Room, o: Object, a: Action) {
        let label=|obj:Option<Object>|match obj {
            Some(Object::Fridge(i))=>["freezer","fridge"].get(i).copied().unwrap_or("fridge (other)"),
            Some(Object::FridgeFood)=>"vegetables",
            Some(Object::Stove)=>"pot control",
            Some(Object::Resident)=>"resident",
            Some(Object::Soup)=>"soup bowl",
            Some(Object::Kitchen)=>"kitchen",
            Some(Object::Solid)=>"solid obstacle",
            Some(Object::DiningChair(_))=>"dining chair",
            Some(Object::DiningTable|Object::Station(galley::TABLE))=>"dining table",
            Some(Object::Station(galley::SINK))=>"sink",
            Some(Object::Station(_))=>"station (other)",
            Some(Object::Beverage(_))=>"beverage",
            Some(Object::StockFood(_))=>"stock package",
            Some(_)=>"other object",
            None=>"(none)",
        };
        let (raw,_)=r.aim(true);
        assert!(r.target()==Some(o),
            "wrong ray for {}: expected {}, target {}, raw {}, eye={:?}, resident={:?}, soup={:?}",
            a.label(),label(Some(o)),label(r.target()),label(raw),r.eye,r.resident.position,r.kitchen.phase);
        assert!(r.actions(o).iter().any(|c| c.action == a), "missing {}", a.label());
        self.key(r, Key::E);
        if r.wheel == Some(o) {
            let ix = r.actions(o).iter().position(|c| c.action == a).unwrap();
            self.key(r, [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5,
                Key::Num6, Key::Num7, Key::Num8, Key::Num9][ix]);
        }
        assert!(r.wheel.is_none(), "wheel remained after {}", a.label());
    }
}

fn look(r: &mut Room, eye: Vec3, at: Vec3) {
    r.eye = eye;
    let d = (at-eye).normalize();
    r.yaw = (-d.x).atan2(-d.z);
    r.pitch = d.y.asin();
}

fn counter_ray(r: &mut Room, at: Vec3, accept: impl Fn(&Room)->bool, context: &str) {
    for dz in [0., -0.16, 0.16, -0.32, 0.32, -0.51, 0.51] {
        for x in [-2.54, -2.64, -2.36, -2.76] {
            let eye = vec3(x, 1.58, at.z+dz);
            if !r.walkable(eye) { continue; }
            look(r, eye, at);
            if accept(r) { return; }
        }
    }
    panic!("no player-height kitchen ray: {context}, at={at:?}");
}

fn tea_stage(r: &Room) -> Option<TeaStage> {
    r.kitchen.session.and_then(|s| s.tea).map(|t| t.stage)
}

fn aim_prep(r: &mut Room, at: Vec3, label: &str) {
    counter_ray(r, at, Room::spatial_prep_hint, label);
}

fn tea_at(r: &Room, stage: TeaStage) -> Vec3 {
    let s = r.kitchen.session.expect("tea session");
    assert_eq!(tea_stage(r), Some(stage));
    // Switch's prompt is near the power button while its ray uses the kettle
    // target volume. Docking and water fill instead use their exact anchors.
    if stage == SwitchKettle { return r.kitchen.galley.point(galley::KETTLE); }
    s.brew_point(r)
}

fn tea_press(d: &mut Driver, r: &mut Room, stage: TeaStage, after: TeaStage) {
    let at = tea_at(r, stage);
    aim_prep(r, at, &format!("{stage:?}"));
    d.key(r, Key::E);
    assert_eq!(tea_stage(r), Some(after));
}

fn tea_hold(d: &mut Driver, r: &mut Room, stage: TeaStage, after: TeaStage) {
    let at = tea_at(r, stage);
    aim_prep(r, at, &format!("{stage:?}"));
    d.mouse(r, true);
    d.wait(r, 28);
    assert_eq!(tea_stage(r), Some(stage));
    assert!(r.kitchen.session.unwrap().amount > 0., "{stage:?} never flowed");
    d.mouse(r, false);
    let paused = r.kitchen.session.unwrap().amount;
    d.wait(r, 6);
    assert_eq!(paused, r.kitchen.session.unwrap().amount, "{stage:?} must stop on release");
    d.mouse(r, true);
    for _ in 0..205 {
        if tea_stage(r) != Some(stage) { break; }
        d.wait(r, 1);
    }
    d.mouse(r, false);
    assert_eq!(tea_stage(r), Some(after));
}

fn finish_wash146(r:&mut Room,d:&mut Driver) {
    assert_eq!(r.kitchen.galley.dirty,1);
    let at=r.kitchen.galley.point(galley::SINK);
    look(r,vec3(-2.66,1.58,5.615),at);
    d.action(r,Object::Station(galley::SINK),Action::Inspect);
    assert!(r.kitchen.session.is_some());
    d.key(r,Key::Enter);
    Driver::settle(r);
    for _ in 0..85 {r.tick(0.016);}
    assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(0,1));
}
pub(super) fn tea_matrix() {
    for blend in 0..3 {
        let mut r = Room::default();
        let mut d = Driver::default();
        let packet = Object::Tea(blend);
        counter_ray(&mut r, kitchen::tea_point(blend), |r| r.target() == Some(packet), "tea packet");
        d.action(&mut r, packet, Action::Inspect);
        assert_eq!(tea_stage(&r), Some(TakeKettle));
        // The sink cannot claim the pending tea step before taking the kettle.
        if blend == 0 {
            let at = r.kitchen.galley.point(galley::SINK);
            look(&mut r, vec3(-2.54, 1.58, at.z), at);
            assert!(!r.spatial_prep_hint());
            d.key(&mut r, Key::Escape);
            assert!(r.kitchen.session.is_none());
            assert_eq!(r.kitchen.cups, [false;2]);
            counter_ray(&mut r, kitchen::tea_point(blend), |r| r.target() == Some(packet), "restart tea packet");
            d.action(&mut r, packet, Action::Inspect);
        }
        tea_press(&mut d, &mut r, TakeKettle, CarryToSink);
        tea_press(&mut d, &mut r, CarryToSink, Water);
        tea_hold(&mut d, &mut r, Water, TakeFilled);
        tea_press(&mut d, &mut r, TakeFilled, ReturnKettle);
        tea_press(&mut d, &mut r, ReturnKettle, SwitchKettle);
        d.wait(&mut r, 54);
        assert_eq!(r.kitchen.galley.kettle, 0.);
        tea_press(&mut d, &mut r, SwitchKettle, Unwrap);
        assert!(r.kitchen.galley.kettle > 0.);
        tea_press(&mut d, &mut r, Unwrap, CarryLeaves);
        tea_press(&mut d, &mut r, CarryLeaves, Leaves);
        let at = tea_at(&r, Leaves);
        aim_prep(&mut r, at, "add leaves");
        d.key(&mut r, Key::E);
        for _ in 0..330 {
            if tea_stage(&r) == Some(TakeHot) { break; }
            d.wait(&mut r, 1);
        }
        assert_eq!(tea_stage(&r), Some(TakeHot));
        tea_press(&mut d, &mut r, TakeHot, CarryHot);
        tea_press(&mut d, &mut r, CarryHot, Fill);
        tea_hold(&mut d, &mut r, Fill, Steep);
        d.wait(&mut r, 195);
        let at = tea_at(&r, Steep);
        aim_prep(&mut r, at, "serve tea");
        d.key(&mut r, Key::E);
        assert!(r.kitchen.session.is_none() && r.motion.is_some());
        Driver::settle(&mut r);
        for _ in 0..220 { r.tick(0.016); }
        assert_eq!(r.kitchen.cups, [true;2]);
        assert_eq!(r.kitchen.infusions, 1);
        assert_eq!(r.kitchen.blend, blend);
        assert_eq!(r.kitchen.galley.kettle, 0.);
        for i in [4,5] {
            let cup=Object::Tea(i);
            counter_ray(&mut r,kitchen::tea_point(i),|r|r.target()==Some(cup),"served tea");
            d.action(&mut r,cup,Action::Inspect);
            Driver::settle(&mut r);
            assert!(!r.kitchen.cups[i-4]);
        }
        assert!(r.kitchen.choices(Object::Tea(3)).contains(&Action::Inspect));
        eprintln!("TEA146_OK blend={blend} two cups emptied, pot reusable");
    }
    eprintln!("TEA123_NATIVE_OK three packets, real kettle/tap/dock/heat/pot/serve, LMB release and Esc restart");
}

fn coffee_matrix() {
    let machine = Object::Station(galley::MACHINE);
    let frother = Object::Appliance(Tool::Frother);
    for (drink,top_up) in [(Action::Inspect,false),(Action::On,false),(Action::Inspect,true)] {
        let mut r = Room::default();
        let mut d = Driver::default();
        let machine_at = r.kitchen.galley.point(galley::MACHINE);
        counter_ray(&mut r, machine_at, |r| r.target() == Some(machine), "coffee machine");
        d.action(&mut r, machine, drink);
        assert!(r.kitchen.session.is_some_and(|s| s.task == Beans && s.choice == 0 && s.action == drink));
        let cup_at = r.kitchen.session.unwrap().brew_point(&r);
        aim_prep(&mut r, cup_at, "place espresso cup");
        d.key(&mut r, Key::E);
        assert_eq!(r.kitchen.galley.coffee, 0.);
        d.wait(&mut r, 34);
        assert!(r.kitchen.session.is_some_and(|s| s.choice == 1));
        aim_prep(&mut r, machine_at, "brew coffee");
        d.key(&mut r, Key::E);
        assert!(r.kitchen.session.is_none() && r.motion.is_some());
        Driver::settle(&mut r);
        for _ in 0..415 { r.tick(0.016); }
        assert_eq!(r.kitchen.galley.coffee, 5.);
        assert_eq!(r.kitchen.galley.latte, drink == Action::On);
        if top_up {
            let at = Tool::Frother.control();
            counter_ray(&mut r, at, |r| r.target() == Some(frother), "milk frother");
            assert!(!r.available(frother).contains(&Action::On), "idle frother cannot add foam");
            d.action(&mut r, frother, Action::Inspect);
            assert!(r.kitchen.session.is_some_and(|s| s.task == Milk), "E starts milk preparation");
            aim_prep(&mut r, at, "froth milk");
            d.mouse(&mut r, true);
            d.wait(&mut r, 29);
            d.mouse(&mut r, false);
            assert!(r.kitchen.session.is_none(), "LMB completes the milk gesture");
            Driver::settle(&mut r);
            assert!(r.kitchen.galley.appliances.running(Tool::Frother));
            for _ in 0..249 { r.tick(0.016); }
            assert!(r.kitchen.galley.appliances.ready(Tool::Frother));
            counter_ray(&mut r, at, |r| r.target() == Some(frother), "ready milk frother");
            d.action(&mut r, frother, Action::On);
            Driver::settle(&mut r);
            assert!(r.kitchen.galley.latte, "frother must top up brewed espresso");
        }
        counter_ray(&mut r,machine_at,|r|r.target()==Some(machine),"finished coffee cup");
        d.action(&mut r,machine,Action::Inspect);
        Driver::settle(&mut r);
        assert_eq!(r.kitchen.galley.coffee,0.);
        finish_wash146(&mut r,&mut d);
        eprintln!("COFFEE146_OK latte={} foam={top_up} consumed and washed",drink==Action::On);
    }
    eprintln!("COFFEE123_NATIVE_OK espresso/latte options, cup placement/extraction and milk top-up");
}

fn gin_matrix() {
    use Action::*;
    use Object::{BarFlavor, Beverage, BeverageSpot, FreezerTray, Fridge};
    let mut r = Room::default();
    let mut d = Driver::default();
    let fridge = kitchen::ROOM_FRIDGE_PROBE;
    let bar = vec3(-2.63,1.58,8.31);
    let glass = Beverage(MIXED);
    let grip = r.kitchen.grip(1);
    look(&mut r, fridge, grip);
    d.action(&mut r, Fridge(1), Open);
    Driver::settle(&mut r);
    assert!(r.kitchen.doors[1] > 0.99);
    let stock = r.kitchen.beverages.cookbook_drink_stock();
    for (i, id, action, dose) in [(0,5,On,1),(1,4,Move,2)] {
        look(&mut r, fridge, bottles::centre(id));
        d.action(&mut r, Beverage(id), TakeCup);
        Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.held, Some(id));
        look(&mut r, bar, bottles::centre(MIXED));
        d.action(&mut r, glass, action);
        if action == Move {
            assert!(r.kitchen.session.is_some_and(|s| s.task == Pour));
            let before = r.kitchen.beverages.cookbook_drink_stock();
            d.pointer = Pos2::new(400.,300.);
            d.mouse(&mut r, true);
            d.pointer.x += 22.;
            d.frame(&mut r, vec![Event::PointerMoved(d.pointer)]);
            assert!(r.kitchen.session.is_some_and(|s| s.amount > 0. && s.amount < 1.));
            d.key(&mut r, Key::Escape);
            d.mouse(&mut r, false);
            assert!(r.kitchen.session.is_none() && r.motion.is_none());
            assert_eq!(r.kitchen.beverages.cookbook_drink_stock(), before);
            d.action(&mut r, glass, action);
            d.pointer = Pos2::new(400.,300.);
            d.mouse(&mut r, true);
            d.pointer.x += 155.;
            d.frame(&mut r, vec![Event::PointerMoved(d.pointer)]);
            d.mouse(&mut r, false);
            assert!(r.kitchen.session.is_none());
        }
        Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[i], stock[i]-dose);
        let rack = r.beverage_base109(RACK_HOME108).expect("held bottle socket");
        let socket = BeverageSpot(RACK_HOME108);
        'rack: for dz in [0., -0.13, 0.13, -0.31, 0.31] {
            for h in [0.095, 0.063, 0.118, 0.038] {
                let eye = fridge + Vec3::Z*dz;
                if !r.walkable(eye) { continue; }
                look(&mut r, eye, rack+Vec3::Y*h);
                if r.target() == Some(socket) { break 'rack; }
            }
        }
        d.action(&mut r, socket, SetCup);
        Driver::settle(&mut r);
        assert!(r.kitchen.beverages.held.is_none());
    }
    let grip = r.kitchen.grip(0);
    look(&mut r, fridge, grip);
    d.action(&mut r, Fridge(0), Open);
    Driver::settle(&mut r);
    let tray = r.kitchen.stock.grip(1);
    let cold_eye = vec3(-2.50,1.58,4.);
    look(&mut r, cold_eye, tray);
    d.action(&mut r, FreezerTray(1), Open);
    Driver::settle(&mut r);
    for (i, eye) in [(0,cold_eye), (1,vec3(-2.63,1.58,7.89))] {
        let at = r.flavor_origin(i)+Vec3::Y*0.006;
        look(&mut r, eye, at);
        d.action(&mut r, BarFlavor(i), Inspect);
        Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.flavor_hand, Some(i));
        look(&mut r, bar, bottles::centre(MIXED));
        d.action(&mut r, glass, Inspect);
        Driver::settle(&mut r);
        assert!(r.kitchen.beverages.flavor_hand.is_none());
    }
    assert_eq!(r.kitchen.beverages.gin_recipe(), (3,false,false));
    assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[2], 3);
    look(&mut r, bar, bottles::centre(MIXED));
    d.action(&mut r, glass, TakeCup);
    Driver::settle(&mut r);
    assert_eq!(r.kitchen.beverages.held, Some(MIXED));
    // The selected glass socket is a place target once the glass is
    // held. Sip belongs to the held item regardless of the world ray.
    look(&mut r, bar, bar+vec3(0.,0.75,-1.));
    assert!(r.aim(true).0!=Some(glass),"raw world ray is not held-glass self target");assert!(r.target()==Some(glass),"held fallback remains available");
    d.mouse(&mut r, true);
    assert!(r.motion.as_ref().is_some_and(|m| m.object==glass && m.action==Drink));
    d.mouse(&mut r, false);
    Driver::settle(&mut r);
    assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[2], 2);
    for left in [1,0] {
        d.mouse(&mut r,true);
        d.mouse(&mut r,false);
        Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.cookbook_drink_stock()[2],left);
    }
    let coaster=BeverageSpot(bottles::GLASS_HOME108);
    let at=r.beverage_base109(bottles::GLASS_HOME108).unwrap();
    counter_ray(&mut r,at+Vec3::Y*0.04,|r|r.target()==Some(coaster),"gin glass home");
    d.action(&mut r,coaster,SetCup);Driver::settle(&mut r);
    look(&mut r,bar,bottles::centre(MIXED));
    d.action(&mut r,glass,Off);Driver::settle(&mut r);
    assert_eq!(r.kitchen.beverages.cookbook_mix_status(),(false,0,false));
    eprintln!("GIN146_OK consumed, returned to coaster, rinsed");
    eprintln!("BAR123_NATIVE_OK take/pour/return/ice/lime/sip, measured two-bottle doses, manual drag and Esc rollback");
}

pub(super) fn verify() {
    tea_matrix();
    coffee_matrix();
    gin_matrix();
}



// Route expansion against 123. Use the actual room input driver above;
// no dish, timer, glass volume, or stock is seeded directly.
fn mixer125(){
    use Action::*;
    use Object::{BarFlavor,Beverage,BeverageSpot,Fridge};
    for (id,citrus) in [(7,false),(8,true)]{
        let mut r=Room::default();
        let mut d=Driver::default();
        let fridge=kitchen::ROOM_FRIDGE_PROBE;
        let bar=vec3(-2.63,1.58,8.31);
        let glass=Beverage(MIXED);
        let before=r.kitchen.beverages.cookbook_mix_stock115();
        let grip=r.kitchen.grip(1);
        look(&mut r,fridge,grip);
        d.action(&mut r,Fridge(1),Open);Driver::settle(&mut r);
        assert!(r.kitchen.doors[1]>0.99);
        look(&mut r,fridge,bottles::centre(id));
        d.action(&mut r,Beverage(id),TakeCup);Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.held,Some(id));

        for dose in 1..=2u8{
            look(&mut r,bar,bottles::centre(MIXED));
            d.action(&mut r,glass,On);
            assert_eq!(r.kitchen.beverages.cookbook_mix_status().1,dose-1);
            Driver::settle(&mut r);
            assert_eq!(r.kitchen.beverages.cookbook_mix_status().1,dose);
            assert_eq!(r.kitchen.beverages.cookbook_mix_stock115(),before-60*u16::from(dose));
        }
        let rack=r.beverage_base109(RACK_HOME108).expect("original package shelf");
        let socket=BeverageSpot(RACK_HOME108);
        'rack: for dz in [0.,-0.13,0.13,-0.31,0.31]{
            for h in [0.095,0.063,0.118,0.038]{
                let eye=fridge+Vec3::Z*dz;
                if !r.walkable(eye){continue;}
                look(&mut r,eye,rack+Vec3::Y*h);
                if r.target()==Some(socket){break 'rack;}
            }
        }
        d.action(&mut r,socket,SetCup);Driver::settle(&mut r);
        assert!(r.kitchen.beverages.held.is_none());
        if citrus{
            let i=2;
            let at=r.flavor_origin(i)+Vec3::Y*0.006;
            counter_ray(&mut r,at,|r|r.target()==Some(BarFlavor(i)),"optional mixer orange");
            d.action(&mut r,BarFlavor(i),Inspect);Driver::settle(&mut r);
            assert_eq!(r.kitchen.beverages.flavor_hand,Some(i));
            look(&mut r,bar,bottles::centre(MIXED));
            d.action(&mut r,glass,Inspect);Driver::settle(&mut r);
            assert!(r.kitchen.beverages.flavor_hand.is_none());
        }
        assert_eq!(r.kitchen.beverages.cookbook_mix_status(),(false,2,citrus));
        assert!(!r.kitchen.beverages.has_gin());
        assert!(r.kitchen.beverages.gin_recipe().1,"non-gin mixer must not complete gin objective");

        look(&mut r,bar,bottles::centre(MIXED));
        d.action(&mut r,glass,TakeCup);Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.held,Some(MIXED));
        let coaster=BeverageSpot(bottles::GLASS_HOME108);
        let at=r.beverage_base109(bottles::GLASS_HOME108).expect("original glass coaster");
        counter_ray(&mut r,at+Vec3::Y*0.04,|r|r.target()==Some(coaster),"mixer glass original coaster");
        d.action(&mut r,coaster,SetCup);Driver::settle(&mut r);
        assert_eq!(r.kitchen.beverages.cookbook_mix_status(),(false,2,citrus));
        assert!(r.kitchen.beverages.held.is_none());
        look(&mut r,bar,bottles::centre(MIXED));
        d.action(&mut r,glass,TakeCup);Driver::settle(&mut r);
        look(&mut r,bar,bar+vec3(0.,0.75,-1.));
        for left in [1,0]{
            assert!(r.target()==Some(glass));
            d.mouse(&mut r,true);
            assert!(r.motion.as_ref().is_some_and(|m|m.object==glass && m.action==Drink));
            d.mouse(&mut r,false);Driver::settle(&mut r);
            assert_eq!(r.kitchen.beverages.cookbook_mix_status().1,left);
        }
        assert_eq!(r.kitchen.beverages.cookbook_mix_stock115(),before-120);
        counter_ray(&mut r,at+Vec3::Y*0.04,|r|r.target()==Some(coaster),"return empty mixer");
        d.action(&mut r,coaster,SetCup);Driver::settle(&mut r);
        assert!(r.kitchen.beverages.held.is_none());
        assert_eq!(r.kitchen.beverages.cookbook_mix_status(),(false,0,citrus));
        if citrus{
            // The existing glass has a deliberate clear/rinse action. A sip
            // consumes liquid, not the remaining wedge.
            look(&mut r,bar,bottles::centre(MIXED));
            d.action(&mut r,glass,Off);Driver::settle(&mut r);
        }
        assert_eq!(r.kitchen.beverages.cookbook_mix_status(),(false,0,false),"explicit cleanup clears flavor");
        eprintln!("FLOW125_MIXER_OK source={id} citrus={citrus} input_ml=120 returned_empty=true");
    }
}

fn alternate_smoothie125(){
    use Action::*;
    use Object::{Appliance,FreezerTray,Fridge,StockFood};
    let tool=Tool::Blender;
    let blender=Appliance(tool);
    for (fruit,ink) in [(11,3),(5,1)]{
        let mut r=Room::default();
        r.kitchen.quick=false;
        let mut d=Driver::default();
        let guide=|r:&mut Room|{
            let at=tool.control();
            look(r,vec3(-2.64,1.58,at.z),at);
        };
        let fridge=kitchen::ROOM_FRIDGE_PROBE;
        guide(&mut r);
        d.action(&mut r,blender,Inspect);
        assert!(r.kitchen.session.is_some_and(|s|s.task==Blend));
        let grip=r.kitchen.grip(1);
        look(&mut r,fridge,grip);
        d.action(&mut r,Fridge(1),Open);Driver::settle(&mut r);
        if fruit==5{
            let grip=r.kitchen.grip(0);
            look(&mut r,fridge,grip);
            d.action(&mut r,Fridge(0),Open);Driver::settle(&mut r);
            let at=r.kitchen.stock.grip(0);
            counter_ray(&mut r,at,|r|r.target()==Some(FreezerTray(0)),"real berry drawer handle");
            d.action(&mut r,FreezerTray(0),Open);Driver::settle(&mut r);
            assert!(r.kitchen.stock.slide[0]>0.99);
        }
        for id in [fruit,2]{
            let obj=StockFood(id);
            let at=r.stock_prompt_anchor108(obj).expect("real food package visible");
            look(&mut r,vec3(-2.42,1.58,3.99),at);
            if r.target()!=Some(obj){
                counter_ray(&mut r,at,|r|r.target()==Some(obj),"real smoothie stock package");
            }
            d.action(&mut r,obj,Inspect);Driver::settle(&mut r);
            assert_eq!(r.kitchen.stock.held,Some(id));
            guide(&mut r);d.key(&mut r,Key::E);
            assert_eq!(r.kitchen.stock.held,Some(id),"release cannot debit immediately");
            d.wait(&mut r,57);
            assert!(r.kitchen.stock.held.is_none() && r.kitchen.stock.restock_needed(id));
        }
        guide(&mut r);d.key(&mut r,Key::E);
        assert!(r.kitchen.galley.appliances.blender_pending120.is_some());
        assert!(!r.kitchen.galley.appliances.running(tool),"motor has no physical contact yet");
        Driver::settle(&mut r);
        assert!(r.kitchen.galley.appliances.running(tool));
        assert_eq!(r.kitchen.galley.appliances.fruit112,ink);
        for _ in 0..290{r.tick(0.016);}
        assert!(r.kitchen.galley.appliances.ready(tool));
        assert_eq!(r.kitchen.galley.appliances.fruit112,ink);
        guide(&mut r);d.action(&mut r,blender,Inspect);Driver::settle(&mut r);
        assert!(!r.kitchen.galley.appliances.ready(tool));
        assert_eq!(r.kitchen.galley.appliances.fruit112,0);
        assert_eq!(r.kitchen.galley.dirty,1);
        assert!(r.kitchen.stock.restock_needed(fruit) && r.kitchen.stock.restock_needed(2));
        finish_wash146(&mut r,&mut d);
        eprintln!("SMOOTHIE146_OK fruit={fruit} consumed and washed");
        eprintln!("FLOW125_SMOOTHIE_OK source={fruit} render_ink={ink} one_vessel=true");
    }
}

fn toaster125(){
    use Action::*;
    use Object::{Appliance,Snack,Station};
    use super::super::snacks::{GRIP_POINT,RecipeId};
    let mut r=Room::default();
    r.kitchen.quick=false;
    let mut d=Driver::default();
    let tool=Tool::Toaster;
    let toaster=Appliance(tool);
    let control=tool.control();
    let aim_toast=|r:&mut Room|look(r,vec3(-2.57,1.58,control.z),control);
    let aim_snack=|r:&mut Room|look(r,vec3(-2.59,1.58,6.02),GRIP_POINT);
    let roll=|d:&mut Driver,r:&mut Room|d.frame(r,vec![Event::MouseWheel{
        unit:egui::MouseWheelUnit::Point,delta:vec2(0.,120.),modifiers:Modifiers::NONE}]);
    let quantities=|r:&Room|r.kitchen.galley.snacks.recipe_hud_snapshot(RecipeId::Toast,false).0.map(|t|t.2);
    let before=quantities(&r);
    let shade=r.kitchen.toast_level;
    aim_toast(&mut r);d.action(&mut r,toaster,Inspect);
    let plain=r.kitchen.session.expect("toast session via E").choice;
    roll(&mut d,&mut r);
    assert_eq!(r.kitchen.session.unwrap().choice,(plain+1)%3);
    d.key(&mut r,Key::Escape);
    assert!(r.kitchen.session.is_none() && !r.kitchen.galley.appliances.running(tool));
    assert_eq!(quantities(&r),before);
    assert_eq!(r.kitchen.toast_level,shade,"cancelled preview does not change selected browning");

    aim_toast(&mut r);d.action(&mut r,toaster,Inspect);
    roll(&mut d,&mut r);roll(&mut d,&mut r);
    let browning=r.kitchen.session.unwrap().choice;
    d.key(&mut r,Key::E);Driver::settle(&mut r);
    assert!(r.kitchen.galley.appliances.running(tool));
    assert_eq!(r.kitchen.toast_level,browning);
    d.action(&mut r,toaster,Off);Driver::settle(&mut r);
    assert!(!r.kitchen.galley.appliances.running(tool) && !r.kitchen.galley.appliances.ready(tool));
    assert_eq!(quantities(&r),before);

    aim_toast(&mut r);d.action(&mut r,toaster,Inspect);
    d.key(&mut r,Key::E);Driver::settle(&mut r);
    for _ in 0..250{r.tick(0.016);}
    assert!(r.kitchen.galley.appliances.ready(tool));

    // Occupy the shared counter plate by actually preparing ramen.
    aim_snack(&mut r);d.action(&mut r,Snack,Inspect);
    d.key(&mut r,Key::Enter);Driver::settle(&mut r);
    for _ in 0..230{r.tick(0.016);}
    assert!(r.kitchen.galley.snacks.ready.is_some_and(|s|s.recipe==RecipeId::Ramen));
    aim_toast(&mut r);
    assert!(!r.available(toaster).contains(&Inspect));
    assert_eq!(quantities(&r),before);
    aim_snack(&mut r);d.action(&mut r,Snack,Inspect);Driver::settle(&mut r);
    assert!(r.kitchen.galley.snacks.ready.is_none());
    assert!(r.kitchen.galley.appliances.ready(tool));
    aim_toast(&mut r);d.action(&mut r,toaster,Inspect);Driver::settle(&mut r);
    assert!(!r.kitchen.galley.appliances.ready(tool));
    assert!(r.kitchen.galley.snacks.ready.is_some_and(|s|s.recipe==RecipeId::Toast));
    let needs=r.kitchen.galley.snacks.recipe_book_ingredients(RecipeId::Toast,2,false);
    let expected=std::array::from_fn(|i|before[i]-needs[i].1);
    assert_eq!(quantities(&r),expected,"only successful two-portion plating debits bread, butter and cheese");

    aim_snack(&mut r);d.action(&mut r,Snack,TakeMeal);Driver::settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(super::super::dinner::Meal::Snack(RecipeId::Toast)));
    let dining=Station(galley::TABLE);
    let eye=vec3(-2.55,1.58,6.41);
    look(&mut r,eye,galley::DISH);
    d.action(&mut r,dining,PutMeal);Driver::settle(&mut r);
    for left in [1,0]{
        look(&mut r,eye,galley::DISH);
        d.action(&mut r,dining,Inspect);Driver::settle(&mut r);
        assert_eq!(r.kitchen.galley.meal,if left>0{RecipeId::Toast.table_code()}else{0});
        assert_eq!(r.kitchen.galley.dirty,if left>0{1}else{2});
    }
    let sink=Station(galley::SINK);
    for cleaned in 1..=2{
        let at=r.kitchen.galley.point(galley::SINK);
        look(&mut r,vec3(-2.66,1.58,5.615),at);
        d.action(&mut r,sink,Inspect);
        assert!(r.kitchen.session.is_some());
        d.key(&mut r,Key::Enter);Driver::settle(&mut r);
        for _ in 0..85{r.tick(0.016);}
        assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(2-cleaned,cleaned));
    }
    assert_eq!(quantities(&r),expected);
    eprintln!("FLOW125_TOAST_OK cancel/stop, occupied plate protection, two real portions, stock/wash");
}

pub(super) fn verify125(){
    let only=std::env::var("OPENANI_QA_FLOW125").unwrap_or_default();
    let all=only=="1" || only=="all";
    if all || only=="mixer"{mixer125();}
    if all || only=="smoothie"{alternate_smoothie125();}
    if all || only=="toast"{toaster125();}
    assert!(all || ["mixer","smoothie","toast"].contains(&only.as_str()),"unknown flow125 suite");
    eprintln!("FLOW125_SUITE_OK suite={only}");
}



fn guest126(){
    use Action::*;
    use Object::{Beverage,DiningChair,Fridge,FridgeFood,LooseMeal,Resident,Soup,Station,Stove};
    use super::super::{dinner::Meal,guest::OfferKind};
    let mut r=Room::default();
    let mut d=Driver::default();
    r.kitchen.quick=true;  // quick vegetables; prior COOK123 tested chopping.
    r.has_resident=true;  // synthetic supported resident, not a rendered model.
    r.pointer=super::super::control::Mode::Look;
    r.resident.position=vec3(-2.42,0.,5.93);
    let step=|r:&mut Room,n:usize|{
        for _ in 0..n{
            r.tick(0.016);
            r.advance_resident(0.016,true,true,true,true,0.);
        }
    };
    let mug=(r.drink.level,r.drink.tea);
    let fridge=kitchen::ROOM_FRIDGE_PROBE;
    let at=r.kitchen.grip(1);
    look(&mut r,fridge,at);
    d.action(&mut r,Fridge(1),Open);Driver::settle(&mut r);
    look(&mut r,fridge,kitchen::PRODUCE);
    if r.target()!=Some(FridgeFood){counter_ray(&mut r,kitchen::PRODUCE,|r|r.target()==Some(FridgeFood),"legacy vegetable shelf");}
    d.action(&mut r,FridgeFood,Inspect);Driver::settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Carried);
    let hob=|r:&mut Room,action:Action,stage:&str|{
        // At production service completion the guest still stands beside the
        // pot. Do not bypass resident collision; use a clear real sightline.
        for at in [kitchen::CONTROL,kitchen::POT+Vec3::Y*0.035]{
            for z in [7.447,7.21,7.67,7.00,7.88,8.10,6.80]{
                for x in [-2.69,-2.54,-2.36,-2.47,-2.83]{
                    let eye=vec3(x,1.58,z);
                    if !r.walkable(eye){continue;}
                    look(r,eye,at);
                    if r.target()==Some(Stove) && r.available(Stove).contains(&action){return;}
                }
            }
        }
        panic!("GUEST126 no unoccluded real pot ray: {stage}, resident={:?}, soup={:?}",r.resident.position,r.kitchen.phase);
    };
    hob(&mut r,Inspect,"load vegetables");d.action(&mut r,Stove,Inspect);Driver::settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Loaded);
    step(&mut r,2);

    // Ask and cancel while the existing navigation carries the resident
    // away from the original spot. Neither operation fakes a heat flag.
    hob(&mut r,Inspect,"initial guest broth request");d.action(&mut r,Stove,Inspect);
    assert!(r.kitchen.galley.help && r.drink.service.is_some());
    let start=r.resident.position;
    r.eye=vec3(-2.25,1.58,5.38);
    let mut walked=false;
    for _ in 0..320{
        step(&mut r,1);
        assert!(!r.kitchen.powered);
        if r.resident.walking() && r.resident.position.distance(start)>0.025 {walked=true;break;}
    }
    assert!(walked,"real navigation did not approach the stove");
    hob(&mut r,Off,"cancel approaching guest");d.action(&mut r,Stove,Off);
    assert!(r.drink.service.is_none() && !r.kitchen.galley.help && !r.kitchen.powered);
    hob(&mut r,Inspect,"retry guest broth");d.action(&mut r,Stove,Inspect);
    assert!(r.drink.service.is_some());
    r.eye=vec3(-2.25,1.58,5.38);
    let mut requested_ik=false;
    for _ in 0..1700{
        step(&mut r,1);
        if !r.drink.aligned && r.drink.service.is_some_and(|s|s.pour>=0.82){
            assert!(!r.kitchen.powered);
            // QA has no live model wrist/spout. Only override the same IK
            // Boolean the real renderer would supply, after genuine arrival.
            requested_ik=true;
            r.drink.aligned=true;
        }
        if r.drink.service.is_none(){break;}
    }
    assert!(requested_ik && r.drink.service.is_none() && !r.kitchen.galley.help);
    assert!(r.kitchen.powered && r.kitchen.phase==Phase::Loaded);
    assert_eq!((r.drink.level,r.drink.tea),mug,"guest water never changes the player's mug");
    for _ in 0..1100{r.tick(0.016);}
    assert_eq!(r.kitchen.phase,Phase::Ready);
    hob(&mut r,Inspect,"serve cooked soup beside guest");d.action(&mut r,Stove,Inspect);Driver::settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Served);
    eprintln!("GUEST126_BROTH_OK aimed ask/cancel/retry, real navigation, IK readiness fixture only");

    // Find rays on real collision volumes, at standing height, not preset
    // targets or a changed reach. Prefer cameras occupied by normal movement.
    fn invite_route(r:&Room,chair:usize)->bool{
        use super::super::{dining,guest::floor_seat,navigation::Floor};
        let pulled=floor_seat(chair)+dining::back(chair)*dining::TRAVEL;
        let stage=Floor::excluding_dining_chair(r,chair);
        let floor=Floor::new(r);
        [1.,-1.].into_iter().any(|sign|{
            let aisle=pulled+Vec3::X*(0.665*sign);
            stage.clear(aisle,pulled) && floor.route(r.resident.position,&[aisle]).is_some()
        })
    }
    fn find_guest_ray(r:&mut Room,obj:Object,verb:Option<Action>)->bool{
        let centres=r.volumes().filter_map(|(o,p,half)|(o==obj).then_some((p,half)))
            .collect::<Vec<_>>();
        for (at,half) in centres{
            // Probe the relocated table's two open aisles, not the old fixed x coordinates.
            let mid=crate::ui::game::furniture::DINING.x;
            let aisles=[-0.75,-0.85,-1.00,0.74,0.83].into_iter().flat_map(|dx|
                [0.,0.19,-0.19,0.37,-0.37,0.55,-0.55].into_iter()
                    .map(move |dz|vec3(mid+dx,1.58,at.z+dz)));
            let original=[vec3(-0.99,1.58,at.z+0.52),vec3(-0.99,1.58,at.z-0.52),
                        vec3(-1.10,1.58,at.z+0.38),vec3(-1.10,1.58,at.z-0.38),
                        vec3(-0.40,1.58,at.z+0.30),vec3(-0.40,1.58,at.z-0.30),
                        vec3(-2.49,1.58,at.z+0.33),vec3(-2.49,1.58,at.z-0.33),
                        vec3(-1.52,1.58,at.z+0.86),vec3(-1.52,1.58,at.z-0.86)];
            for eye in original.into_iter().chain(aisles){
                if !r.walkable(eye){continue;}
                for dy in [0.,half.y*0.38,-half.y*0.30,half.y*0.72]{
                    look(r,eye,at+Vec3::Y*dy);
                    if verb.map_or_else(||r.aim(true).0==Some(obj),|verb|
                        r.target()==Some(obj) && r.available(obj).contains(&verb)){
                        if let (DiningChair(i),Some(InviteDinner))=(obj,verb){
                            // The chair can be aimed at from inside its aisle.
                            // Use a ray from which the actual planner can seat the
                            // resident, rather than blocking our own invitation.
                            if !invite_route(r,i){continue;}
                        }
                        return true;
                    }
                }
            }
        }
        false
    }
    fn guest_ray(r:&mut Room,obj:Object,verb:Option<Action>,label:&str){
        assert!(find_guest_ray(r,obj,verb),"GUEST126 no real standing ray for {label}");
    }
    let chair=DiningChair(0);
    let mut can_invite=false;
    for _ in 0..12{
        if find_guest_ray(&mut r,chair,Some(InviteDinner)){can_invite=true;break;}
        // Broth leaves the resident near the stove. Give normal free
        // navigation a chance to leave its hot-work area; no teleport/reset.
        r.eye=crate::ui::game::furniture::dining_at(-2.25,1.58,5.38);
        step(&mut r,55);
    }
    assert!(can_invite,"GUEST126 no chair-0 route from real resident {:?}",r.resident.position);
    let choices=r.actions(chair);
    let select=choices.iter().position(|c|c.action==InviteDinner).expect("actual invitation choice");
    d.key(&mut r,Key::E);
    assert!(r.wheel==Some(chair) && r.seat.is_none() && r.motion.is_none(),
        "GUEST126 invite must open radial, not silently choose Sit");
    let keys=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
    d.key(&mut r,keys[select]);
    assert!(r.wheel.is_none() && r.seat.is_none() && r.motion.is_none(),"GUEST126 invite selection did not commit");
    assert_eq!(r.guest_chair(),Some(0),"selected invitation must start the prechecked real route");
    // Clear the walker/seating corridor before looking at the offered dish.
    r.eye=vec3(-2.55,1.58,6.41);
    let arrived=r.resident.position;
    let mut walked=false;
    for _ in 0..1200{
        step(&mut r,1);
        walked|=r.resident.position.distance(arrived)>0.22;
        if r.guest_seated(){break;}
    }
    assert!(walked && r.guest_seated());
    assert!(!r.available(chair).contains(&Sit),"guest owns this exact chair");

    let soup_eye=vec3(-2.68,1.58,7.90);
    look(&mut r,soup_eye,kitchen::BOWL);
    d.action(&mut r,Soup,TakeMeal);Driver::settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Soup));
    guest_ray(&mut r,Resident,Some(OfferMeal),"offer held soup at actual guest");
    d.action(&mut r,Resident,OfferMeal);
    assert!(r.motion.is_some() && r.resident.guest.unwrap().offer.is_none());
    Driver::settle(&mut r);
    let offered=r.resident.guest.unwrap().offer.expect("the same plate arrived");
    let landing=r.kitchen.galley.free_meals[1].expect("one real dinner placement");
    assert!(matches!(offered.kind,OfferKind::Meal(1)) && r.guest_offer_exists109(offered));
    assert!(landing.surface==Object::DiningTable && r.kitchen.galley.held_meal.is_none());
    assert_eq!((r.kitchen.galley.meal,r.kitchen.galley.dirty),(0,0));
    let mut acknowledged=false;
    for _ in 0..47{
        r.tick(0.016);
        acknowledged|=r.advance_resident(0.016,true,true,true,true,0.).fixture.is_some();
    }
    assert!(acknowledged,"native acknowledgement gesture, not a model IK claim");
    guest_ray(&mut r,LooseMeal(1),Some(TakeMeal),"retrieve actual soup plate from guest side");
    d.action(&mut r,LooseMeal(1),TakeMeal);Driver::settle(&mut r);
    assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Soup));
    assert!(r.kitchen.galley.free_meals[1].is_none());
    step(&mut r,1);
    assert!(r.resident.guest.unwrap().offer.is_none(),"removed plate cancels acknowledged offer");
    look(&mut r,soup_eye,kitchen::BOWL);
    d.action(&mut r,Soup,PutMeal);Driver::settle(&mut r);
    assert!(!r.meal_hands_busy());

    // Package is taken and opened through the existing controls, not a
    // preconfigured item in the companion's hand or table slot.
    let id=7;
    let drink=Beverage(id);
    look(&mut r,fridge,bottles::centre(id));
    d.action(&mut r,drink,TakeCup);Driver::settle(&mut r);
    assert_eq!(r.kitchen.beverages.held,Some(id));
    assert!(!r.kitchen.beverages.guest_servable109(id));
    guest_ray(&mut r,Resident,None,"direct ray at guest while holding sealed Coke");
    assert!(!r.available(Resident).contains(&OfferDrink),"sealed packaging cannot be served");
    look(&mut r,fridge,fridge+vec3(0.,0.75,-1.));
    d.action(&mut r,drink,Open);Driver::settle(&mut r);
    let before=r.kitchen.beverages.shelf_snapshot()[id].expect("real opened package");
    guest_ray(&mut r,Resident,Some(OfferDrink),"offer opened bottle at actual guest");
    d.action(&mut r,Resident,OfferDrink);
    assert!(r.resident.guest.unwrap().offer.is_none());
    Driver::settle(&mut r);
    let offered=r.resident.guest.unwrap().offer.expect("bottle guest placement");
    assert!(matches!(offered.kind,OfferKind::Drink(i) if i==id) && r.guest_offer_exists109(offered));
    assert_eq!(r.kitchen.beverages.shelf_snapshot()[id],Some(before),"placement does not sip the drink");
    assert!(r.kitchen.beverages.held.is_none());

    guest_ray(&mut r,chair,Some(EndDinner),"end dinner at occupied chair");
    d.action(&mut r,chair,EndDinner);
    let g=r.resident.guest.expect("leaving guest");
    assert!(g.leaving);
    r.eye=g.aisle.lerp(g.pulled(),0.5)+Vec3::Y*1.58;
    step(&mut r,48);
    assert!(r.resident.guest.is_some_and(|g|g.time==1. && g.leaving),"guest cannot exit through player");
    r.eye=vec3(-2.55,1.58,6.41);
    for _ in 0..300{step(&mut r,1);if r.guest_chair().is_none(){break;}}
    assert!(r.guest_chair().is_none() && r.dining[0]==0.);

    guest_ray(&mut r,drink,Some(TakeCup),"retrieve exact guest bottle");
    d.action(&mut r,drink,TakeCup);Driver::settle(&mut r);
    let eye=r.eye;
    look(&mut r,eye,eye+vec3(0.,0.76,-1.));
    assert!(r.target()==Some(drink));
    d.mouse(&mut r,true);d.mouse(&mut r,false);Driver::settle(&mut r);
    assert_eq!(r.kitchen.beverages.shelf_snapshot()[id],Some(before-1));
    let at=r.beverage_base109(RACK_HOME108).expect("original returned bottle slot");
    let socket=Object::BeverageSpot(RACK_HOME108);
    'rack: for dz in [0.,-0.13,0.13,-0.31,0.31]{
        for h in [0.095,0.063,0.118,0.038]{
            let eye=fridge+Vec3::Z*dz;
            if !r.walkable(eye){continue;}
            look(&mut r,eye,at+Vec3::Y*h);
            if r.target()==Some(socket){break 'rack;}
        }
    }
    d.action(&mut r,socket,SetCup);Driver::settle(&mut r);
    assert!(r.kitchen.beverages.held.is_none());

    look(&mut r,soup_eye,kitchen::BOWL);
    d.action(&mut r,Soup,TakeMeal);Driver::settle(&mut r);
    let table=Station(galley::TABLE);
    let at=galley::DISH;
    look(&mut r,crate::ui::game::furniture::dining_at(-2.55,1.58,6.41),at);
    d.action(&mut r,table,PutMeal);Driver::settle(&mut r);
    assert_eq!(r.kitchen.galley.meal,1);
    d.action(&mut r,table,Inspect);Driver::settle(&mut r);
    assert_eq!(r.kitchen.phase,Phase::Empty);
    assert_eq!((r.kitchen.galley.meal,r.kitchen.galley.dirty),(0,1));
    let at=r.kitchen.galley.point(galley::SINK);
    look(&mut r,vec3(-2.66,1.58,5.615),at);
    d.action(&mut r,Station(galley::SINK),Inspect);Driver::settle(&mut r);
    step(&mut r,99);
    assert_eq!((r.kitchen.galley.dirty,r.kitchen.galley.drying),(0,1));
    eprintln!("GUEST126_NATIVE_OK invite, placed same dish and opened bottle, non-consumption, blocked exit, residual and cleanup");
}

pub(super) fn verify126(){
    guest126();
}

