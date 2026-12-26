//! Contextual kitchen planner. Physical gameplay is always authoritative:
 //! the chooser pins a shorthand, never cooks, moves ingredients or serves.
use super::{dinner::Meal, kitchen::{Kitchen, Phase}, snacks::RecipeId, pressed, russian, Room, Vec3};
use eframe::egui::{self, Align2, Color32 as Color, FontId, Key, Modifiers, Painter, Pos2, Rect, Stroke, StrokeKind, vec2};

pub(super) const BOOK_CENTRE:Vec3=super::vec3(-3.787,1.067,7.900);
pub(super) const BOOK_HALF:Vec3=super::vec3(0.085,0.140,0.103);

type Words=(&'static str,&'static str);
fn text(t:Words,ru:bool)->&'static str {if ru{t.0}else{t.1}}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Recipe {Pizza,Soup,Eggs,Pancakes,Espresso,Latte,Tea,Snack(RecipeId),Smoothie,Mixer,Gin}
const RECIPES:[Recipe;17]=[Recipe::Pizza,Recipe::Soup,Recipe::Eggs,Recipe::Pancakes,Recipe::Espresso,Recipe::Latte,Recipe::Tea,
    Recipe::Snack(RecipeId::Ramen),Recipe::Snack(RecipeId::Sandwich),Recipe::Snack(RecipeId::Toast),
    Recipe::Snack(RecipeId::IceCream),Recipe::Snack(RecipeId::Cookies),Recipe::Snack(RecipeId::FruitBowl),Recipe::Smoothie,Recipe::Mixer,Recipe::Snack(RecipeId::Farfalle),Recipe::Gin];
const FREE:usize=RECIPES.len();
impl Recipe {
    fn name(self,ru:bool)->&'static str {
        text(match self {
            Self::Pizza=>("Пицца","Pizza"),Self::Soup=>("Овощной суп","Vegetable soup"),
            Self::Eggs=>("Яичница","Fried eggs"),Self::Pancakes=>("Блины","Pancakes"),
            Self::Espresso=>("Эспрессо","Espresso"),Self::Latte=>("Латте","Latte"),Self::Tea=>("Чай","Tea"),
            Self::Smoothie=>("Фруктовый смузи","Fruit smoothie"),Self::Mixer=>("Барный микс","Mixer glass"),
            Self::Gin=>("Джин-тоник","Gin & tonic"),Self::Snack(RecipeId::Farfalle)=>("Фарфалле","Farfalle"),Self::Snack(r)=>return r.name(ru),
        },ru)
    }
}

#[derive(Default)]
pub(super) struct Hud {
    pub(super) picking:bool,
    chosen:usize,
    detail144:bool,
    pub(super) favorites:u32,
    pub(super) recent:Option<u8>,
    pinned:Option<Recipe>,
    locate112:Option<usize>,
    hidden:bool,
    available_only:bool,
    visible:Vec<usize>,
    section:Section,
    portions:u8,
    atlas:Option<egui::TextureHandle>,
    atlas_tried:bool,
    paper:Option<egui::TextureHandle>,
}
impl Hud {
    fn select(&mut self,i:usize)->Option<RecipeId> {
        self.picking=false;
        self.locate112=None;
        self.pinned=RECIPES.get(i).copied();
        if self.pinned.is_some(){self.recent=Some(i as u8);}
        self.hidden=false;
        match self.pinned {Some(Recipe::Snack(r))=>Some(r),_=>None}
    }
    fn cancel_locate112(&mut self)->bool{self.locate112.take().is_some()}
    fn pickup_locate112(&mut self,held:Option<usize>){
        if let (Some(target),Some(held))=(self.locate112,held){
            let fruit=|id|matches!(id,5|10|11);
            if target==held || self.pinned==Some(Recipe::Smoothie) && fruit(target) && fruit(held){
                self.cancel_locate112();
            }
        }
    }
    fn set_section(&mut self,s:Section){self.visible.clear();self.section=s;if !s.ids().contains(&self.chosen){self.chosen=s.ids()[0];}}
    fn open(&mut self){
        self.picking=true;
        self.detail144=self.pinned.is_some();
        if let Some(i)=self.pinned.and_then(|r|RECIPES.iter().position(|&a|a==r)){
            self.chosen=i;self.section=Section::for_index(i);
        }else if !self.section.ids().contains(&self.chosen){self.chosen=self.section.ids()[0];}
        self.portions=self.portions.clamp(1,2);
    }
}
pub(super) fn kitchen_bounds(eye:Vec3)->bool{
    (-3.28..=-1.08).contains(&eye.x) && (3.56..=8.60).contains(&eye.z) && (0.70..=2.05).contains(&eye.y)
}

struct Status {
    steps:[Words;3],
    complete:usize,
    ingredients:String,
    note:Option<Words>,
    progress:Option<(f32,f32)>,
}
fn status(steps:[Words;3],complete:usize,ingredients:String)->Status{
    Status{steps,complete,ingredients,note:None,progress:None}
}
fn progress(elapsed:f32,duration:f32)->Option<(f32,f32)>{
    (elapsed>0. && elapsed<duration).then_some(((elapsed/duration).clamp(0.,1.),(duration-elapsed).max(0.)))
}
#[derive(Clone, Copy)]
struct BookIngredient {
    name: &'static str,
    need: u16,
    available: u16,
    ml: bool,
    added: bool,
}
impl BookIngredient {
    fn shortage(self) -> u16 { if self.added {0} else {self.need.saturating_sub(self.available)} }
    fn missing(self) -> bool { self.shortage()!=0 }
    fn tally(self,ru:bool)->String {
        if self.added { return text(("Добавлено","Added"),ru).into(); }
        if self.available==u16::MAX{return text(("На месте","On site"),ru).into();}
        let unit=if self.ml {text((" мл"," ml"),ru)} else {""};
        format!("{}/{}{}",self.available,self.need,unit)
    }
}

// Read the real counters. The snapshot's quantity describes the running or
// saved recipe; the *draft* quantity shown here comes from the selected serving count.
fn book_ingredients(k:&Kitchen,recipe:Recipe,portions:u8,ru:bool)->Vec<BookIngredient>{
    // Stations without modeled finite stock list their actual source instead
    // of implying a decreasing inventory counter.
    let station=|name,added|BookIngredient{name:text(name,ru),need:1,available:u16::MAX,ml:false,added};
    match recipe {
        Recipe::Pizza=>vec![station(("Основа","Pizza base"),k.galley.oven>0. || k.galley.meal==3)],
        Recipe::Soup=>{
            let added=matches!(k.phase,Phase::Loaded|Phase::Ready|Phase::Served);
            vec![BookIngredient{name:text(("Овощи","Vegetables"),ru),need:1,available:1,ml:false,added},
                station(("Вода","Water"),k.powered || matches!(k.phase,Phase::Ready|Phase::Served))]
        }
        Recipe::Eggs|Recipe::Pancakes=>{
            let pancake=recipe==Recipe::Pancakes;
            let names=if pancake{("Тесто","Batter")}else{("Яйца","Eggs")};
            vec![station(names,k.fry.cooking && k.fry.pancake==pancake)]
        }
        Recipe::Espresso|Recipe::Latte=>{
            let latte=recipe==Recipe::Latte;
            let brewing=k.galley.coffee>0. && k.galley.latte==latte;
            vec![station(("Кофе","Coffee"),brewing),station(if latte{("Молоко","Milk")}else{("Вода","Water")},brewing)]
        }
        Recipe::Tea=>{
            let served=k.brew>0. || k.cups.contains(&true);
            let blend=[("Шу пуэр","Shu pu-erh"),("Шэн пуэр","Sheng pu-erh"),("Да Хун Пао","Da Hong Pao")][k.blend.min(2)];
            vec![station(blend,served),station(("Вода","Water"),served)]
        }
        Recipe::Mixer=>{
            let (_,sips,_)=k.beverages.cookbook_mix_status();
            vec![BookIngredient{name:text(("Любой напиток","Any drink"),ru),need:60,
                available:k.beverages.cookbook_mix_stock115(),ml:true,added:sips>0}]
        }
        Recipe::Snack(id)=>{
            let snacks=&k.galley.snacks;
            let needs=snacks.recipe_book_ingredients(id,portions,ru);
            let stock=snacks.recipe_hud_snapshot(id,ru).0;
            needs.into_iter().zip(stock).map(|((name,need),(stock_name,_,available))|{
                debug_assert_eq!(name,stock_name);
                BookIngredient{name,need:need.into(),available:available.into(),ml:false,added:false}
            }).collect()
        }
        Recipe::Smoothie=>[5,2].into_iter().map(|i|{
            let name=if i==5 && !k.quick{text(("Фрукт / ягоды","Fruit / berries"),ru)}else{text(super::fridge_stock::name(i),ru)};
            BookIngredient{name,need:1,available:if k.quick{k.galley.snacks.package_count112(i) as u16}else if i==5{[5,10,11].iter().filter(|&&n|!k.stock.restock_needed(n)).count() as u16}else{u16::from(!k.stock.restock_needed(i))},ml:false,added:k.session.is_some_and(|s|s.blend_added112(i))||k.galley.appliances.running(super::appliances::Tool::Blender)||k.galley.appliances.ready(super::appliances::Tool::Blender)}
        }).collect(),
        Recipe::Gin=>{
            let [gin,tonic,_,gin_added,tonic_added,ice,lime]=k.beverages.cookbook_drink_stock();
            let done=k.beverages.gin_recipe().0==3;
            let liquid=|name,available:u8,added|BookIngredient{name,need:60,available:u16::from(available)*60,ml:true,added};
            let garnish=|name,available:u8|BookIngredient{name,need:1,available:available.into(),ml:false,added:done};
            vec![liquid(text(("Джин","Gin"),ru),gin,gin_added!=0),liquid(text(("Тоник","Tonic"),ru),tonic,tonic_added!=0),
                garnish(text(("Лёд","Ice"),ru),ice),garnish(text(("Лайм","Lime"),ru),lime)]
        }
    }
}
fn ingredient_site115(recipe:Recipe,row:usize)->Option<Words>{
    Some(match (recipe,row){
        (Recipe::Pizza,_)=>("Основа в духовке; начинка по желанию в ящиках","Base in the oven; optional toppings in the drawers"),
        (Recipe::Soup,0)=>("Овощи на верхней полке холодильника","Vegetables on the upper fridge shelf"),
        (Recipe::Soup,_)=>("Вода добавляется у кастрюли","Water is added at the pot"),
        (Recipe::Eggs|Recipe::Pancakes,_)=>("Подготовь у сковороды","Prepare beside the frying pan"),
        (Recipe::Espresso|Recipe::Latte,0)=>("Зёрна в кофемашине","Beans in the coffee machine"),
        (Recipe::Espresso,_)=>("Вода в кофемашине","Water at the coffee machine"),
        (Recipe::Latte,_)=>("Молоко у кофемашины и вспенивателя","Milk at the coffee machine and frother"),
        (Recipe::Tea,0)=>("Пачки чая на кофейной полке","Tea packets on the coffee shelf"),
        (Recipe::Tea,_)=>("Набери воду из крана в чайник","Fill the kettle at the tap"),
        (Recipe::Mixer,_)=>("Любая банка или бутылка в дверце холодильника","Any can or bottle in the fridge door"),
        (Recipe::Gin,0|1)=>("Бутылки в дверце холодильника; закрой её для пополнения","Bottles in the fridge door; close it to restock"),
        (Recipe::Gin,2)=>("Лёд в среднем ящике морозилки","Ice in the middle freezer drawer"),
        (Recipe::Gin,_)=>("Лайм на блюдце у стакана","Lime on the saucer beside the glass"),
        (Recipe::Smoothie,0)=>("В быстром режиме — запас ягод; вручную — яблоко, апельсин или ягоды","Quick mode uses berry stock; manual uses apple, orange or berries"),
        (Recipe::Smoothie,_)=>("Йогурт на верхней полке холодильника","Yogurt on the upper fridge shelf"),
        (Recipe::Snack(_),_)=>return None,
    })
}
// The book previews draft portions without mutating actual kitchen settings.
// Match the legacy counter recipe's automatic replenishment policy exactly.
const COUNTER_REFILL123:Words=("Недостающий запас пополнится при готовке","Missing stock refills when cooking starts");
fn describe_book123(k:&Kitchen,recipe:Recipe,portions:u8,ru:bool)->Status {
    let mut v=describe(k,recipe,ru);
    if matches!(recipe,Recipe::Snack(_)) && v.complete==0 && v.progress.is_none()
        && v.note.is_none_or(|n|n==("Запас пополнится при готовке","Stock refills when cooking starts")) {
        v.note=book_ingredients(k,recipe,portions,ru).into_iter().any(BookIngredient::missing).then_some(COUNTER_REFILL123);
    }
    v
}
fn book_in_stock(k:&Kitchen,recipe:Recipe,portions:u8)->bool{
    let ingredients=book_ingredients(k,recipe,portions,false);
    !ingredients.is_empty() && ingredients.into_iter().all(|item|!item.missing())
}
fn book_choices(k:&Kitchen, section:Section, portions:u8, stars:u32, filter:bool)->Vec<usize>{
    let mut result=section.ids().iter().copied().filter(|&i|!filter || book_in_stock(k,RECIPES[i],portions)).collect::<Vec<_>>();
    // A stable sort keeps the intended catalog order within both groups.
    result.sort_by_key(|&i|stars&(1u32<<i)==0);
    result
}
fn describe(k:&Kitchen,r:Recipe,ru:bool)->Status{
    let g=&k.galley;
    match r {
        Recipe::Pizza=>{
            let mask=if g.oven>0. || g.meal==3{g.baked}else{g.toppings};
            let names=if ru{["томаты","сыр","базилик","грибы"]}else{["tomato","cheese","basil","mushrooms"]};
            let topping=names.into_iter().enumerate().filter_map(|(i,n)|(mask&(1<<i)!=0).then_some(n)).collect::<Vec<_>>().join(" · ");
            let mut v=status([("Выбери начинку и включи духовку","Pick toppings and start oven"),
                ("Дождись выпечки","Wait for baking"),("Подай пиццу на стол","Serve at the table")],
                if g.meal==3{3}else if g.oven>=12.{2}else if g.oven>0.{1}else{0},
                if topping.is_empty(){text(("Начинка по желанию","Toppings are optional"),ru).into()}else{topping});
            if !g.open[4] && g.slide[4]<0.035{
                let seconds=g.oven_program.seconds();
                v.progress=progress(g.oven*seconds/12.,seconds);
            }
            if g.oven>0. && g.oven<12. && g.open[4]{v.note=Some(("Дверца открыта, выпечка на паузе","Oven door open: baking paused"));}
            if g.oven>=12. && g.meal!=0 && g.meal!=3{v.note=Some(("Освободи обеденный стол","Clear the dining table first"));}
            v
        }
        Recipe::Soup=>{
            let loaded=matches!(k.phase,Phase::Loaded|Phase::Ready|Phase::Served);
            let on_table=g.meal==1;
            let held=g.held_meal==Some(Meal::Soup);
            let mut v=status([("Возьми овощи и переложи в кастрюлю","Bring vegetables to the pot"),
                ("Свари суп","Cook the soup"),("Налей в миску","Ladle into a bowl")],
                if k.phase==Phase::Served || on_table || held{3}else if k.phase==Phase::Ready{2}else if loaded{1}else{0},
                text(("Овощи · вода","Vegetables · water"),ru).into());
            if k.phase==Phase::Empty {v.note=Some(("Овощи в верхнем отделении холодильника","Vegetables in the upper fridge"));}
            else if matches!(k.phase,Phase::Carried|Phase::Board){v.note=Some(("Промыть и нарезать можно по желанию","Rinsing and chopping are optional"));}
            else if k.phase==Phase::Loaded && g.help {v.note=Some(("Персонаж доливает воду","Companion is adding water"));}
            else if k.phase==Phase::Loaded && !k.powered {v.note=Some(("Включи плиту или позови на помощь","Start hob or ask the companion"));}
            if k.powered {
                let elapsed=k.recipe_soup_elapsed();
                let rate=super::cookflow91::Hobs::energy(k.hobs.soup)*(if k.cuts==super::kitchen::CUTS{1.6}else{1.})*(if g.clean{1.1}else{1.});
                if let Some((r,sec))=progress(elapsed,14.){v.progress=Some((r,sec/rate));}
            }
            v
        }
        Recipe::Eggs|Recipe::Pancakes=>{
            let pancake=r==Recipe::Pancakes;
            let f=&k.fry;
            let matched=f.cooking && f.pancake==pancake;
            let limit=if pancake{8.}else{6.};
            let mut v=status([("Начни на сковороде","Start at the frying pan"),
                if pancake{("Переверни и дожарь блин","Flip and finish the pancake")}else{("Дождись готовности яиц","Cook the eggs")},
                ("Переложи на тарелку","Plate the breakfast")],
                if !matched{0}else if f.plated{3}else if f.time>=limit{2}else{1},
                text(if pancake{("Блинное тесто · по желанию добавки","Batter · optional toppings")}else{("Яйца · по желанию добавки","Eggs · optional toppings")},ru).into());
            if matched && !f.plated{
                if pancake && !f.flipped && f.time>=4.{v.note=Some(("Пора перевернуть","Ready to flip"));}
                else if f.time<limit{
                    if k.hobs.pan==0{
                        v.note=Some(("Конфорка выключена: включи её на панели","Pan zone off: turn it on at the panel"));
                    }else if let Some((ratio,seconds))=progress(f.time,if pancake && !f.flipped{4.}else{limit}){
                        v.progress=Some((ratio,seconds/super::cookflow91::Hobs::energy(k.hobs.pan)));
                    }
                }
            }else if f.cooking && !matched{v.note=Some(("На сковороде другое блюдо","The pan is cooking a different recipe"));}
            v
        }
        Recipe::Espresso|Recipe::Latte=>{
            let latte=r==Recipe::Latte;
            let matched=g.coffee>0. && g.latte==latte;
            let mut v=status([if latte{("Выбери латте у кофемашины","Choose latte at the machine")}else{("Выбери эспрессо у кофемашины","Choose espresso at the machine")},
                ("Дождись готовности","Wait for the cup"),
                if latte{("Рисунок на пене по желанию","Optional latte art")}else{("Чашка готова","The cup is ready")}],
                if !matched{0}else if g.coffee<5.{1}else if latte && (g.latte_art==0 || g.latte_trace<1.){2}else{3},
                text(if latte{("Кофе · молоко","Coffee · milk")}else{("Кофе · вода","Coffee · water")},ru).into());
            if matched{
                let d=g.coffee_seconds();
                v.progress=progress(g.coffee*d/5.,d);
            }
            else if g.coffee>0.{v.note=Some(("Кофемашина занята другим напитком","Machine is busy with another drink"));}
            v
        }
        Recipe::Tea=>{
            let served=k.cups.contains(&true);
            let mut v=status([("Завари у чайника","Brew with the teapot"),
                ("Дай чаю настояться","Let the tea steep"),("Чай в пиалах","Tea in the cups")],
                if served{3}else if k.brew>0. && k.brew<1.95{2}else if k.brew>0.{1}else{0},
                text(match k.blend{0=>("Шу пуэр · вода","Shu pu-erh · water"),1=>("Шэн пуэр · вода","Sheng pu-erh · water"),_=>("Да Хун Пао · вода","Da Hong Pao · water")},ru).into());
            if k.brew>0.{
                v.progress=progress((k.brew_total-k.brew).max(0.),k.brew_total);
                v.note=Some(if k.brew<1.95{("Разливаем чай по пиалам","Pouring into the teacups")}
                    else if g.kettle<4.{("Сначала греем воду","Heating the water")}
                    else{("Чай настаивается","Letting the tea steep")});
            }
            else if !served{v.note=Some(("Можно выбрать чай на полке","Select tea on the shelf if you like"));}
            v
        }
        Recipe::Smoothie=>{
            let a=&g.appliances;
            let tool=super::appliances::Tool::Blender;
            let mut v=status([("Начни у блендера","Start at the blender"),
                ("Добавь фрукт и йогурт","Add fruit and yogurt"),("Нажми E, чтобы смешать","Press E to blend")],
                if a.ready(tool){3}else if a.running(tool){2}else if k.session.and_then(|s|s.blend_vessel112()).is_some(){1}else{0},
                text(("Ягоды ×1 · йогурт ×1","Berries ×1 · yogurt ×1"),ru).into());
            if a.running(tool){v.steps[2]=("Дождись остановки блендера","Wait for the blender to stop");}
            else if a.ready(tool){v.steps[2]=("Смузи готов","Smoothie ready");}
            else if k.quick{v.steps[1]=("Ягоды и йогурт добавятся автоматически","Berries and yogurt are added automatically");}
            else if let Some(s)=k.session.filter(|s|s.blend_vessel112().is_some()){
                if s.blend_added112(2)&&s.blend_added112(5){v.complete=2;}
                else if s.blend_added112(2){v.steps[1]=("Добавь фрукт или ягоды","Add fruit or berries");}
                else if s.blend_added112(5){v.steps[1]=("Добавь йогурт","Add yogurt");}
            }
            v.progress=a.cookbook_progress(tool).and_then(|(dt,total)|progress(dt,total));
            if !k.quick && !a.running(tool) && !a.ready(tool){v.note=Some(if k.stock.smoothie_fruit112(k.doors)==5{
                    ("Ягоды в нижнем ящике морозилки. Йогурт сверху в холодильнике","Bottom freezer drawer for berries. Top fridge shelf for yogurt")
                }else{("Фрукты и йогурт сверху. Ягоды в морозилке","Top shelf for fruit and yogurt. Freezer for berries")});}
            v
        }
        Recipe::Gin=>{
            let (done,wrong,missing)=k.beverages.gin_recipe();
            let gin=("Налей джин в стакан у мини-бара","Pour gin into the bar glass");
            let tonic=("Добавь тоник","Pour in tonic");
            let mut v=status([if k.beverages.has_gin() || done==0{gin}else{tonic},
                if k.beverages.has_gin() || done==0{tonic}else{gin},
                ("Добавь лёд и дольку лайма","Finish with ice and lime")],
                done,text(("Джин · Тоник · Лёд и лайм","Gin · Tonic · Ice & lime"),ru).into());
            v.note=match (wrong,missing,done){
                (true,_,_)=>Some(("Сначала освободи стакан","Empty the glass first")),
                (_,true,_)=>Some(("Пополни напитки в холодильнике","Restock the fridge first")),
                (_,_,2)=>Some(("Лёд в морозилке, лайм у стакана","Ice in freezer, lime by glass")),
                (_,_,3)=>None,
                _=>Some(("Джин и тоник внизу на дверце","Gin and tonic on the lower door shelf")),
            };v
        }
        Recipe::Mixer=>{
            let (held,fill,garnish)=k.beverages.cookbook_mix_status();
            let mut v=status([("Возьми напиток из холодильника","Get a drink from the fridge"),
                ("Налей в стакан мини-бара","Pour into the mini-bar glass"),("Лёд из морозилки, цитрус с блюдца","Optional freezer ice or a citrus wedge")],
                if fill>0 && garnish{3}else if fill>0{2}else if held{1}else{0},
                text(("Любой напиток · лёд · цитрус","Any drink · ice · citrus"),ru).into());
            if !held && fill==0{v.note=Some(("Выбери любую банку или бутылку","Use any can or bottle"));}
            else if fill>0 && !garnish{v.note=Some(("Лёд в среднем ящике морозилки; лайм и лимон у стакана","Ice is in the middle freezer tray; lime and lemon are beside the glass"));}
            v
        }
        Recipe::Snack(id)=>{
            let (items,portion,running,ready,busy)=g.snacks.recipe_hud_snapshot(id,ru);
            let ing=items.iter().map(|(n,q,_)|format!("{n} ×{q}")).collect::<Vec<_>>().join(" · ");
            let mut v=status([("Начни у столешницы возле мойки","Start at the counter by the sink"),
                ("Дождись приготовления","Wait until prepared"),("Готово: ешь или подай","Ready: eat or serve")],
                if ready{3}else if running.is_some(){1}else{0},ing);
            if let Some((elapsed,total))=running{v.progress=progress(elapsed,total);}
            if id==RecipeId::Farfalle{
                v.steps=[("Начни на столешнице у мойки","Start at the counter by the sink"),
                    ("Готовим пасту и зелень","Cook the pasta and prep greens"),
                    ("Добавляем сыр и подаём","Toss with cheese and serve")];
                if let Some((elapsed,total))=running{
                    v.complete=if elapsed/total>=0.59{2}else{1};
                }
            }
            if busy && running.is_none() && !ready{v.note=Some(("На столешнице другой перекус","Another snack is on the counter"));}
            else if !busy && !ready && items.iter().any(|(_,need,in_stock)|in_stock<need){
                v.note=Some(("Запас пополнится при готовке","Stock refills when cooking starts"));
            } else if ready && portion>1 {
                v.note=Some(("Две порции","Two servings"));
            }
            v
        }
    }
}

const INK:Color=Color::from_rgb(237,241,231);
const MINT:Color=Color::from_rgb(167,222,190);
const DIM:Color=Color::from_rgb(176,196,192);
const BACK:Color=Color::from_rgba_premultiplied(19,33,29,242);

fn fit_text(p:&Painter,at:Pos2,s:&str,size:f32,ink:Color,width:f32){
    if width<=0.{return;}
    let mut job=egui::text::LayoutJob::simple(s.into(),FontId::proportional(size),ink,width);
    job.wrap.max_rows=1;
    job.wrap.break_anywhere=true;
    let galley=p.layout_job(job);
    p.galley(at-vec2(0.,galley.size().y*0.5),galley,ink);
}
fn token(p:&Painter,c:Pos2,r:Recipe,size:f32){
    let pale=Color::from_rgb(227,181,117);
    let tea=Color::from_rgb(175,104,78);
    let bowl=Color::from_rgb(104,161,157);
    let berries=Color::from_rgb(199,116,119);
    let v=|x,y|c+vec2(x,y)*size;
    let shape=|points:&[(f32,f32)],fill:Color|{
        p.add(egui::Shape::convex_polygon(points.iter().map(|&(x,y)|v(x,y)).collect(),fill,Stroke::NONE));
    };
    match r{
        Recipe::Pizza=>{
            shape(&[(-0.39,-0.39),(0.39,-0.39),(0.,0.43)],pale);
            p.line_segment([v(-0.37,-0.39),v(0.37,-0.39)],Stroke::new(size*0.11,tea));
            for (x,y) in [(-0.13,-0.18),(0.15,-0.13),(0.0,0.10)]{p.circle_filled(v(x,y),size*0.068,tea);}
        }
        Recipe::Espresso|Recipe::Latte|Recipe::Tea=>{
            shape(&[(-0.32,-0.19),(0.30,-0.19),(0.22,0.27),(-0.24,0.27)],if r==Recipe::Tea{bowl}else{pale});
            p.circle_stroke(v(0.32,0.02),size*0.14,Stroke::new(size*0.075,pale));
            p.line_segment([v(-0.31,-0.18),v(0.29,-0.18)],Stroke::new(size*0.10,tea));
            for x in [-0.14,0.07]{p.line_segment([v(x,-0.28),v(x+0.06,-0.43)],Stroke::new(size*0.055,DIM));}
        }
        Recipe::Eggs|Recipe::Pancakes=>{
            p.circle_filled(c,size*0.41,bowl);
            p.circle_filled(c,size*0.29,if r==Recipe::Eggs{INK}else{pale});
            p.circle_filled(v(0.04,-0.02),size*0.145,if r==Recipe::Eggs{pale}else{tea});
        }
        Recipe::Snack(RecipeId::Sandwich|RecipeId::Toast)=>{
            shape(&[(-0.40,0.33),(0.40,0.33),(0.06,-0.35),(-0.06,-0.36)],tea);
            shape(&[(-0.34,0.25),(0.34,0.25),(0.03,-0.28),(-0.03,-0.28)],pale);
            p.line_segment([v(-0.23,0.12),v(0.23,0.12)],Stroke::new(size*0.08,MINT));
        }
        Recipe::Smoothie|Recipe::Mixer|Recipe::Gin=>{
            shape(&[(-0.30,-0.34),(0.31,-0.34),(0.23,0.39),(-0.22,0.39)],bowl);
            shape(&[(-0.25,-0.14),(0.26,-0.14),(0.20,0.35),(-0.19,0.35)],if matches!(r,Recipe::Mixer|Recipe::Gin){pale}else{berries});
            p.line_segment([v(-0.23,-0.21),v(0.23,-0.21)],Stroke::new(size*0.065,INK));
            p.line_segment([v(0.14,-0.08),v(0.27,-0.53)],Stroke::new(size*0.06,MINT));
            if matches!(r,Recipe::Mixer|Recipe::Gin){p.circle_filled(v(0.28,-0.27),size*0.13,MINT);}
        }
        Recipe::Snack(RecipeId::IceCream|RecipeId::Cookies|RecipeId::FruitBowl)=>{
            shape(&[(-0.40,0.02),(0.40,0.02),(0.22,0.31),(-0.22,0.31)],bowl);
            for (x,y,col) in [(-0.21,-0.08,pale),(0.01,-0.21,INK),(0.22,-0.10,berries)]{p.circle_filled(v(x,y),size*0.15,col);}
        }
        _=>{
            shape(&[(-0.41,-0.01),(0.41,-0.01),(0.23,0.31),(-0.23,0.31)],bowl);
            p.line_segment([v(-0.37,-0.04),v(0.37,-0.04)],Stroke::new(size*0.10,pale));
            for x in [-0.18,0.0,0.18]{p.line_segment([v(x,-0.13),v(x+0.08,-0.37)],Stroke::new(size*0.055,DIM));}
        }
    }
}

impl Room {
    pub(super) fn recipe_hud_context(&self)->bool{
        kitchen_bounds(self.eye) && self.pointer.looking() && self.flight.is_none()
            && self.seat.is_none() && self.wheel.is_none() && !self.tv.visible
            && !self.speaker.visible && !self.decor.visible && !self.chess.viewing()
            && !self.displays.choosing() && self.sleep_fade==0.
    }
    pub(super) fn open_recipe_book119(&mut self){
        let portions=self.snack_preferences()[1].clamp(1,2);
        let book=&mut self.kitchen.galley.recipe_hud;
        book.portions=portions;
        book.open();
    }
    pub(super) fn recipe_hud_input(&mut self,ctx:&egui::Context,allowed:bool)->bool{
        if !allowed || !self.recipe_hud_context(){self.kitchen.galley.recipe_hud.picking=false;return false;}
        let mut commit=None;
        let mut closed=false;
        let mut open_book=false;
        let h=&mut self.kitchen.galley.recipe_hud;
        ctx.input_mut(|i|{
            if !h.picking && h.pinned.is_some() && i.modifiers==Modifiers::SHIFT
                && pressed(i,Key::J) && i.consume_key(Modifiers::SHIFT,Key::J){
                h.hidden=!h.hidden;
                if h.hidden{h.cancel_locate112();}
                return;
            }
            if !i.modifiers.any() && pressed(i,Key::J) && i.consume_key(Modifiers::NONE,Key::J){
                if h.picking{h.picking=false;closed=true;}else{open_book=true;}
                return;
            }
            if !h.picking{
                if h.locate112.is_some() && pressed(i,Key::Escape) && i.consume_key(Modifiers::NONE,Key::Escape){
                    h.cancel_locate112();closed=true;
                }
                return;
            }
            if pressed(i,Key::Escape) && i.consume_key(Modifiers::NONE,Key::Escape){h.picking=false;closed=true;return;}
            if pressed(i,Key::Tab){
                let back=i.modifiers==Modifiers::SHIFT;
                if (back || !i.modifiers.any()) && i.consume_key(if back{Modifiers::SHIFT}else{Modifiers::NONE},Key::Tab){
                    let old=SECTIONS.iter().position(|&x|x==h.section).unwrap_or(0);
                    h.set_section(SECTIONS[(old+if back{3}else{1})%4]);
                }
            }
            for (key,delta) in [(Key::ArrowUp,-1isize),(Key::ArrowDown,1),(Key::ArrowLeft,0),(Key::ArrowRight,0)]{
                if pressed(i,key) && i.consume_key(Modifiers::NONE,key){
                    if delta==0{h.detail144=key==Key::ArrowRight;continue;}
                    let ids=&h.visible;
                    if !ids.is_empty(){
                        let old=ids.iter().position(|&x|x==h.chosen).unwrap_or(0);
                        h.chosen=ids[(old as isize+delta).clamp(0,ids.len() as isize-1) as usize];
                    }
                }
            }
            if pressed(i,Key::Enter) && i.consume_key(Modifiers::NONE,Key::Enter) && h.visible.contains(&h.chosen){commit=Some(h.chosen);}
        });
        if open_book{self.open_recipe_book119();}
        if let Some(i)=commit{self.cookbook_commit(i,false);}
        let picking=self.kitchen.galley.recipe_hud.picking;
        if picking{ctx.set_cursor_icon(egui::CursorIcon::Default);}
        picking || closed || commit.is_some()
    }
    pub(super) fn recipe_pin_visible110(&self,rect:Rect)->bool{
        let h=&self.kitchen.galley.recipe_hud;
        self.kitchen.session.is_none() && self.recipe_hud_context() && !h.picking && !h.hidden
            && h.pinned.is_some() && rect.width()>=260. && rect.height()>=164.
    }
    fn ingredient_goal112(&self,id:usize)->(Words,super::Object,Vec3){
        use super::Object::*;
        let k=&self.kitchen;
        let d=if (4..=6).contains(&id){0}else{1};
        if let Some(goal)=self.held_package_goal123(true){return goal;}
        if k.stock.board_busy(){
            return (("К разделочной доске","Go to the prep board"),StockLanding,super::kitchen::BOARD);
        }
        if d==0{
            for j in 0..3{if k.stock.slide[j]>0.001 && (j!=if id==6{2}else{0}||k.stock.restock_needed(id)){
                return (("Задвинь ящик","Close the drawer"),FreezerTray(j),k.stock.grip(j));
            }}
        }
        if k.stock.restock_needed(id){return (("Закрой дверцу для пополнения","Close to restock"),Fridge(d),k.grip(d));}
        if k.doors[d]<[0.93,0.72][d]{return (if d==0{("Открой морозилку","Open the freezer")}else{("Открой холодильник","Open the fridge")},Fridge(d),k.grip(d));}
        if d==0{
            let j=if id==6{2}else{0};
            if k.stock.slide[j]<0.99{return (if j==0{("Выдвини нижний ящик","Open the bottom drawer")}else{("Выдвини верхний ящик","Open the top drawer")},FreezerTray(j),k.stock.grip(j));}
        }
        (super::fridge_stock::name(id),StockFood(id),self.stock_prompt_anchor108(StockFood(id)).unwrap_or(k.grip(d)))
    }
    fn carried_recipe_destination123(&self,recipe:Recipe)->Option<(Words,super::Object,Vec3)>{
        if self.kitchen.stock.held.is_none(){return None;}
        match recipe{
            Recipe::Smoothie if self.can_start_held_blend123()=>{
                let blender=super::appliances::Tool::Blender;
                Some((("Добавь ингредиент в блендер","Add the ingredient to the blender"),super::Object::Appliance(blender),blender.control()))
            }
            Recipe::Smoothie=>self.held_package_goal123(false),
            Recipe::Snack(_)=>self.held_package_goal123(true),
            _=>None,
        }
    }
    fn recipe_destination112(&self,r:Recipe)->Option<(super::Object,Vec3)>{
        use super::{Object::*,appliances::Tool,galley,kitchen,beverages,snacks};
        let k=&self.kitchen;
        let station=|i| (Station(i),k.galley.point(i));
        Some(match r{
            Recipe::Soup=>match k.phase{
                Phase::Empty if k.doors[1]<=0.66=>(Fridge(1),k.grip(1)),
                Phase::Empty=>(FridgeFood,kitchen::PRODUCE),
                Phase::Ready=>(Soup,kitchen::BOWL),
                Phase::Loaded if !k.powered=>(Stove,kitchen::CONTROL),
                _=>(Stove,kitchen::POT),
            },
            Recipe::Pizza=>station(galley::OVEN),
            Recipe::Snack(_) if k.stock.held.is_some()||k.stock.board_busy()=>(StockLanding,kitchen::BOARD),
            Recipe::Snack(_)=>(Snack,snacks::GRIP_POINT),
            Recipe::Eggs|Recipe::Pancakes=>(Pan,kitchen::PAN),
            Recipe::Espresso|Recipe::Latte=>station(galley::MACHINE),
            Recipe::Tea=>(Tea(3),kitchen::tea_point(3)),
            Recipe::Smoothie=>(Appliance(Tool::Blender),Tool::Blender.control()),
            Recipe::Gin|Recipe::Mixer=>{
                let garnish=if r==Recipe::Gin{k.beverages.gin_recipe().0==2}else{k.beverages.cookbook_mix_status().1>0};
                let o=if k.beverages.held.is_some() || k.beverages.flavor_hand.is_some(){Beverage(beverages::MIXED)}
                    else if garnish{
                        if k.beverages.needs_ice112(){
                            if k.doors[0]<0.93{return Some((Fridge(0),k.grip(0)));}
                            if k.stock.slide[1]<0.99{return Some((FreezerTray(1),k.stock.grip(1)));}
                            return Some((BarFlavor(0),self.flavor_origin(0)));
                        }
                        return Some((BarFlavor(1),self.flavor_origin(1)));
                    }
                    else if k.doors[1]<0.72{return Some((Fridge(1),k.grip(1)));}
                    else{Beverage(if r==Recipe::Mixer{0}else if !k.beverages.has_gin(){5}else{4})};
                (o,self.drink_prompt_anchor108(o)?)
            }
        })
    }
    pub(super) fn recipe_hud_view(&mut self,ui:&mut egui::Ui,rect:Rect,matrix:super::Mat4){
        if !self.recipe_hud_context(){return;}
        let ru=russian();
        self.kitchen.galley.recipe_hud.pickup_locate112(self.kitchen.stock.held);
        let h=&self.kitchen.galley.recipe_hud;
        // Explicit cookbook and pinning are independent of ambient room captions.
        if h.picking{self.cookbook_paint(ui,rect,ru);return;}
        let Some(recipe)=h.pinned.filter(|_|self.recipe_pin_visible110(rect)) else{return;};
        let p=ui.painter().with_clip_rect(rect);
        if let Some(i)=h.locate112{
            let i=if recipe==Recipe::Smoothie && matches!(i,5|10|11){
                self.kitchen.stock.smoothie_fruit112(self.kitchen.doors)
            }else{i};
            let (label,obj,at)=self.ingredient_goal112(i);
            let title=text(super::fridge_stock::name(i),ru);
            let step=text(label,ru);
            let body=if title==step{format!("{} {title}",if ru{"Возьми"}else{"Take"})}else{format!("{title}  ·  {step}")};
            super::wheel::ingredient_objective119(&p,rect,&body,obj,false);
            if super::wheel::recipe_goal_visible115(&p){
                let caption=if matches!(obj,super::Object::StockFood(_)){title}else{step};
                let _=self.ingredient_locator119(&p,rect,matrix,obj,at,caption);
            }
            return;
        }

        let s=describe(&self.kitchen,recipe,ru);
        let active=s.complete.min(3);
        let ready=active==3;
        let carry=self.carried_recipe_destination123(recipe);
        if !ready && s.progress.is_none() && super::wheel::recipe_goal_visible115(&p){
            if let Some((words,obj,point))=carry{
                let _=self.ingredient_locator119(&p,rect,matrix,obj,point,text(words,ru));
            }else if let Some((obj,point))=self.recipe_destination112(recipe){
                self.guide112(&p,rect,matrix,obj,point);
            }
        }
        let line=if ready{text(("Готово","Ready"),ru)}
            else if let Some((words,_,_))=carry{text(words,ru)}
            else{text(s.steps[active],ru)};
        let detail=if ready{recipe.name(ru).to_owned()}else if let Some((_,sec))=s.progress{
            format!("{}   ·   {:.0} {}",recipe.name(ru),sec.ceil().max(1.),if ru{"с"}else{"s"})
        }else if let Some(note)=s.note{
            format!("{}   ·   {}",recipe.name(ru),text(note,ru))
        }else{format!("{}   ·   {} / 3",recipe.name(ru),active+1)};
        let fraction=if ready{1.}else{(active as f32+s.progress.map_or(0.,|v|v.0))/3.};
        super::wheel::recipe_objective115(&p,rect,line,Some(&detail),Some(fraction),ready);
    }
}

#[cfg(feature="room-dev")]
pub(super) fn screenshot(room:&mut Room,mode:&str)->bool{
    let mode=folio_qa_mode110(mode);
    let g=&mut room.kitchen.galley;
    let h=&mut g.recipe_hud;
    match mode {
        "details-smoothie"|"picker"|"picker-food"|"picker-dessert"|"picker-coffee"|"picker-drinks"|
        "details-ramen"|"details-latte"|"details-mixer"|"details-gin"|"details-farfalle"=>{
            h.pinned=None;h.open();
            let i=match mode{"details-smoothie"=>13,"picker-dessert"=>10,"picker-coffee"=>4,"picker-drinks"=>6,
                "details-ramen"=>7,"details-latte"=>5,"details-gin"=>16,"details-mixer"=>14,"details-farfalle"=>15,_=>0};
            h.section=Section::for_index(i);h.chosen=i;h.detail144=mode.starts_with("details-");h.portions=if i==7{2}else{1};h.available_only=false;
        }
        "details-ramen-low"=>{
            g.snacks=super::snacks::Snacks::default();
            for _ in 0..5{
                assert!(g.snacks.start());
                g.snacks.step(10.);
                assert!(g.snacks.eat());
            }
            h.open();h.set_section(Section::Meals);h.chosen=7;h.detail144=true;h.portions=2;h.available_only=false;
        }
        "picker-stock-empty"=>{
            h.open();h.set_section(Section::Coffee);h.chosen=4;h.portions=1;h.available_only=true;
        }
        "pizza"=>{
            let _=h.select(0);g.toppings=7;g.baked=7;g.oven=5.25;g.open[super::galley::OVEN]=false;
        }
        "latte"=>{
            let _=h.select(5);g.coffee=5.;g.latte=true;g.latte_art=2;g.latte_trace=1.;
        }
        "ramen"=>{
            let _=h.select(7);g.snacks.recipe_hud_qa_ramen();
        }
        "folio110-paused"=>{
            let _=h.select(0);g.toppings=7;g.baked=7;g.oven=5.25;g.open[super::galley::OVEN]=true;
        }
        "folio110-ready"=>{
            let _=h.select(0);g.toppings=7;g.baked=7;g.oven=12.;g.meal=3;
        }
        "folio110-hidden"=>{let _=h.select(7);h.hidden=true;}
        "free"=>{let _=h.select(FREE);}
        _=>return false,
    }
    true
}
#[cfg(feature="room-dev")]
fn folio_qa_mode110(mode:&str)->&str{
    match mode{
        "folio110-meals"=>"picker-food",
        "folio110-drinks"=>"details-gin",
        "folio110-shortage"=>"details-ramen-low",
        "folio110-empty"=>"picker-stock-empty",
        "folio110-next"=>"ramen",
        "folio110-timer"=>"pizza",
        _=>mode,
    }
}
#[cfg(feature="room-dev")]
pub(super) fn qa_camera(mode:&str)->(Vec3,Vec3){
    match folio_qa_mode110(mode){
        "pizza"=>(super::vec3(-2.18,1.61,7.22),super::vec3(-3.50,1.11,7.47)),
        "latte"=>(super::vec3(-2.62,1.46,4.95),super::vec3(-3.405,1.054,4.94)),
        "ramen"=>(super::vec3(-2.48,1.48,6.06),super::vec3(-3.34,0.98,6.02)),
        _=>(super::vec3(-1.59,1.60,5.98),super::vec3(-3.45,1.06,6.52)),
    }
}

#[cfg(feature="room-dev")]
pub(super) fn qa(){
    let mut k=Kitchen::default();
    for quick in [false,true]{
        let mut room=Room::default();
        room.kitchen.quick=quick;
        for (i,&recipe) in RECIPES.iter().enumerate(){
            assert!(room.recipe_destination112(recipe).is_some(),"no first target {i}");
            for ru in [true,false]{
                let v=describe(&room.kitchen,recipe,ru);
                assert!(v.steps.iter().all(|&x|!text(x,ru).is_empty()));
                for portions in 1..=2{
                    for item in book_ingredients(&room.kitchen,recipe,portions,ru){
                        assert!(!item.name.is_empty() && item.need>0);
                    }
                }
            }
        }
    }
    eprintln!("GUIDE112_OK routes=17 locales=2 modes=2 initial_targets=1");
    assert!(!kitchen_bounds(Vec3::ZERO));
    assert!(kitchen_bounds(super::vec3(-2.35,1.58,5.65)));
    assert!(!kitchen_bounds(super::vec3(-0.6,1.58,5.65)));
    let mut h=Hud::default();
    assert!(h.pinned.is_none()&&!h.picking);
    h.open();assert!(h.picking);
    assert_eq!(h.select(7),Some(RecipeId::Ramen));assert!(!h.picking);
    assert_eq!(h.select(15),Some(RecipeId::Farfalle));
    assert!(Section::Meals.ids().contains(&15));
    h.select(FREE);assert!(h.pinned.is_none() && !h.picking);
    assert_eq!(describe(&k,Recipe::Pizza,false).complete,0);
    k.galley.oven=5.;assert_eq!(describe(&k,Recipe::Pizza,false).complete,1);
    k.galley.open[4]=true;assert!(describe(&k,Recipe::Pizza,false).progress.is_none());
    k.galley.oven=12.;assert_eq!(describe(&k,Recipe::Pizza,false).complete,2);
    k.galley.meal=3;assert_eq!(describe(&k,Recipe::Pizza,false).complete,3);
    k.phase=Phase::Loaded;assert_eq!(describe(&k,Recipe::Soup,false).complete,1);
    k.phase=Phase::Ready;assert_eq!(describe(&k,Recipe::Soup,false).complete,2);
    k.phase=Phase::Served;assert_eq!(describe(&k,Recipe::Soup,false).complete,3);
    k.galley.coffee=5.;assert_eq!(describe(&k,Recipe::Latte,false).complete,0);
    k.galley.latte=true;assert_eq!(describe(&k,Recipe::Latte,false).complete,2);
    k.galley.latte_art=1;k.galley.latte_trace=1.;assert_eq!(describe(&k,Recipe::Latte,false).complete,3);
    for r in RecipeId::ALL {
        k.galley.snacks.selected=r;
        assert_eq!(describe(&k,Recipe::Snack(r),false).complete,0);
        assert!(k.galley.snacks.start());
        assert_eq!(describe(&k,Recipe::Snack(r),false).complete,1);
        k.galley.snacks.step(10.);
        assert_eq!(describe(&k,Recipe::Snack(r),false).complete,3);
        assert!(k.galley.snacks.eat());
    }
    assert!(SECTIONS.iter().flat_map(|s|s.ids()).all(|&i|i<RECIPES.len()));
    let mut seen=[0u8;RECIPES.len()];
    for section in SECTIONS{for &i in section.ids(){seen[i]+=1;}}
    assert!(seen.into_iter().all(|count|count==1));
    let mut depletion=Kitchen::default();
    for _ in 0..5{
        assert!(depletion.galley.snacks.start());
        depletion.galley.snacks.step(10.);
        assert!(depletion.galley.snacks.eat());
    }
    let ramen=Recipe::Snack(RecipeId::Ramen);
    assert!(book_in_stock(&depletion,ramen,1));
    assert!(!book_in_stock(&depletion,ramen,2));
    let amounts=book_ingredients(&depletion,ramen,2,true);
    assert_eq!(amounts[0].tally(true),"1/2");
    assert_eq!(amounts[0].shortage(),1);
    assert_ne!(describe_book123(&depletion,ramen,1,true).note,Some(COUNTER_REFILL123));
    assert_eq!(describe_book123(&depletion,ramen,2,true).note,Some(COUNTER_REFILL123));
    assert_eq!(describe(&Kitchen::default(),Recipe::Gin,true).note,Some(("Джин и тоник внизу на дверце","Gin and tonic on the lower door shelf")));
    eprintln!("BOOK123_TRUTH_OK draft portions, stock policy, correct door shelf");
    assert!(!book_choices(&depletion,Section::Meals,2,0,true).contains(&7));
    assert!(book_choices(&depletion,Section::Meals,1,0,true).contains(&7));
    assert_eq!(book_choices(&depletion,Section::Coffee,1,0,true),[4,5],"station ingredients must not make coffee unavailable");
    for recipe in RECIPES{
        for ru in [false,true]{
            let rows=book_ingredients(&Kitchen::default(),recipe,1,ru);
            assert!(!rows.is_empty() && rows.iter().all(|i|!i.name.is_empty() && i.need>0));
        }
    }
    assert_eq!(book_ingredients(&depletion,Recipe::Espresso,1,false)[0].tally(false),"On site");
    assert!(book_in_stock(&depletion,Recipe::Mixer,1));
    assert!(ingredient_site115(Recipe::Gin,2).is_some());
    eprintln!("COOKBOOK115_CATALOG_OK 17 recipes, real finite stock and station sources");
    assert_eq!(book_choices(&depletion,Section::Coffee,1,1<<5,false),[5,4]);
    assert_eq!(book_ingredients(&depletion,Recipe::Gin,1,false)[0].tally(false),"120/60 ml");
    eprintln!("COOKBOOK101_STOCK_OK draft_portions=2 real_counts=1 empty_filter=1");
    let legacy:crate::profile::RoomKitchenSettings=serde_json::from_str("{}").unwrap();
    assert!(!legacy.quick);
    assert!(serde_json::to_value(legacy).unwrap().get("quick").is_none());
    let quick:crate::profile::RoomKitchenSettings=serde_json::from_str("{\"quick\":true}").unwrap();
    let round_trip:crate::profile::RoomKitchenSettings=serde_json::from_value(serde_json::to_value(quick).unwrap()).unwrap();
    assert!(round_trip.quick);
    let mut locate=Hud::default();
    locate.pinned=Some(Recipe::Smoothie);
    locate.locate112=Some(10);
    locate.pickup_locate112(Some(2));
    assert_eq!(locate.locate112,Some(10),"yogurt is not a fruit pickup");
    locate.pickup_locate112(Some(11));
    assert!(locate.locate112.is_none(),"an alternate fruit satisfies the locate goal");
    locate.locate112=Some(2);
    locate.pickup_locate112(Some(5));
    assert_eq!(locate.locate112,Some(2),"berries do not satisfy a yogurt goal");
    assert!(locate.cancel_locate112());
    assert!(!locate.cancel_locate112());
    eprintln!("COOKBOOK115_LOCATE_OK");
    let mut held=Room::default();
    held.kitchen.quick=false;
    held.kitchen.stock.held=Some(1); // eggs cannot start the blender
    assert!(held.carried_recipe_destination123(Recipe::Smoothie).is_some_and(|(_,obj,_)|obj==super::Object::Fridge(1)));
    held.kitchen.doors[1]=1.;
    assert!(held.carried_recipe_destination123(Recipe::Smoothie).is_some_and(|(_,obj,_)|obj==super::Object::StockFood(1)));
    assert!(held.stock_choices(super::Object::StockFood(1)).contains(&super::Action::Inspect));
    held.kitchen.phase=Phase::Board;
    assert!(held.stock_choices(super::Object::StockLanding).is_empty(), "occupied board cannot advertise a no-op");
    assert!(held.kitchen_block_hint118(super::Object::StockLanding).is_some());
    held.stock_commit(super::Object::StockFood(1),super::Action::Inspect);
    assert!(held.kitchen.stock.held.is_none());
    held.kitchen.stock.held=Some(10);
    let blender=super::Object::Appliance(super::appliances::Tool::Blender);
    assert!(held.can_start_held_blend123() && held.carried_recipe_destination123(Recipe::Smoothie).is_some_and(|(_,obj,_)|obj==blender));
    held.kitchen.quick=true;
    assert!(!held.can_start_held_blend123() && held.carried_recipe_destination123(Recipe::Smoothie).is_some_and(|(_,obj,_)|obj==super::Object::StockFood(10)));
    eprintln!("DESTINATION123_OK manual fruit, wrong and quick mode, occupied bowl/board, real shelf return");
    let mut test=Room::default();
    test.set_kitchen_settings(round_trip);
    assert!(test.kitchen.quick && test.kitchen_settings().quick);
    test.set_kitchen_settings(legacy);
    assert!(!test.kitchen.quick);
    assert!(test.cookbook_action(Recipe::Snack(RecipeId::Ramen)).is_none(),"no remote cook");
    test.eye=super::vec3(-2.59,1.58,6.02);
    let dir=(super::snacks::GRIP_POINT-test.eye).normalize();
    test.yaw=(-dir.x).atan2(-dir.z);test.pitch=dir.y.asin();
    assert!(test.cookbook_action(Recipe::Snack(RecipeId::Ramen)).is_some(),"nearby actual native action");
    test.kitchen.galley.recipe_hud.portions=2;
    test.cookbook_commit(7,true);
    assert!(test.kitchen.session.is_some() && test.motion.is_none(),"manual waits for input");
    test.kitchen.session=None;test.kitchen.quick=true;
    test.cookbook_commit(7,true);
    assert!(test.motion.is_some() && test.snack_preferences()[1]==2);
    for _ in 0..120 {test.tick(0.016);}
    assert!(test.kitchen.galley.snacks.busy(),"cookbook uses actual recipe timer");
    assert!(test.cookbook_action(Recipe::Snack(RecipeId::Ramen)).is_none(),"no duplicate action while cooking");
    eprintln!("RECIPE_HUD_OK recipes=17 truthful_state=1 free_cook=1 kitchen_bounds=1");
    eprintln!("COOKBOOK84_OK categories=4 selection=1 start=1 remote_reject=1 portions=2");
}



// Book-only Clean Typography: protect the author's Russian word groups, use
// punctuation in place of long dashes, and balance short headings by width.
fn cookbook_typeset170(label:&str,ru:bool)->String{
    fn forward(w:&str)->bool{
        matches!(w, "в"|"во"|"с"|"со"|"к"|"ко"|"о"|"об"|"у"|"и"|"а"|"но"|"да"|"из"|"от"|"до"|"по"|"за"|
            "на"|"под"|"над"|"при"|"про"|"без"|"для"|"не"|"ни"|"что"|"как"|"или"|"чем"|"где"|"то"|"если"|"между"|"через")
    }
    fn backward(w:&str)->bool{matches!(w,"бы"|"б"|"же"|"ж"|"ли"|"ль")}
    fn clean(w:&str)->String{
        w.trim_matches(|c:char|!c.is_alphanumeric() && !matches!(c,'%'|'°'|'₽'|'№'|'§')).to_lowercase()
    }
    fn number(w:&str)->bool{
        !w.is_empty() && w.chars().all(|c|c.is_ascii_digit() || matches!(c,'.'|','|'/'|'-'))
            && w.chars().any(|c|c.is_ascii_digit())
    }
    fn unit(w:&str)->bool{
        matches!(w,"г"|"кг"|"мг"|"л"|"мл"|"см"|"мм"|"м"|"ч"|"с"|"сек"|"мин"|"минута"|"минуты"|"минут"|"дн"|"дня"|"суток"|"год"|"года"|"лет"|
            "порция"|"порции"|"порций"|"шт"|"ложка"|"ложки"|"ложек"|"чашка"|"чашки"|"чашек"|"ст"|"чайн"|"яйцо"|"яйца"|"яиц"|
            "дней"|"грамм"|"грамма"|"граммов"|"°"|"%"|"₽"|"ккал"|"g"|"kg"|"ml"|"l"|"s"|"sec"|"min"|"h"|"tsp"|"tbsp"|"oz"|"serving"|"servings")
    }
    let punct=label.replace(" — ",": ").replace(" – ",": ").replace('—',"-").replace('–',"-");
    let words=punct.split_ascii_whitespace().collect::<Vec<_>>();
    let plain=words.iter().map(|w|clean(w)).collect::<Vec<_>>();
    let mut out=String::with_capacity(punct.len()+8);
    for (i,word) in words.into_iter().enumerate(){
        if i!=0{
            let (prev,next)=(plain[i-1].as_str(),plain[i].as_str());
            let abbrev=ru && (matches!(prev,"г"|"ул"|"им"|"рис"|"стр") || prev=="т" && matches!(next,"д"|"п"|"е"))
                && out.ends_with('.');
            let glued=(ru && (forward(prev)||backward(next)||prev=="же"||abbrev))
                || number(prev) && unit(next) || matches!(prev,"№"|"§");
            out.push(if glued{'\u{00a0}'}else{' '});
        }
        out.push_str(word);
    }
    out
}

fn cookbook_heading170(p:&Painter,label:&str,ru:bool,font:FontId,color:Color,width:f32)->std::sync::Arc<egui::Galley>{
    let label=cookbook_typeset170(label,ru);
    let measure=|s:&str|p.layout_no_wrap(s.to_owned(),font.clone(),color).size().x;
    let mut best=None;
    if measure(&label)>width{
        for (i,_) in label.match_indices(' '){
            let (a,b)=(&label[..i],&label[i+1..]);
            let (wa,wb)=(measure(a),measure(b));
            if wa<=width && wb<=width{
                let delta=(wa-wb).abs();
                if best.as_ref().is_none_or(|(score,_)|delta<*score){best=Some((delta,i));}
            }
        }
    }
    let content=if let Some((_,i))=best{format!("{}\n{}",&label[..i],&label[i+1..])}else{label};
    let mut job=egui::text::LayoutJob::simple(content,font,color,width);
    job.wrap.max_rows=2;
    job.wrap.break_anywhere=false;
    p.layout_job(job)
}

#[cfg(test)]
mod cookbook_typography170_tests{
    use super::*;
    #[test]
    fn protects_russian_words_and_units_without_splitting_names(){
        assert_eq!(cookbook_typeset170("Вода для чая — 60 мл",true),"Вода для\u{a0}чая: 60\u{a0}мл");
        assert_eq!(cookbook_typeset170("А если бы в чайнике было 15 %",true),"А\u{a0}если\u{a0}бы в\u{a0}чайнике было 15\u{a0}%");
        assert_eq!(cookbook_typeset170("Шу пуэр · 60 ml",false),"Шу пуэр · 60\u{a0}ml");
        assert_eq!(cookbook_typeset170("5–7 минут",true),"5-7\u{a0}минут");
        assert_eq!(cookbook_typeset170("1 минута",true),"1\u{a0}минута");
        assert_eq!(cookbook_typeset170("2 минуты",true),"2\u{a0}минуты");
        assert_eq!(cookbook_typeset170("15 минут.",true),"15\u{a0}минут.");
    }
}

const BOOK_PNG:Option<&[u8]>=Some(include_bytes!("recipe95_food.png")); // RECIPE84_ATLAS_SLOT
const BOOK_VALID_TILES:u16=65535; // RECIPE84_VALID_TILES

fn paper_grain(ctx:&egui::Context)->egui::TextureHandle{
    // Fixed grain in page coordinates, shared by the two leaves.
    let mut seed=252u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>16};
    let mut img=egui::ColorImage::new([512,512],Color::TRANSPARENT);
    let pulp:Vec<i16>=(0..512*512).map(|_|(next()%19) as i16-9).collect();
    for y in 0..512{
        for x in 0..512{
            let i=y*512+x;
            let tooth=(pulp[i]*2+pulp[y*512+(x+1)%512]+pulp[(i+512)%pulp.len()])/3;
            let wash=pulp[y/16*32+x/16]/5;
            let shade=tooth+wash;
            img.pixels[i]=Color::from_rgb((247+shade).min(255) as u8,(239+shade) as u8,(218+shade) as u8);
        }
    }
    for _ in 0..1450{
        let x=next() as usize%512;
        let y=next() as usize%512;
        let slope=next() as i32%11-5;
        let color=if next()%2==0{Color::from_rgb(252,246,229)}else{Color::from_rgb(235,225,202)};
        for i in 0..(next() as usize%6+2){
            img[((x+i)%512,((y as i32+512+slope*i as i32/5) as usize)%512)]=color;
        }
    }
    ctx.load_texture("Cookbook paper",img,egui::TextureOptions::LINEAR_REPEAT)
}
const PAPER:Color=Color::from_rgb(249,244,225);
const DARK:Color=Color::from_rgb(39,49,39);
const MID:Color=Color::from_rgb(79,87,70);
const TEAL:Color=Color::from_rgb(36,72,58);
const ROSE:Color=Color::from_rgb(136,66,42);
const FOLIO110:Color=Color::from_rgb(26,49,40);
const HOVER110:Color=Color::from_rgb(241,234,214);
const SELECT170:Color=Color::from_rgb(231,231,210);
const CREAM110:Color=Color::from_rgb(255,248,230);
const PALE110:Color=Color::from_rgb(88,93,70);
const PAGE_W:f32=960.;
const PAGE_H:f32=568.;

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
enum Section { #[default] Meals, Desserts, Coffee, Drinks }
const SECTIONS:[Section;4]=[Section::Meals,Section::Desserts,Section::Coffee,Section::Drinks];
impl Section {
    fn ids(self)->&'static [usize]{
        match self{Self::Meals=>&[0,1,2,3,7,8,9,15],Self::Desserts=>&[10,11,12],
            Self::Coffee=>&[4,5],Self::Drinks=>&[6,13,14,16]}
    }
    fn for_index(i:usize)->Self{SECTIONS.into_iter().find(|s|s.ids().contains(&i)).unwrap_or_default()}
    fn words(self,ru:bool)->(&'static str,&'static str){
        let labels=match self{
            Self::Meals=>(("Еда","Meals"),("От быстрого перекуса до ужина.","From a quick bite to dinner.")),
            Self::Desserts=>(("Десерты","Desserts"),("Сладкое к чаю или просто так.","A sweet bite with tea or on its own.")),
            Self::Coffee=>(("Кофе","Coffee"),("Кофемашина возле холодильника.","From the machine beside the fridge.")),
            Self::Drinks=>(("Напитки","Drinks"),("Заварить, смешать или налить.","Steep, blend or pour.")),
        };
        (text(labels.0,ru),text(labels.1,ru))
    }
}

fn recipe_caption(r:Recipe,ru:bool)->&'static str{
    text(match r {
        Recipe::Pizza=>("Духовка · начинка на выбор","Oven · choose toppings"),
        Recipe::Soup=>("Плита · можно позвать помощника","Hob · optional help"),
        Recipe::Eggs|Recipe::Pancakes=>("Сковорода","Frying pan"),
        Recipe::Espresso|Recipe::Latte=>("Кофемашина","Espresso machine"),
        Recipe::Tea=>("Чайный уголок","Tea station"),
        Recipe::Smoothie=>("Компактный блендер","Countertop blender"),
        Recipe::Gin=>("Мини-бар · со льдом и лаймом","Mini-bar · ice and lime"),
        Recipe::Mixer=>("Мини-бар · свой микс","Mini-bar · your own blend"),
        Recipe::Snack(RecipeId::IceCream|RecipeId::Cookies|RecipeId::FruitBowl)=>("Сборка возле мойки","Plate by the sink"),
        Recipe::Snack(_)=>("Быстро у столешницы","Quick counter recipe"),
    },ru)
}

fn atlas_uv(i:usize,size:[usize;2])->Rect{
    let pad=vec2(0.65/size[0].max(1) as f32,0.65/size[1].max(1) as f32);
    let origin=egui::pos2((i%4) as f32*0.25,(i/4) as f32*0.25);
    Rect::from_min_max(origin+pad,origin+vec2(0.25,0.25)-pad)
}
fn dish_art(p:&Painter,rect:Rect,i:usize,r:Recipe,atlas:Option<&egui::TextureHandle>){
    if i==16{
        let c=rect.center();let r=rect.height().min(rect.width())*0.43;
        p.circle_filled(c+vec2(0.08,0.26)*r,r*0.82,Color::from_rgb(233,226,195));
        let ink=Color::from_rgb(50,103,96);
        let glass=Rect::from_center_size(c,vec2(r*1.01,r*1.76));
        p.rect_filled(glass,r*0.15,Color::from_rgb(243,254,240));
        p.rect_stroke(glass,r*0.15,Stroke::new(1.4,ink),StrokeKind::Inside);
        p.rect_filled(Rect::from_center_size(c+vec2(0.,0.17*r),vec2(0.83*r,1.17*r)),3.,Color::from_rgb(171,211,207));
        for j in 0..3{p.rect_filled(Rect::from_center_size(c+vec2((j%2) as f32*0.31-0.15,j as f32*0.35-0.31)*r,vec2(0.34,0.34)*r),4.,Color::from_white_alpha(192));}
        if r>22.{
            for j in 0..12{
                let f=j as f32;
                p.circle_filled(c+vec2((f*2.77).sin()*0.32,0.65-f*0.089)*r,r*0.025,Color::from_white_alpha(223));
            }
            p.line_segment([c+vec2(-0.34,-0.63)*r,c+vec2(-0.34,0.65)*r],Stroke::new(r*0.038,Color::WHITE));
        }
        let lime=c+vec2(0.45,-0.67)*r;
        p.circle_filled(lime,r*0.36,Color::from_rgb(96,148,71));p.circle_filled(lime,r*0.28,Color::from_rgb(228,237,156));
        for j in 0..6{p.line_segment([lime,lime+egui::Vec2::angled(j as f32*1.047)*r*0.28],Stroke::new(1_f32,Color::WHITE));}
        return;
    }
    let g=p.with_clip_rect(rect);
    let pad=(rect.height()*0.013).max(0.64);
    // Trim only the empty tile margins to make the rendered dish read
    // larger. The image itself remains centred and aspect-contained.
    if let Some(t)=atlas.filter(|_|(BOOK_VALID_TILES&(1u16<<i))!=0){
        let size=t.size();
        let ratio=size[0] as f32/size[1].max(1) as f32;
        let h=(rect.height()-2.*pad).min((rect.width()-2.*pad)/ratio.max(0.35));
        let photo=Rect::from_center_size(rect.center(),vec2(h*ratio,h));
        let tile_trim=0.25*if rect.height()>100.{0.072}else{0.055};
        let uv=atlas_uv(i,size).shrink(tile_trim);
        g.image(t.id(),photo,uv,Color::WHITE);
    }else{
        let c=rect.center();let r0=rect.height()*0.43;
        token(&g,c,r,r0*1.63);
    }
}
fn hit(ui:&mut egui::Ui,id:(&'static str,usize),rect:Rect)->egui::Response{
    ui.interact(rect,ui.id().with(id),egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand)
}

impl Room {
    fn cookbook_action(&self,recipe:Recipe)->Option<(super::Object,super::Action)>{
        use super::{Action,Object,appliances,galley,kitchen,snacks};
        let k=&self.kitchen;
        let g=&k.galley;
        if self.motion.is_some() || !self.recipe_hud_context() || k.beverages.held.is_some(){return None;}
        let (obj,action,point)=match recipe {
            Recipe::Pizza if g.open[galley::OVEN] && g.oven==0. =>
                (Object::Station(galley::OVEN),Action::On,g.point(galley::OVEN)),
            Recipe::Soup if k.phase==Phase::Loaded && !k.powered && !g.help =>
                (Object::Stove,Action::On,kitchen::CONTROL),
            Recipe::Eggs|Recipe::Pancakes if !k.fry.cooking =>
                (Object::Pan,if recipe==Recipe::Eggs{Action::Inspect}else{Action::On},kitchen::PAN),
            Recipe::Espresso|Recipe::Latte if g.coffee==0. =>
                (Object::Station(galley::MACHINE),if recipe==Recipe::Latte{Action::On}else{Action::Inspect},g.point(galley::MACHINE)),
            Recipe::Tea if k.brew==0. && !k.cups.contains(&true) =>
                (Object::Tea(3),Action::Inspect,kitchen::tea_point(3)),
            Recipe::Snack(_) if !g.snacks.busy() && g.snacks.ready.is_none() =>
                (Object::Snack,Action::Inspect,snacks::GRIP_POINT),
            Recipe::Smoothie if !g.appliances.running(appliances::Tool::Blender) && !g.appliances.ready(appliances::Tool::Blender) =>
                (Object::Appliance(appliances::Tool::Blender),Action::Inspect,appliances::Tool::Blender.control()),
            _=>return None,
        };
        // Native hit, physical reach, and same permissions as the action wheel.
        // Opening the book can never start the wrong appliance across the room.
        (self.eye.distance(point)<=self.settings.reach_m+0.03
            && self.target()==Some(obj) && self.available(obj).contains(&action)).then_some((obj,action))
    }
    fn cookbook_commit(&mut self,i:usize,cook:bool){
        let selected=RECIPES.get(i).copied();
        let action=if cook{selected.and_then(|r|self.cookbook_action(r))}else{None};
        if cook && action.is_none(){return;}
        let draft=self.kitchen.galley.recipe_hud.portions.clamp(1,2);
        if let Some(id)=self.kitchen.galley.recipe_hud.select(i){
            let season=self.snack_preferences()[2];
            self.set_snack_preferences([id as u8,draft,season]);
        }
        if let Some((object,action))=action{
            self.kitchen_choice(object,action);
        }
    }

    fn cookbook_paint(&mut self,ui:&mut egui::Ui,rect:Rect,ru:bool){
        // Only the room-dev capture shim narrows this modal explicitly. It lets
        // the RTX camera review the real single-leaf layout at a fixed window size.
        #[cfg(feature="room-dev")]
        let rect=if std::env::var("OPENANI_QA_COOKBOOK119").is_ok_and(|s|s.starts_with("narrow-")){
            Rect::from_center_size(rect.center(),vec2(rect.width().min(576.),rect.height().min(596.)))
        }else{rect};
        let wide=rect.width()>=810. && rect.height()>=480.;
        let (section,stars,recent,filter,portions,detail)={
            let h=&self.kitchen.galley.recipe_hud;
            (h.section,h.favorites,h.recent,h.available_only,h.portions.clamp(1,2),h.detail144)
        };
        let visible=book_choices(&self.kitchen,section,portions,stars,filter);
        let (idx,atlas,pinned)={
            let h=&mut self.kitchen.galley.recipe_hud;
            if !h.atlas_tried{
                h.atlas_tried=true;
                if let Some(img)=BOOK_PNG.and_then(|bytes|image::load_from_memory(bytes).ok()){
                    let img=img.to_rgba8();
                    let dims=[img.width() as usize,img.height() as usize];
                    if dims[0]<=1536 && dims[1]<=1536 && dims[0]%4==0 && dims[1]%4==0{
                        h.atlas=Some(ui.ctx().load_texture("OpenANImates cookbook atlas",
                            egui::ColorImage::from_rgba_unmultiplied(dims,img.as_raw()),egui::TextureOptions::LINEAR));
                    }
                }
            }
            if let Some(&first)=visible.first(){if !visible.contains(&h.chosen){h.chosen=first;}}
            h.visible.clone_from(&visible);
            (h.chosen.min(RECIPES.len()-1),h.atlas.clone(),h.pinned)
        };
        let chosen=RECIPES[idx];
        let v=describe_book123(&self.kitchen,chosen,portions,ru);
        let ingredients=book_ingredients(&self.kitchen,chosen,portions,ru);
        let fit=if wide{1136.}else{572.};
        let size=vec2((rect.width()-24.).min(fit),(rect.height()-28.).min(640.));
        if size.x<220. || size.y<270.{return;}
        let compact=size.y<510.;
        let page=Rect::from_center_size(rect.center(),size);
        let p=ui.painter().clone();
        p.rect_filled(ui.clip_rect(),0.,Color::from_black_alpha(94));
        p.rect_filled(page.translate(vec2(0.,6.)).expand(2.),10.,Color::from_black_alpha(85));
        p.rect_filled(page,10.,FOLIO110);
        let paper=page.shrink(8.);
        p.rect_filled(paper.translate(vec2(0.,3.)),5.,Color::from_rgb(200,184,149));
        p.rect_filled(paper,5.,PAPER);
        let grain=self.kitchen.galley.recipe_hud.paper.get_or_insert_with(||paper_grain(ui.ctx()));
        p.image(grain.id(),paper.shrink(1.),Rect::from_min_size(Pos2::ZERO,paper.size()/512.),Color::WHITE);
        if wide{
            let mid=paper.left()+paper.width()*0.43;
            for i in 0..14{
                let a=egui::pos2(mid-i as f32,paper.top()+3.);
                p.line_segment([a,a+vec2(0.,paper.height()-6.)],Stroke::new(1_f32,Color::from_black_alpha(28-i*2)));
                let b=a+vec2(2.*i as f32+1.,0.);
                p.line_segment([b,b+vec2(0.,paper.height()-6.)],Stroke::new(1_f32,Color::from_black_alpha(14-i)));
            }
        }
        let leaf=|right:bool|{
            if !wide{paper.shrink(12.)}
            else{
                let c=paper.left()+paper.width()*0.43;
                if right{Rect::from_min_max(egui::pos2(c,paper.top()),paper.max).shrink(22.)}
                else{Rect::from_min_max(paper.min,egui::pos2(c,paper.bottom())).shrink(22.)}
            }
        };
        let l=leaf(false);let r=leaf(true);
        let book_font=if ui.ctx().data(|d|d.get_temp::<bool>(egui::Id::new("cookbook-serif-ready"))).unwrap_or(false){
            egui::FontFamily::Name("cookbook-serif".into())
        }else{egui::FontFamily::Proportional};
        let title=|zone:Rect,label:&str,size:f32,ink:Color|{
            let font=FontId::new(size,book_font.clone());
            let g=cookbook_heading170(&p,label,ru,font,ink,zone.width());
            let height=g.size().y;
            p.with_clip_rect(zone).galley(zone.min,g,ink);
            height
        };
        let set=|x,y,label:&str,font:FontId,ink,width,rows|{
            if width<=0.{return;}
            let mut job=egui::text::LayoutJob::simple(cookbook_typeset170(label,ru),font,ink,width);
            job.wrap.max_rows=rows;
            job.wrap.break_anywhere=false;
            let g=p.layout_job(job);
            p.galley(egui::pos2(x,y-g.size().y*0.5),g,ink);
        };
        let word=|x,y,label:&str,sz,ink,width|set(x,y,label,FontId::proportional(sz),ink,width,1);
        let button=|ui:&mut egui::Ui,id:&'static str,n:usize,zone:Rect,label:&str,accent:bool|{
            let resp=hit(ui,(id,n),zone);
            let primary=accent;
            let hot=resp.hovered()||resp.has_focus();
            let fill=if primary{if hot{Color::from_rgb(45,105,82)}else{TEAL}}
                else if hot{Color::from_rgb(230,213,181)}else{HOVER110};
            p.rect_filled(zone,7.,fill);
            if resp.has_focus(){p.rect_stroke(zone.shrink(1.),3.,Stroke::new(1_f32,if primary{CREAM110}else{TEAL}),StrokeKind::Inside);}
            let ink=if primary{CREAM110}else{TEAL};
            let fs=if id=="144close"||id=="144fav"{20.}else if primary && zone.width()>130.{16.}
                else if id=="144locate"{13.}else{14.};
            let label_w=p.layout_no_wrap(cookbook_typeset170(label,ru),FontId::proportional(fs),ink).size().x;
            word(zone.left()+((zone.width()-label_w)*0.5).max(5.),zone.center().y,label,fs,ink,zone.width()-10.);
            if id=="144fav" {
                return resp.on_hover_text(text(if accent{("Убрать из избранного","Remove favorite")}else{("В избранное","Add favorite")},ru)).clicked();
            }
            resp.clicked()
        };
        let close_box=Rect::from_min_size(r.right_top()-vec2(32.,0.),vec2(32.,28.));
        if button(ui,"144close",0,close_box,"×",false){self.kitchen.galley.recipe_hud.picking=false;return;}
        let bottom_l=l.bottom()-32.;let bottom_r=r.bottom()-40.;
        let mut inspect=None;let mut aux=None;let mut section_switch=None;let mut locate=None;
        let mut toggle_mode=false;let mut toggle_filter=false;let mut toggle_star=false;
        let mut go=None;let mut new_portions=None;let mut clear=false;let mut back=false;
        if wide || !detail{
            let book_size=if l.width()<300.{24.}else if compact{27.}else{34.};
            let header_width=if wide{l.width()}else{l.width()-34.};
            let header_height=if header_width<245.{56.}else{42.};
            title(Rect::from_min_size(l.min,vec2(header_width,header_height)),text(("Книга рецептов","Cookbook"),ru),book_size,DARK);
            let tab_y=l.top()+header_height+if compact{0.}else{7.};
            let w=l.width()*0.25;
            for (j,s) in SECTIONS.into_iter().enumerate(){
                let tab=Rect::from_min_size(egui::pos2(l.left()+j as f32*w,tab_y),vec2(w-3.,27.));
                if button(ui,"144tab",j,tab,s.words(ru).0,s==section){section_switch=Some(s);}
            }
            let y=tab_y+35.;
            let filter_w=(l.width()*0.49).min(150.);
            toggle_filter=button(ui,"144stockfilter",0,Rect::from_min_size(egui::pos2(l.left(),y),vec2(filter_w,27.)),
                text(if filter{("Показать все","Show all")}else{("Только в наличии","In stock only")},ru),filter);
            if let Some(j)=recent.filter(|&j|(j as usize)<RECIPES.len()){
                if button(ui,"144recent",j as usize,Rect::from_min_size(egui::pos2(l.right()-l.width()*0.45,y),vec2(l.width()*0.45,27.)),
                    text(("Последний","Last recipe"),ru),false){aux=Some(j as usize);}
            }
            let list_y=y+36.;
            let row_h=((bottom_l-list_y-8.)/visible.len().max(1) as f32).clamp(15.,if compact{42.}else{82.});
            let index_width=l.width();
            for (j,&item) in visible.iter().enumerate(){
                let zone=Rect::from_min_size(egui::pos2(l.left(),list_y+j as f32*row_h),vec2(index_width,row_h));
                let choose=hit(ui,("144recipe",item),zone);
                let selected=idx==item;
                if selected||choose.hovered()||choose.has_focus(){
                    p.rect_filled(zone.shrink2(vec2(0.,1.)),7.,if selected{Color::from_rgb(219,232,208)}else{HOVER110});
                    if selected{p.rect_filled(Rect::from_center_size(zone.left_center()+vec2(2.,0.),vec2(4.,row_h*0.62)),2.,TEAL);}
                }
                if choose.has_focus(){p.rect_stroke(zone.shrink(1.),6.,Stroke::new(1_f32,TEAL),StrokeKind::Inside);}
                let mut tx=zone.left()+12.;
                if row_h>=33. && index_width>245.{
                    let h=(row_h-5.).min(62.);
                    dish_art(&p,Rect::from_center_size(zone.left_center()+vec2(10.+h*0.65,0.),vec2(h*1.3,h)),item,RECIPES[item],atlas.as_ref());
                    tx+=h*1.3+6.;
                }
                let font=FontId::new(if row_h<27.{14.}else if compact{17.}else{19.},book_font.clone());
                let cy=zone.center().y;
                let subtitle=row_h>=57.;
                set(tx,cy-if subtitle{10.}else{0.},RECIPES[item].name(ru),font,DARK,zone.right()-tx-34.,1);
                if subtitle{word(tx,cy+13.,recipe_caption(RECIPES[item],ru),13.,MID,zone.right()-tx-28.);}
                if stars&(1<<item)!=0{word(zone.right()-29.,cy,"★",16.,ROSE,22.);}
                else if !wide{word(zone.right()-22.,cy,"›",20.,TEAL,18.);}
                if choose.clicked(){inspect=Some(item);}
            }
            if visible.is_empty(){
                word(l.left()+8.,list_y+13.,text(("Нет рецептов с текущими запасами","No recipes match current stock"),ru),15.,MID,l.width()-16.);
            }
            let free_y=bottom_l;
            clear=button(ui,"144free",0,Rect::from_min_size(egui::pos2(l.left(),free_y),vec2(l.width(),32.)),
                text(("Готовить без рецепта","Cook without a recipe"),ru),false);
        }
        if (wide || detail) && !visible.is_empty(){
            let x=r.left();let w=r.width();let y=r.top();
            if !wide{
                back=button(ui,"144back",0,Rect::from_min_size(r.min,vec2(w*0.31,28.)),
                    text(("Оглавление","Contents"),ru),false);
            }
            let mode_x=if wide{x}else{x+w*0.32};
            let half=((r.right()-mode_x-72.)*0.5).min(112.);
            for (i,quick) in [false,true].into_iter().enumerate(){
                let zone=Rect::from_min_size(egui::pos2(mode_x+i as f32*half,y),vec2(half-2.,28.));
                let caption=if quick{("Быстро","Quick")}else{("Вручную","Hands-on")};
                if button(ui,"145mode",i,zone,text(caption,ru),self.kitchen.quick==quick){
                    toggle_mode=self.kitchen.quick!=quick;
                }
            }
            let fav=stars&(1<<idx)!=0;
            toggle_star=button(ui,"144fav",idx,Rect::from_min_size(egui::pos2(r.right()-68.,y),vec2(32.,28.)),
                if fav{"★"}else{"☆"},fav);
            let is_snack=matches!(chosen,Recipe::Snack(_));
            let rows=ingredients.len().max(1);
            let dense=r.height()<395.;
            let ing_row=if dense{28.}else if compact{30.}else{37.};
            let step_h=if dense{21.}else if compact{25.}else{34.};
            let intro_y=y+if compact{34.}else{42.};
            let inline_portions=is_snack && w>=300.;
            let serving_drop=if is_snack && !inline_portions{31.}else{0.};
            let ingredient_first=if dense{38.}else{46.};
            let ingredient_tail=if compact{23.}else{32.};
            let method_first=step_h*0.5+if dense{25.}else{31.};
            let desired_art=if dense{70.}else if compact{82.}else{(r.height()*0.25).clamp(87.,148.)};
            // About 110px in a normal spread; at small heights art gives space
            // back to stock and real steps before we truncate a step.
            let need_after_hero=14.+ingredient_first+serving_drop+(rows-1) as f32*ing_row
                +ingredient_tail+method_first+2.5*step_h+3.;
            let headroom=(bottom_r-intro_y-need_after_hero).max(35.);
            let art_h=desired_art.min(headroom);
            let art=Rect::from_min_size(egui::pos2(x+w*0.57,intro_y),vec2(w*0.43,art_h));
            dish_art(&p,art,idx,chosen,atlas.as_ref());
            let desc_width=w*0.54;
            let dish_size=if w<300.{21.}else if dense{25.}else if w<410.{29.}else{35.};
            let title_h=(if dense{57.0_f32}else{86.}).min(art_h+6.);
            let offset=((art_h-96.)*0.5).max(3.);
            let used=title(Rect::from_min_size(egui::pos2(x,intro_y+offset),vec2(desc_width,title_h)),chosen.name(ru),dish_size,DARK);
            let ingred_y=intro_y+art_h+14.;
            let meta_y=intro_y+offset+used+12.;
            if meta_y+13.<ingred_y {
                if dense{word(x,meta_y,recipe_caption(chosen,ru),13.,MID,desc_width);}
                else{set(x,meta_y+3.,recipe_caption(chosen,ru),FontId::proportional(13.),MID,desc_width,2);}
            }
            title(Rect::from_min_size(egui::pos2(x,ingred_y),vec2(if inline_portions{w-155.}else{w},25.)),
                text(("Ингредиенты","Ingredients"),ru),if dense{17.}else{20.},TEAL);
            if is_snack{
                let serve_x=if inline_portions{r.right()-145.}else{x};
                let serve_y=ingred_y+if inline_portions{-4.}else{25.};
                word(serve_x,serve_y+14.,text(("Порции","Servings"),ru),13.,MID,65.);
                for n in 1..=2u8{
                    let at=egui::pos2(serve_x+68.+38.*f32::from(n-1),serve_y);
                    if button(ui,"144serves",n as usize,Rect::from_min_size(at,vec2(34.,28.)),
                        &n.to_string(),n==portions){new_portions=Some(n);}
                }
            }
            let first_iy=ingred_y+ingredient_first+serving_drop;
            for (j,item) in ingredients.iter().copied().enumerate(){
                let iy=first_iy+ing_row*j as f32;
                let src=if item.added||self.kitchen.session.is_some(){None}else{match chosen{
                    Recipe::Snack(id)=>super::snacks::Snacks::ingredient_parcel112(id,j),
                    Recipe::Smoothie if !self.kitchen.quick=>Some(if j==0{self.kitchen.stock.smoothie_fruit112(self.kitchen.doors)}else{2}),
                    _=>None,
                }};
                let locate_w=if ru{58.}else{68.};
                let space=if src.is_some(){w-locate_w-12.}else{w};
                let left=space*0.44;
                word(x+6.,iy,item.name,15.,DARK,left-10.);
                let unit=if item.ml{text((" мл"," ml"),ru)}else{""};
                let details=if item.added||item.available==u16::MAX{item.tally(ru)}
                    else if ru{format!("Нужно {}{}, есть {}{}",item.need,unit,item.available,unit)}
                    else{format!("Need {}{}, have {}{}",item.need,unit,item.available,unit)};
                word(x+left,iy,&details,if compact{13.}else{14.},if item.missing(){ROSE}else{MID},space-left);
                if let Some(id)=src{
                    let zone=Rect::from_center_size(egui::pos2(r.right()-locate_w*0.5,iy),vec2(locate_w,27.));
                    if button(ui,"144locate",j,zone,text(("Где?","Where?"),ru),false){locate=Some(id);}
                }
            }
            let method=first_iy+(rows-1) as f32*ing_row+ingredient_tail;
            title(Rect::from_min_size(egui::pos2(x,method),vec2(w,25.)),text(("Приготовление","Method"),ru),if dense{17.}else{20.},TEAL);
            let mut after_steps=method+method_first;
            for (j,step) in v.steps.into_iter().enumerate(){
                let sy=method+method_first+j as f32*step_h;
                if sy+step_h*0.5>bottom_r-2.{break;}
                let active=j==v.complete;
                if active{p.rect_filled(Rect::from_min_size(egui::pos2(x,sy-step_h*0.5),vec2(w,step_h-1.)),3.,SELECT170);}
                p.circle_filled(egui::pos2(x+15.,sy),(step_h*0.43).min(11.),if active{TEAL}else{HOVER110});
                p.text(egui::pos2(x+15.,sy),egui::Align2::CENTER_CENTER,(j+1).to_string(),FontId::proportional(13.),if active{CREAM110}else{TEAL});
                set(x+34.,sy,text(step,ru),FontId::proportional(if compact{14.}else{15.}),if active{DARK}else{MID},w-39.,if step_h>=29.{2}else{1});
                after_steps=sy+step_h*0.5;
            }
            let note_y=after_steps+15.;

            if note_y+21.<bottom_r{
                if let Some((_,seconds))=v.progress{
                    word(x,note_y,&format!("{}: {:.0} {}",text(("Осталось","Time left"),ru),seconds.ceil(),text(("с","s"),ru)),13.,TEAL,w);

                }else if let Some(note)=v.note{
                    word(x,note_y,text(note,ru),13.,TEAL,w);

                }
            }
            let start_allowed=self.kitchen.session.is_none()&&self.cookbook_action(chosen).is_some();
            let label=if start_allowed{text(("Начать готовить","Start cooking"),ru)}
                else if pinned==Some(chosen)&&(v.complete>0||v.progress.is_some()){text(("Продолжить","Continue"),ru)}
                else{text(("Показать первый шаг","Show first step"),ru)};
            let cta=Rect::from_min_size(egui::pos2(x,bottom_r),vec2(w,40.));
            if button(ui,"144start",idx,cta,label,true){go=Some(start_allowed);}
        }else if !wide&&detail{
            if button(ui,"144emptyback",0,Rect::from_min_size(r.min,vec2(r.width()-35.,32.)),text(("Оглавление","Contents"),ru),false){back=true;}
        }
        if toggle_mode{self.kitchen.quick=!self.kitchen.quick;}
        else if toggle_filter{self.kitchen.galley.recipe_hud.available_only=!filter;}
        else if toggle_star{self.kitchen.galley.recipe_hud.favorites^=1<<idx;}
        else if let Some(j)=aux{let h=&mut self.kitchen.galley.recipe_hud;h.available_only=false;h.set_section(Section::for_index(j));h.chosen=j;h.detail144=true;}
        else if let Some(id)=locate{self.cookbook_commit(idx,false);self.kitchen.galley.recipe_hud.locate112=Some(id);}
        else if let Some(start)=go{self.cookbook_commit(idx,start);}
        else if clear{self.cookbook_commit(FREE,false);}
        else if back{self.kitchen.galley.recipe_hud.detail144=false;}
        else if let Some(s)=section_switch{self.kitchen.galley.recipe_hud.set_section(s);}
        else if let Some(j)=inspect{let h=&mut self.kitchen.galley.recipe_hud;h.chosen=j;h.detail144=true;}
        else if let Some(n)=new_portions{self.kitchen.galley.recipe_hud.portions=n;}
    }
}

#[cfg(feature="room-dev")]
fn cookbook_aim119(room:&mut Room,eye:Vec3,target:Vec3) {
    room.eye=eye;
    let ray=(target-eye).normalize();
    room.pitch=ray.y.asin(); room.yaw=(-ray.x).atan2(-ray.z);
}
#[cfg(feature="room-dev")]
fn cookbook_key119(room:&mut Room,key:Key) -> bool {
    use egui::{Event, RawInput};
    let screen=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let input=RawInput{screen_rect:Some(screen),events:vec![Event::Key {
        key,physical_key:Some(key),pressed:true,repeat:false,modifiers:Modifiers::NONE,
    }],..Default::default()};
    // Each discrete press is a real egui frame. As in Room::update,
    // the folio modal first refuses input before E may reach world controls.
    let ctx=egui::Context::default();
    let _=ctx.run(input,|ctx|{
        if !room.recipe_hud_input(ctx,true) {
            ctx.input(|i|room.compact_interaction_input(i,screen));
        }
    });
    room.kitchen.galley.recipe_hud.picking
}
#[cfg(feature="room-dev")]
pub(super) fn verify_cookbook119() {
    use super::{Object,kitchen,galley};
    let mut room=Room::default();
    let eye=super::vec3(-2.75,1.59,7.82);
    cookbook_aim119(&mut room,eye,BOOK_CENTRE);
    assert!(room.aim(true).0==Some(Object::Cookbook),"native ray must hit actual book bounds");
    assert!(room.target()==Some(Object::Cookbook),"world focus must expose physical book");
    assert!(cookbook_key119(&mut room,Key::E),"E on the book must open the existing folio");
    assert!(!cookbook_key119(&mut room,Key::Escape),"Esc must close the existing folio");
    assert!(cookbook_key119(&mut room,Key::J),"J must still open the same folio");
    assert!(!cookbook_key119(&mut room,Key::J),"J still toggles the folio closed");
    room.kitchen.phase=Phase::Board;
    let board=kitchen::BOARD;
    cookbook_aim119(&mut room,super::vec3(-2.52,1.58,board.z),board);
    assert!(room.aim(true).0==Some(Object::Prep),"book must not mask the prep-board ray");
    room.kitchen.phase=Phase::Empty;
    let kettle=room.kitchen.galley.point(galley::KETTLE);
    cookbook_aim119(&mut room,super::vec3(-2.53,1.58,kettle.z),kettle);
    assert!(room.aim(true).0==Some(Object::Station(galley::KETTLE)),"kettle retains its native ray");
    eprintln!("COOKBOOK119 PASS native book ray / E / Esc / J toggle / prep / kettle");
}
#[cfg(feature="room-dev")]
pub(super) fn cookbook_camera119(room:&mut Room,mode:&str,aspect:f32)->Option<(Vec3,super::Mat4)> {
    use super::{Object, Mat4};
    if mode=="check252"{
        static CHECK:std::sync::OnceLock<()>=std::sync::OnceLock::new();
        CHECK.get_or_init(||{qa();verify_cookbook119();verify_controls252();});
    }
    let recipe_id=match mode{
        "look"=>None,
        "check252"|"open"|"pizza"=>Some(0),
        "dessert"|"narrow-dessert"|"narrow-index"=>Some(10),
        "long"|"narrow-long"=>Some(12),
        "espresso"=>Some(4),
        "smoothie"=>Some(13),
        "gin"=>Some(16),
        _=>return None,
    };
    let eye=super::vec3(-2.75,1.59,7.82);
    cookbook_aim119(room,eye,BOOK_CENTRE);
    assert!(room.target()==Some(Object::Cookbook),"present the native cookbook world target");
    room.show_interaction_hints=true;
    if let Some(id)=recipe_id.filter(|_|!room.kitchen.galley.recipe_hud.picking){
        assert!(cookbook_key119(room,Key::E),"open screenshot must traverse native E");
        let h=&mut room.kitchen.galley.recipe_hud;
        h.set_section(Section::for_index(id));
        h.chosen=id;
        h.detail144=mode!="narrow-index";
        h.portions=if mode=="dessert"||mode=="narrow-dessert"{2}else{1};
        eprintln!("COOKBOOK173_VIEW mode={mode} recipe={id} detail={} portions={}",h.detail144,h.portions);
    }
    Some((eye,Mat4::perspective_rh_gl(65.89f32.to_radians(),aspect,0.035,96.)*Mat4::look_at_rh(eye,BOOK_CENTRE,Vec3::Y)))
}

#[cfg(feature="room-dev")]
fn verify_controls252(){
    use egui::{Event,RawInput};
    let ctx=egui::Context::default();
    let screen=Rect::from_min_size(Pos2::ZERO,vec2(1100.,710.));
    let mut room=Room::default();
    room.kitchen.galley.recipe_hud.picking=true;
    let click=|room:&mut Room,x,y|{
        let pos=egui::pos2(x,y);
        for down in [None,Some(true),Some(false)]{
            let mut events=vec![Event::PointerMoved(pos)];
            if let Some(pressed)=down{
                events.push(Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:Modifiers::NONE});
            }
            let _=ctx.run(RawInput{screen_rect:Some(screen),events,..Default::default()},|ctx|{
                egui::CentralPanel::default().show(ctx,|ui|room.cookbook_paint(ui,screen,true));
            });
        }
    };
    click(&mut room,193.,126.);
    assert!(room.kitchen.galley.recipe_hud.section==Section::Desserts);
    click(&mut room,175.,390.);
    assert_eq!(room.kitchen.galley.recipe_hud.chosen,12);
    click(&mut room,1005.,80.);
    assert_ne!(room.kitchen.galley.recipe_hud.favorites & (1<<12),0);
    click(&mut room,655.,80.);
    assert!(room.kitchen.quick);
    click(&mut room,1040.,80.);
    assert!(!room.kitchen.galley.recipe_hud.picking);
    eprintln!("BOOK252 PASS tabs, dish, favorite, quick mode, close");
}
