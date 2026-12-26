//! One small data-driven catalog; the same portions drive stock, UI, food
//! visibility and optional physical serving. Quick cooking never burns food.
use super::{russian, vec3, Action, Object, Vec3};
use eframe::egui::{self, Align2, Color32, FontId, Rect, Ui, vec2};

pub(super) const ANCHOR:Vec3=vec3(-3.340,0.929,6.016);
pub(super) const TABLE_AT:Vec3=super::furniture::dining_at(-1.862,0.778,6.400);
pub(super) const GRIP_POINT:Vec3=vec3(ANCHOR.x,0.985,ANCHOR.z);

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
#[repr(u8)]
pub(super) enum RecipeId {
    #[default] Ramen=0,
    Sandwich=1,
    Toast=2,
    IceCream=3,
    Cookies=4,
    FruitBowl=5,
    Farfalle=6,
}
impl RecipeId {
    pub(super) const ALL:[Self;7]=[Self::Ramen,Self::Sandwich,Self::Toast,Self::IceCream,Self::Cookies,Self::FruitBowl,Self::Farfalle];
    pub(super) fn from_idx(i:u8)->Option<Self>{Self::ALL.get(i as usize).copied()}
    pub(super) const fn table_code(self)->u8{4+self as u8}
    pub(super) fn from_table(c:u8)->Option<Self>{Self::from_idx(c.checked_sub(4)?)}
    pub(super) fn seconds112(self)->f32{self.spec().seconds}
    fn spec(self)->&'static Recipe{&RECIPES[self as usize]}
    fn dessert(self)->bool{matches!(self,Self::IceCream|Self::Cookies|Self::FruitBowl)}
    pub(super) fn name(self,ru:bool)->&'static str {local(self.spec().names,ru)}
}

type Words=(&'static str,&'static str);
fn local(words:Words,ru:bool)->&'static str {if ru{words.0}else{words.1}}

#[derive(Clone,Copy)]
#[repr(u8)]
enum Ingredient {Noodles,Broth,Egg,Bread,Greens,Cheese,Butter,Herbs,Pepper,Fruit,Yogurt,Milk,IceCream,Cookie,Chocolate,Nuts,Berries}
impl Ingredient{
    fn name(self,ru:bool)->&'static str{local(match self{
        Self::Noodles=>("Лапша","Noodles"),Self::Broth=>("Бульон","Broth"),
        Self::Egg=>("Яйцо","Egg"),Self::Bread=>("Хлеб","Bread"),Self::Greens=>("Зелень","Greens"),
        Self::Cheese=>("Сыр","Cheese"),Self::Butter=>("Масло","Butter"),
        Self::Herbs=>("Травы","Herbs"),Self::Pepper=>("Перец","Pepper"),
        Self::Fruit=>("Фрукты","Fruit"),Self::Yogurt=>("Йогурт","Yogurt"),Self::Milk=>("Молоко","Milk"),
        Self::IceCream=>("Пломбир","Ice cream"),Self::Cookie=>("Печенье","Cookies"),
        Self::Chocolate=>("Шоколад","Chocolate"),Self::Nuts=>("Орехи","Nuts"),Self::Berries=>("Ягоды","Berries"),
    },ru)}
}
#[derive(Clone,Copy)]
struct Recipe {names:Words, seconds:f32, needs:[(Ingredient,u8);3]}
const RECIPES:[Recipe;7]=[
    Recipe{names:("Рамен","Ramen"),seconds:3.4,needs:[(Ingredient::Noodles,1),(Ingredient::Broth,1),(Ingredient::Egg,1)]},
    Recipe{names:("Сэндвич","Sandwich"),seconds:1.5,needs:[(Ingredient::Bread,2),(Ingredient::Greens,1),(Ingredient::Cheese,1)]},
    Recipe{names:("Тост","Toast"),seconds:2.0,needs:[(Ingredient::Bread,1),(Ingredient::Butter,1),(Ingredient::Cheese,1)]},
    Recipe{names:("Мороженое","Ice cream"),seconds:1.3,needs:[(Ingredient::IceCream,1),(Ingredient::Berries,1),(Ingredient::Cookie,1)]},
    Recipe{names:("Печенье","Cookie plate"),seconds:1.6,needs:[(Ingredient::Cookie,2),(Ingredient::Chocolate,1),(Ingredient::Butter,1)]},
    Recipe{names:("Фрукты с йогуртом","Fruit and yogurt"),seconds:1.85,needs:[(Ingredient::Fruit,2),(Ingredient::Yogurt,1),(Ingredient::Berries,1)]},
    Recipe{names:("Фарфалле с зеленью","Farfalle with greens"),seconds:4.4,needs:[(Ingredient::Noodles,1),(Ingredient::Greens,1),(Ingredient::Cheese,1)]},
];
const STOCK:[u8;17]=[6,6,6,12,6,6,6,8,8,12,8,8,6,12,10,8,8];

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
#[repr(u8)]
enum Season {
    #[default] Classic=0, Herbs=1, Pepper=2,
}
impl Season {
    fn from_idx(i:u8)->Self {match i{1=>Self::Herbs,2=>Self::Pepper,_=>Self::Classic}}
    fn next(self)->Self {Self::from_idx((self as u8+1)%3)}
    fn label(self,ru:bool,dessert:bool)->&'static str {local(match (self,dessert) {
        (Self::Classic,_)=>("Без добавок","Classic"),
        (Self::Herbs,false)=>("С травами","Herbs"),(Self::Pepper,false)=>("С перцем","Pepper"),
        (Self::Herbs,true)=>("С шоколадом","Chocolate"),(Self::Pepper,true)=>("С орехами","Nuts"),
    },ru)}
    fn ingredient(self,dessert:bool)->Option<Ingredient>{match (self,dessert) {
        (Self::Classic,_)=>None,
        (Self::Herbs,false)=>Some(Ingredient::Herbs),(Self::Pepper,false)=>Some(Ingredient::Pepper),
        (Self::Herbs,true)=>Some(Ingredient::Chocolate),(Self::Pepper,true)=>Some(Ingredient::Nuts),
    }}
}

#[derive(Clone,Copy,Debug)]
pub(super) struct Snack {
    pub(super) recipe:RecipeId,
    servings:u8,
    seasoning:Season,
}
#[derive(Clone,Copy)]
struct Cooking {meal:Snack, remaining:f32}
pub(super) struct Snacks {
    pub(super) selected:RecipeId,
    portions:u8,
    seasoning:Season,
    stock:[u8;STOCK.len()],
    cooking:Option<Cooking>,
    pub(super) ready:Option<Snack>,
}
impl Default for Snacks {
    fn default()->Self{
        Self{selected:RecipeId::Ramen,portions:1,seasoning:Season::Classic,stock:STOCK,
            cooking:None,ready:None}
    }
}
impl Snacks {
    pub(super) fn busy(&self)->bool {self.cooking.is_some()}
    pub(super) fn stock_fridge_parcel(&mut self,i:usize)->Option<(u8,&'static str,&'static str)>{
        use Ingredient::*;
        let &(kind,unit)=[(Milk,2),(Egg,2),(Yogurt,1),(Cheese,2),(IceCream,2),(Berries,2),(Greens,2),(Noodles,2),(Chocolate,2),(Butter,2),(Fruit,2),(Fruit,2)].get(i)?;
        let stock=&mut self.stock[kind as usize];
        let old=*stock;
        *stock=stock.saturating_add(unit);
        Some((*stock-old,kind.name(true),kind.name(false)))
    }
    pub(super) fn ingredient_parcel112(id:RecipeId,row:usize)->Option<usize>{
        use Ingredient::*;
        Some(match id.spec().needs.get(row)?.0{
            Milk=>0,Egg=>1,Yogurt=>2,Cheese=>3,IceCream=>4,Berries=>5,Greens=>6,
            Noodles=>7,Chocolate=>8,Butter=>9,Fruit=>10,_=>return None,
        })
    }
    pub(super) fn package_count112(&self,i:usize)->u8{
        self.stock[if i==5{Ingredient::Berries}else{Ingredient::Yogurt} as usize]
    }
    #[cfg(feature="room-dev")]
    pub(super) fn stock_qa_count(&self,i:usize)->u8{
        use Ingredient::*;
        self.stock[[Milk,Egg,Yogurt,Cheese,IceCream,Berries,Greens,Noodles,Chocolate,Butter,Fruit,Fruit][i] as usize]
    }
    pub(super) fn recipe_book_ingredients(&self,recipe:RecipeId,portions:u8,ru:bool)->[(&'static str,u8);3]{
        recipe.spec().needs.map(|(i,q)|(i.name(ru),q*portions.clamp(1,2)))
    }
    pub(super) fn recipe_hud_snapshot(&self,recipe:RecipeId,ru:bool)
        ->([(&'static str,u8,u8);3],u8,Option<(f32,f32)>,bool,bool){
        let cooking=self.cooking.filter(|s|s.meal.recipe==recipe);
        let ready=self.ready.filter(|s|s.recipe==recipe);
        let servings=cooking.map(|s|s.meal.servings)
            .or_else(||ready.map(|s|s.servings)).unwrap_or(self.portions.clamp(1,2));
        let ingredients=recipe.spec().needs.map(|(n,per)|(n.name(ru),per*servings,self.stock[n as usize]));
        let progress=cooking.map(|s|{
            let total=recipe.spec().seconds+0.35*f32::from(s.meal.servings-1);
            ((total-s.remaining).clamp(0.,total),total)
        });
        (ingredients,servings,progress,ready.is_some(),self.cooking.is_some()||self.ready.is_some())
    }
    #[cfg(feature="room-dev")]
    pub(super) fn recipe_hud_qa_ramen(&mut self){
        if !self.busy() && self.ready.is_none(){
            self.selected=RecipeId::Ramen;self.portions=1;
            let _=self.start();
        }
        if let Some(c)=self.cooking.as_mut(){if c.meal.recipe==RecipeId::Ramen{c.remaining=1.65;}}
    }
    pub(super) fn next(&mut self) {
        if !self.busy() && self.ready.is_none(){
            self.selected=RecipeId::from_idx((self.selected as u8+1)%RecipeId::ALL.len() as u8).unwrap_or_default();
        }
    }
    fn pref(&self)->[u8;3]{[self.selected as u8,self.portions,self.seasoning as u8]}
    fn load_pref(&mut self,p:[u8;3]){
        self.selected=RecipeId::from_idx(p[0]).unwrap_or_default();
        self.portions=p[1].clamp(1,2);
        self.seasoning=Season::from_idx(p[2]);
    }
    pub(super) fn start(&mut self)->bool {
        if self.cooking.is_some() || self.ready.is_some(){return false;}
        let recipe=self.selected;
        let servings=self.portions.clamp(1,2);
        let mut needs=[0u8;STOCK.len()];
        for (ingredient,per) in recipe.spec().needs{needs[ingredient as usize]+=per*servings;}
        if let Some(seasoning)=self.seasoning.ingredient(recipe.dessert()){needs[seasoning as usize]+=servings;}
        // A little automatic restock at the start of the requested recipe.
        // Never point the player at an empty inventory or block a quick meal.
        for (i,amount) in needs.into_iter().enumerate(){
            if self.stock[i]<amount {self.stock[i]=STOCK[i];}
            self.stock[i]-=amount;
        }
        self.cooking=Some(Cooking {meal:Snack{recipe,servings,seasoning:self.seasoning},
            remaining:recipe.spec().seconds + 0.35*f32::from(servings-1)});
        true
    }
    fn appliance_ingredients(&mut self,needs:&[(Ingredient,u8)]){
        for &(ingredient,amount) in needs{
            let i=ingredient as usize;
            if self.stock[i]<amount{self.stock[i]=STOCK[i];}
            self.stock[i]-=amount;
        }
    }
    pub(super) fn plate_appliance_toast(&mut self)->bool{
        if self.busy() || self.ready.is_some(){return false;}
        let recipe=RecipeId::Toast;
        for (i,n) in recipe.spec().needs {self.appliance_ingredients(&[(i,n*2)]);}
        self.ready=Some(Snack{recipe,servings:2,seasoning:Season::Classic});
        true
    }
    pub(super) fn finish_smoothie(&mut self){self.appliance_ingredients(&[(Ingredient::Berries,1),(Ingredient::Yogurt,1)]);}
    pub(super) fn finish_frothed_milk(&mut self){self.appliance_ingredients(&[(Ingredient::Milk,1)]);}
    pub(super) fn step(&mut self,dt:f32){
        if let Some(mut cook)=self.cooking{
            cook.remaining=(cook.remaining-dt.max(0.)).max(0.);
            if cook.remaining==0. {
                self.ready=Some(cook.meal);self.cooking=None;
            }else{self.cooking=Some(cook);}
        }
    }
    /// Return true only when this was the last serving and the dish clears.
    pub(super) fn eat(&mut self)->bool {
        let Some(snack)=&mut self.ready else{return false;};
        snack.servings=snack.servings.saturating_sub(1);
        if snack.servings==0{self.ready=None;true}else{false}
    }
    pub(super) fn visual(&self)->f32{
        // 0..63 is the prior stable ready-pose encoding. The two otherwise
        // unused high bits indicate the last slot's visual preparation phase.
        if let Some(c)=self.cooking.filter(|c|c.meal.recipe==RecipeId::Farfalle){
            let total=c.meal.recipe.spec().seconds+0.35*f32::from(c.meal.servings-1);
            let tossing=(total-c.remaining)/total>=0.59;
            return (7|64|(u8::from(tossing)<<7)) as f32;
        }
        self.ready.map_or(0.,|r|
            ((r.recipe as u8+1)|((r.servings>1) as u8)<<3|(r.seasoning as u8)<<4) as f32)
    }

    #[cfg(feature="room-dev")]
    pub(super) fn qa_catalog(){
        let mut pasta=Self::default();
        pasta.load_pref([6,2,1]);
        assert_eq!(pasta.pref(),[6,2,1]);
        let before=pasta.stock;
        assert!(pasta.start() && !pasta.start(),"real pasta uses a single transaction");
        for ingredient in [Ingredient::Noodles,Ingredient::Greens,Ingredient::Cheese,Ingredient::Herbs]{
            let index=ingredient as usize;
            assert_eq!(before[index]-pasta.stock[index],2);
        }
        assert_eq!(pasta.visual() as u8,7|64);
        pasta.step(3.);
        assert_eq!(pasta.visual() as u8,7|64|128);
        pasta.step(2.);
        assert_eq!(pasta.visual() as u8,7|8|16);
        assert!(!pasta.eat());
        assert_eq!(pasta.visual() as u8,7|16);
        assert!(pasta.eat());
        assert_eq!(pasta.visual(),0.);
        assert_eq!(RecipeId::from_table(10),Some(RecipeId::Farfalle));
        eprintln!("FARFALLE95_OK stock=4 phases=3 portions=2 table_code=10");
        let mut a=Self::default();
        a.load_pref([1,2,2]);
        assert_eq!(a.pref(),[1,2,2]);
        let before=a.stock;
        for _ in 0..4{
            assert!(a.start() && a.busy());
            assert!(!a.start(),"cannot double-pay a recipe");
            a.step(20.);
            assert!(!a.busy() && a.ready.is_some_and(|r|r.recipe==RecipeId::Sandwich && r.servings==2));
            assert_eq!(a.visual() as u8,2|8|32);
            assert!(!a.eat());
            assert_eq!(a.visual() as u8,2|32);
            assert!(a.eat() && a.visual()==0.);
        }
        assert_eq!(a.stock[Ingredient::Bread as usize],before[Ingredient::Bread as usize]-4);
        assert_eq!(a.stock[Ingredient::Pepper as usize],0);
        for recipe in [RecipeId::IceCream,RecipeId::Cookies,RecipeId::FruitBowl] {
            for addon in [0u8,1,2]{
                let mut d=Self::default();
                d.load_pref([recipe as u8,2,addon]);
                let preserved=(d.stock[Ingredient::Herbs as usize],d.stock[Ingredient::Pepper as usize]);
                assert!(d.start()); d.step(10.);
                assert_eq!(d.visual() as u8,(recipe as u8+1)|8|(addon<<4));
                assert!(!d.eat());
                assert_eq!(d.visual() as u8,(recipe as u8+1)|(addon<<4));
                assert!(d.eat() && d.visual()==0.);
                assert_eq!(RecipeId::from_table(recipe.table_code()),Some(recipe));
                assert_eq!((d.stock[Ingredient::Herbs as usize],d.stock[Ingredient::Pepper as usize]),preserved);
                if addon==2{assert_eq!(d.stock[Ingredient::Nuts as usize],STOCK[Ingredient::Nuts as usize]-2);}
            }
        }
    }

    pub(super) fn phone_book(&mut self,ui:&mut Ui,glass:Rect,ru:bool,k:f32){
        let at=|x,y|glass.min+vec2(x,y)*k;
        let paint=ui.painter().with_clip_rect(glass);
        let mint=Color32::from_rgb(167,235,201);
        let ink=Color32::from_rgb(23,39,43);
        let fog=Color32::from_white_alpha(25);
        let title=|x,y,t:&str,size,color|{paint.text(at(x,y),Align2::CENTER_CENTER,t,FontId::proportional(size*k),color);};
        let pick=|x,y,w,h,t:&str,active:bool,key:&str|{
            let r=Rect::from_center_size(at(x,y),vec2(w,h)*k);
            paint.rect_filled(r,22.*k,if active{mint}else{fog});
            let color=if active{ink}else{Color32::WHITE};
            let g=paint.layout(t.to_owned(),FontId::proportional(31.*k),color,(w-15.)*k);
            paint.galley(r.center()-g.size()*0.5,g,color);
            ui.interact(r,ui.id().with(("snack-book",key)),egui::Sense::click()).clicked()
        };
        for (i,r) in RecipeId::ALL.into_iter().enumerate(){
            let x=if i%2==0{196.}else{524.};
            let y=429.+88.*(i/2) as f32;
            let label=if r==RecipeId::Farfalle{local(("Фарфалле","Farfalle"),ru)}else{r.name(ru)};
            if pick(x,y,306.,78.,label,self.selected==r,["ramen","sandwich","toast","ice-cream","cookies","fruit","farfalle"][i]){
                self.selected=r;
            }
        }
        let recipe=self.selected.spec();
        for (col,(ingredient,per)) in recipe.needs.into_iter().enumerate(){
            let x=134.+226.*col as f32;
            title(x,767.,ingredient.name(ru),29.,mint);
            let need=per*self.portions;
            let in_stock=self.stock[ingredient as usize];
            let usage=if ru{format!("{need} из {in_stock}")}else{format!("{need} of {in_stock}")};
            title(x,813.,&usage,25.,Color32::WHITE);
        }
        let portions=if ru{format!("Порции: {}",self.portions)}else{format!("Servings: {}",self.portions)};
        if pick(196.,908.,306.,76.,&portions,false,"servings"){self.portions=3-self.portions;}
        if pick(524.,908.,306.,76.,self.seasoning.label(ru,self.selected.dessert()),false,"season"){self.seasoning=self.seasoning.next();}
        let status=if let Some(c)=self.cooking {
            if ru{format!("Готовится: {} · {:.0} с",c.meal.recipe.name(ru),c.remaining.ceil())}
            else{format!("Preparing: {} · {:.0}s",c.meal.recipe.name(ru),c.remaining.ceil())}
        }else if let Some(s)=self.ready{
            if ru{format!("Готово: {} · {}",s.recipe.name(ru),s.servings)}else{format!("Ready: {} · {}",s.recipe.name(ru),s.servings)}
        }else{
            if ru{format!("Быстро: {} · {:.0} с",self.selected.name(ru),recipe.seconds.ceil())}
            else{format!("Quick: {} · {:.0}s",self.selected.name(ru),recipe.seconds.ceil())}
        };
        title(360.,1002.,&status,30.,mint);
        title(360.,1067.,if ru{"Действие у столешницы возле мойки"}else{"Use the counter beside the sink"},28.,Color32::WHITE);
    }
}

impl super::Room{
    pub(in crate::ui) fn snack_preferences(&self)->[u8;3]{self.kitchen.galley.snacks.pref()}
    pub(in crate::ui) fn set_snack_preferences(&mut self,p:[u8;3]){self.kitchen.galley.snacks.load_pref(p);}
}
impl super::kitchen::Kitchen{
    pub(super) fn snack_choices(&self)->Vec<Action>{
        use Action::*;
        let g=&self.galley;
        if g.snacks.busy(){return vec![];}
        match g.snacks.ready{
            None=>vec![Inspect,On],
            Some(s) if g.meal==s.recipe.table_code()=>vec![],
            Some(_) if g.meal==0=>vec![Inspect,On,TakeMeal],
            Some(_)=>vec![Inspect,TakeMeal],
        }
    }
}
impl super::Room{
    pub(super) fn snack_label(&self,a:Action)->Option<&'static str>{
        let g=&self.kitchen.galley;
        let words=match a{
            Action::TakeMeal=>("Взять перекус","Pick up snack"),
            Action::PutMeal=>("Вернуть на столешницу","Return to counter"),
            Action::Inspect if g.snacks.ready.is_some()=>("Поесть","Enjoy snack"),
            Action::On if g.snacks.ready.is_some()=>("Быстро подать на стол","Serve at table"),
            Action::On=>("Следующий рецепт","Next recipe"),
            Action::Inspect=>match g.snacks.selected{
                RecipeId::Ramen=>("Приготовить рамен","Make ramen"),
                RecipeId::Sandwich=>("Собрать сэндвич","Make sandwich"),
                RecipeId::Toast=>("Поджарить тост","Make toast"),
                RecipeId::IceCream=>("Подать мороженое","Scoop ice cream"),
                RecipeId::Cookies=>("Подать печенье","Plate cookies"),
                RecipeId::FruitBowl=>("Собрать фруктовую миску","Prepare fruit and yogurt"),
                RecipeId::Farfalle=>("Приготовить пасту с зеленью","Make farfalle with greens"),
            },
            _=>return None,
        };
        Some(local(words,russian()))
    }

    pub(super) fn do_snack(&mut self,a:Action){
        let ru=russian();
        let g=&mut self.kitchen.galley;
        let text=match (a,g.snacks.ready){
            (Action::Inspect,None) if g.snacks.start()=>{
                self.sound("SoftTouch",ANCHOR);
                Some(("Готовится · можно отойти","Preparing · feel free to step away"))
            }
            (Action::On,None) if !g.snacks.busy()=>{
                g.snacks.next();
                let name=g.snacks.selected.name(ru);
                self.notice(if ru{format!("Рецепт: {name}")}else{format!("Recipe: {name}")});
                return;
            }
            (Action::On,Some(s)) if g.meal==0=>{
                g.meal=s.recipe.table_code();
                Some(("Подано на стол","Served at the table"))
            }
            (Action::Inspect,Some(s)) if g.meal!=s.recipe.table_code() && g.held_meal.is_none()=>{
                if g.snacks.eat(){
                    g.dirty=(g.dirty+1).min(3);
                    Some(("Посуда у раковины","Dishes by the sink"))
                }else{Some(("Осталась порция","One serving left"))}
            }
            _=>None,
        };
        if let Some(words)=text{self.notice(local(words,ru).into());}
    }
}

#[cfg(feature="room-dev")]
pub(super) fn verify122(){
    use super::{Mat4, Room, dinner::Meal, galley};
    use egui::{Key, Modifiers};
    const KEYS:[Key;9]=[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
    let rect=Rect::from_min_size(egui::Pos2::ZERO,vec2(960.,600.));
    let ctx=egui::Context::default();
    let frame=|r:&mut Room,key:Key,modifiers:Modifiers|{
        for down in [true,false]{
            let events=vec![egui::Event::Key{key,physical_key:Some(key),pressed:down,repeat:false,modifiers}];
            let raw=egui::RawInput{screen_rect:Some(rect),predicted_dt:0.016,modifiers,events,..Default::default()};
            let _=ctx.run(raw,|ctx|{
                if !down{return;}
                if r.wheel.is_some(){
                    egui::CentralPanel::default().show(ctx,|ui|r.hud(ui,rect,true,true,r.eye,Mat4::IDENTITY));
                }else if !r.prep_input(ctx,true){
                    ctx.input(|i|r.compact_interaction_input(i,rect));
                }
            });
        }
    };
    let drag=|r:&mut Room,button:Option<bool>,dx:f32|{
        let mut events=Vec::new();
        if let Some(pressed)=button{
            events.push(egui::Event::PointerButton{pos:egui::pos2(480.,300.),
                button:egui::PointerButton::Primary,pressed,modifiers:Modifiers::NONE});
        }
        if dx!=0.{events.push(egui::Event::MouseMoved(vec2(dx,0.)));}
        let _=ctx.run(egui::RawInput{screen_rect:Some(rect),predicted_dt:0.016,events,..Default::default()},|ctx|{
            r.prep_input(ctx,true);
        });
    };
    let aim=|r:&mut Room,eye:Vec3,at:Vec3,obj:Object|{
        let d=(at-eye).normalize();r.eye=eye;r.yaw=(-d.x).atan2(-d.z);r.pitch=d.y.asin();
        assert!(r.target()==Some(obj),"recipe122 expected ray target");
    };
    let select=|r:&mut Room,obj:Object,a:Action|{
        // Shift+E uses the same native route as the player: on a sole
        // ordinary choice it may dispatch without showing a one-item wheel.
        assert!(r.target()==Some(obj),"recipe122 target lost before input");
        let actions=r.actions(obj);
        let index=actions.iter().position(|c|c.action==a)
            .expect("recipe122 action exposed");
        frame(r,Key::E,Modifiers::SHIFT);
        if r.wheel.is_none(){
            assert_eq!(actions.len(),1,"recipe122 Shift+E skipped a multi-choice wheel");
            assert!(!matches!(a,Action::Control|Action::Scene(_)),"recipe122 modal action bypassed its wheel");
            return;
        }
        assert!(r.wheel==Some(obj),"recipe122 radial opened the wrong object");
        frame(r,KEYS[index],Modifiers::NONE);
        assert!(r.wheel.is_none(),"recipe122 radial did not commit");
    };
    let wait=|r:&mut Room,n:usize|{for _ in 0..n{r.tick(0.016);}};
    let table=Object::Station(galley::TABLE);
    let sink=Object::Station(galley::SINK);
    let snap=|r:&Room,id:RecipeId|r.kitchen.galley.snacks.recipe_hud_snapshot(id,false);
    for id in RecipeId::ALL{
        for quick in [false,true]{
            let mut r=Room::default();
            let portions=if quick{1}else{2};
            r.kitchen.quick=quick;
            // Seed only preferences: no timer, stock, meal, dish or hand state.
            r.set_snack_preferences([id as u8,portions,0]);
            let initial=r.kitchen.galley.snacks.stock;
            let counter=|r:&mut Room|aim(r,vec3(-2.59,1.58,6.02),GRIP_POINT,Object::Snack);
            let dining=|r:&mut Room|aim(r,vec3(-2.55,1.58,6.41),galley::DISH,table);
            counter(&mut r);
            eprintln!("RECIPE122_BEGIN {id:?} quick={quick}");
            select(&mut r,Object::Snack,Action::Inspect);
            if !quick{
                assert!(r.kitchen.session.is_some() && r.motion.is_none());
                drag(&mut r,Some(true),25.);
                assert!(r.kitchen.session.is_some() && r.motion.is_none(),"partial gesture cannot start recipe");
                frame(&mut r,Key::Escape,Modifiers::NONE);
                drag(&mut r,Some(false),0.);
                assert!(r.kitchen.session.is_none() && r.motion.is_none());
                assert!(!r.kitchen.galley.snacks.busy());
                assert_eq!(r.kitchen.galley.snacks.stock,initial,"cancel must not debit");
                select(&mut r,Object::Snack,Action::Inspect);
                if id==RecipeId::Ramen{
                    frame(&mut r,Key::Enter,Modifiers::NONE);
                }else{
                    drag(&mut r,Some(true),38.);
                    drag(&mut r,None,38.);
                    drag(&mut r,None,38.);
                    drag(&mut r,Some(false),0.);
                }
            }
            assert!(r.motion.is_some() && !r.kitchen.galley.snacks.busy());
            // The recipe starts on the physical animation boundary, not on input.
            assert_eq!(r.kitchen.galley.snacks.stock,initial);
            for _ in 0..90{
                if r.kitchen.galley.snacks.busy(){break;}
                wait(&mut r,1);
            }
            let (_,n,timer,ready,_)=snap(&r,id);
            assert_eq!(n,portions);
            assert!(timer.is_some() && !ready,"recipe122 requires a real cooking timer");
            let mut expected=initial;
            for (item,quantity) in id.spec().needs{expected[item as usize]-=quantity*portions;}
            assert_eq!(r.kitchen.galley.snacks.stock,expected);
            assert!(!r.available(Object::Snack).contains(&Action::Inspect));
            wait(&mut r,360);
            assert!(snap(&r,id).3 && r.motion.is_none());
            counter(&mut r);
            select(&mut r,Object::Snack,Action::TakeMeal);
            wait(&mut r,115);
            assert_eq!(r.kitchen.galley.held_meal,Some(Meal::Snack(id)));
            counter(&mut r);
            select(&mut r,Object::Snack,Action::PutMeal);
            wait(&mut r,115);
            assert!(r.kitchen.galley.held_meal.is_none() && snap(&r,id).3);
            select(&mut r,Object::Snack,Action::TakeMeal);
            wait(&mut r,115);
            dining(&mut r);
            select(&mut r,table,Action::PutMeal);
            wait(&mut r,115);
            assert_eq!(r.kitchen.galley.meal,id.table_code());
            assert!(r.kitchen.galley.held_meal.is_none());
            for left in (0..portions).rev(){
                dining(&mut r);
                select(&mut r,table,Action::Inspect);
                wait(&mut r,115);
                assert_eq!(r.kitchen.galley.meal,if left>0{id.table_code()}else{0});
                assert_eq!(r.kitchen.galley.dirty,u8::from(left==0));
                if left>0{assert_eq!(snap(&r,id).1,left);}
            }
            assert!(!snap(&r,id).3);
            let sip=r.kitchen.galley.point(galley::SINK);
            aim(&mut r,vec3(-2.66,1.58,5.615),sip,sink);
            select(&mut r,sink,Action::Inspect);
            if !quick{
                assert!(r.kitchen.session.is_some());
                frame(&mut r,Key::Enter,Modifiers::NONE);
            }
            wait(&mut r,160);
            assert_eq!(r.kitchen.galley.dirty,0);
            assert_eq!(r.kitchen.galley.drying,1);
            assert_eq!(r.kitchen.galley.snacks.stock,expected,"wash/carry/eat cannot debit again");
            eprintln!("RECIPE122_ROUTE_OK {id:?} quick={quick} portions={portions}");
        }
    }
    eprintln!("RECIPE122_SNACKS_OK routes=14 authored input, pre-contact cancel, exact stock, timed cooking, carry-return, place, portions, wash");
}

