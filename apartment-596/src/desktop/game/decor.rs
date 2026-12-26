//! A cutaway of the same apartment. Only applied choices enter the profile.
use crate::profile::DecorSettings;
use super::{Mat4,Room,Vec3,russian,vec3};
use eframe::egui::{self,Align2,Color32 as Ink,FontId,Key,Rect,Sense,Stroke,vec2};

const ROOMS:[(&str,&str,[f32;4]);4]=[
    ("Спальня","Bedroom",[-3.,-3.,3.,3.]),
    ("Зал и кухня","Living & kitchen",[-4.,3.,4.,9.8]),
    ("Прихожая","Entry",[3.94,3.,5.3,4.59]),
    ("Санузел","Bathroom",[4.,4.59,6.6,7.]),
];
const PAPERS:[(&str,&str,[u8;3]);9]=[
    ("Исходные","Original",[213,216,208]),
    ("Молоко","Milk",[253,243,224]),
    ("Пудра","Powder",[248,219,221]),
    ("Персик","Peach",[250,219,194]),
    ("Мёд","Honey",[249,234,184]),
    ("Шалфей","Sage",[210,227,201]),
    ("Мята","Mint",[194,228,219]),
    ("Небо","Sky",[204,224,244]),
    ("Сирень","Lilac",[224,215,243]),
];

const FLOOR_COLORS:[(&str,&str,[u8;3]);9]=[
    ("Базовый","Default",[219,202,180]),
    ("Айвори","Ivory",[242,235,222]),
    ("Песок","Sand",[227,206,173]),
    ("Карамель","Caramel",[195,145,111]),
    ("Какао","Cocoa",[136,101,96]),
    ("Туман","Mist",[199,210,212]),
    ("Эвкалипт","Eucalyptus",[171,197,185]),
    ("Сланец","Slate",[119,138,159]),
    ("Графит","Graphite",[77,86,101]),
];
const WALLS:[(&str,&str);4]=[
    ("Обои","Wallpaper"),("Краска","Paint"),("Лён","Linen"),("Панели","Panels"),
];
const FLOORS:[(&str,&str);4]=[
    ("Исходный","Original"),("Паркет","Parquet"),("Плитка","Tile"),("Бетон","Concrete"),
];
const ITEMS:[(&str,&str);3]=[("Кровать","Bed"),("Письменный стол","Desk"),("Шкаф","Wardrobe")];
const STYLES:[(&str,&str);3]=[("Исходный","Original"),("Хай-тек","High-tech"),("Модерн","Modern")];


// These four chips all use the existing material tint, not a new shader or
// overlay. Original wood grain, glaze, AO and countertop flecks stay visible.
const KITCHEN_TINT_SLOTS:[usize;4]=[29,24,31,30]; // fronts, wood, counter, backsplash
const KITCHEN_PALETTES:[((&str,&str),(&str,&str),[[u8;3];4]);4]=[
    (("Свои цвета","Custom"),("Ручные настройки Ателье","Keep your individual finishes"),
        [[130,171,160],[226,188,142],[244,233,210],[171,213,207]]),
    (("Мятное утро","Mint morning"),("Шалфей, светлый дуб и тёплый камень","Sage, light oak and warm stone"),
        [[148,190,172],[215,184,141],[242,230,204],[211,229,217]]),
    (("Крем и дуб","Cream & oak"),("Сливочные фасады и медовый дуб","Cream fronts and honey oak"),
        [[226,207,173],[188,143,95],[248,236,214],[231,217,198]]),
    (("Тихая гавань","Quiet harbour"),("Глубокая бирюза и матовый камень","Deep teal and muted stone"),
        [[45,92,96],[184,148,107],[215,212,199],[166,188,183]]),
];
fn kitchen_preset_slot(index:usize)->bool { matches!(index,8|9|10) }

const APPLIANCE_ENAMEL_SLOTS:[usize;3]=[37,38,39]; // fridge doors, fridge cabinet, microwave
const APPLIANCE_ENAMELS:[((&str,&str),[u8;3]);3]=[
    (("Исходная","Original"),[255,243,220]),
    (("Шалфей","Sage"),[174,187,161]),
    (("Сланец","Slate"),[94,113,124]),
];


// A fabric may provide its own neutral dye; individual Style swatches still
// take precedence. IDs are biome-independent: 0 original, 1 linen, 2 velvet,
// 3 fine privacy weave. No fabric changes transparency or geometry.
const CURTAIN_DYES:[[u8;3];4]=[[0,0,0],[191,169,137],[49,89,98],[214,226,214]];
const CURTAIN_OPTIONS:[(&str,&str);4]=[
    ("Исходная","Original"),("Лён","Linen"),("Бархат","Velvet"),("Вуаль","Soft weave"),
];
const CURTAIN_SLOTS:[usize;2]=[3,20]; // bedroom/hall body color
const CURTAIN_MATERIALS_SLOT:usize=63; // unused user swatch, x=bedroom y=hall
fn curtain_group(room:usize,selected:usize)->Option<usize>{
    match (room,selected) {(0,3)=>Some(0),(1,4)=>Some(1),_=>None}
}

#[derive(Default)]
pub(super) struct Decor {
    pub visible:bool,
    saved:DecorSettings,
    screen_block258:Option<(&'static str,&'static str)>,
    draft:DecorSettings,
    room:usize,
    tab:usize,
    selected:[usize;4],
    before:[bool;4],
}

impl Room {
    pub(in crate::ui) fn set_decor(&mut self,mut values:DecorSettings) {
        let valid=|v:u8,len:usize| if (v as usize)<len {v} else {0};
        values.wallpapers=values.wallpapers.map(|v| valid(v,PAPERS.len()));
        values.wall_finishes=values.wall_finishes.map(|v| valid(v,WALLS.len()));
        values.floor_colors=values.floor_colors.map(|v| valid(v,FLOOR_COLORS.len()));
        values.floor_finishes=values.floor_finishes.map(|v| valid(v,FLOORS.len()));
        values.bedroom_furniture=values.bedroom_furniture.map(|v| valid(v,STYLES.len()));
        values.common_furniture=values.common_furniture.map(|v| valid(v,3));
        values.kitchen_palette=valid(values.kitchen_palette,KITCHEN_PALETTES.len());
        values.kitchen_appliance_enamel=valid(values.kitchen_appliance_enamel,APPLIANCE_ENAMELS.len());
        values.curtain_fabrics=values.curtain_fabrics.map(|v|valid(v,CURTAIN_OPTIONS.len()));
        for room in &mut values.finishes {for item in room {*item=valid(*item,SWATCHES.len());}}
        if values.bath_screen2!=self.decor.saved.bath_screen2 && self.bath_screen_block258().is_some(){
            values.bath_screen2=self.decor.saved.bath_screen2;
        }
        self.decor.saved=values;
        self.decor.visible=false;
    }

    fn bath_screen_block258(&self)->Option<(&'static str,&'static str)>{
        use super::placement::Surface;
        if self.water.handset205.active() {
            return Some(("Сначала верни лейку в держатель","Dock the hand shower first"));
        }
        if self.bath_bridge203 && (self.book_on_bridge204() || (!self.drink.held && self.drink.place==Surface::BathBridge203)){
            return Some(("Сначала освободи подставку","Clear the bath tray first"));
        }
        None
    }
    pub(super) fn sync_bath_screen_block258(&mut self){
        self.decor.screen_block258=self.bath_screen_block258();
        if self.decor.screen_block258.is_some(){
            self.decor.draft.bath_screen2=self.decor.saved.bath_screen2;
        }
    }
    pub(in crate::ui) fn decor_settings(&self)->DecorSettings { self.decor.saved }
}

fn scale(rect:Rect)->f32 {
    ((rect.height()-24.)/615.).min(rect.width()/770.).clamp(0.35,1.14)
}

impl Decor {
    pub fn open(&mut self) {
        self.room=1;
        self.tab=0;
        self.draft=self.saved;
        self.before=[false;4];
        self.visible=true;
    }

    fn cancel(&mut self) { self.draft=self.saved; self.visible=false; }
    fn apply(&mut self) { self.saved=self.draft; self.visible=false; }

    pub fn current(&self)->&DecorSettings {
        if self.visible {&self.draft} else {&self.saved}
    }

    // Compare materials without moving the camera or swapping furniture models.
    fn materials115(&self)->&DecorSettings {
        if self.visible && self.before[self.room] {&self.saved} else {self.current()}
    }

    pub fn papers(&self)->[[f32;4];4] {
        let d=self.materials115();
        std::array::from_fn(|i| {
            let index=d.wallpapers[i] as usize;
            let [r,g,b]=PAPERS[index].2.map(|x|x as f32/255.);
            // Keep the legacy 0 / 1 values. Negative finishes use the original pigment.
            let finish=d.wall_finishes[i] as f32;
            [r,g,b,if index==0 {-finish} else {1.+finish}]
        })
    }

    pub fn floors(&self)->[[f32;4];4] {
        let d=self.materials115();
        std::array::from_fn(|i| {
            let index=d.floor_colors[i] as usize;
            let finish=d.floor_finishes[i];
            let base=match finish {
                2=>[224,228,222],3=>[182,185,187],_=>FLOOR_COLORS[0].2,
            };
            let rgb=if index==0 {base} else {FLOOR_COLORS[index].2};
            let [r,g,b]=rgb.map(|x|x as f32/255.);
            [r,g,b,finish as f32]
        })
    }

    pub fn bounds(&self)->[f32;4] {
        if self.kitchen_preview() { [-4.105,3.12,-2.30,8.56] }
        else if self.visible { ROOMS[self.room].2 } else { [0.;4] }
    }

    fn kitchen_preview(&self)->bool { self.visible && self.room==1 && self.tab==4 }

    pub fn camera(&self,rect:Rect)->(Vec3,Mat4) {
        let [x,z,x1,z1]=self.bounds();
        let kitchen=self.kitchen_preview();
        let target=vec3((x+x1)*0.5,if kitchen {1.31} else {1.42},(z+z1)*0.5);
        let eye=target+if kitchen {vec3(7.0,2.7,2.3)} else {vec3(-7.3,10.8,9.5)};
        let view=Mat4::look_at_rh(eye,target,Vec3::Y);
        let half=vec3((x1-x)*0.5,1.55,(z1-z)*0.5);
        let aspect=rect.aspect_ratio().max(0.1);
        let sidebar=(384.*scale(rect)/rect.width().max(1.)).min(0.65);
        let width=view.row(0).truncate().abs().dot(half)/(1.-sidebar);
        let height=view.row(1).truncate().abs().dot(half);
        let h=1.09*height.max(width/aspect);
        let w=h*aspect;
        let projection=Mat4::orthographic_rh_gl(w*(sidebar-1.),w*(sidebar+1.),-h,h,0.02,48.);
        (eye,projection*view)
    }

    pub fn panel(&mut self,host:&egui::Ui,screen:Rect,already_open:bool) {
        let ctx=host.ctx();
        if already_open && ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,Key::Escape)) {
            self.cancel();
            return;
        }
        let k=scale(screen);
        let size=vec2(344.,615.)*k;
        let origin=screen.right_center()-vec2(size.x+20.*k,size.y*0.5);
        let ru=russian();
        let accent=Ink::from_rgb(170,230,207);
        let white=Ink::from_rgb(248,246,241);
        let dim=Ink::from_rgb(184,195,205);
        let dark=Ink::from_rgb(28,33,42);
        let surface=Ink::from_rgb(45,52,63);
        egui::Area::new(egui::Id::new("room-workbench")).order(egui::Order::Foreground)
            .fixed_pos(origin).default_size(size).movable(false).fade_in(false).show(ctx,|ui|{
            ui.set_min_size(size);
            let origin=ui.min_rect().min;
            let at=|x,y| origin+vec2(x,y)*k;
            let r=|x,y,w,h| Rect::from_min_size(at(x,y),vec2(w,h)*k);
            let p=ui.painter().clone();
            let font=|s| FontId::proportional(s*k);
            let label=|(a,b):(&'static str,&'static str)| if ru {a} else {b};
            let button=|bounds:Rect,id:usize,title:&str,active:bool| {
                let b=ui.interact(bounds,ui.id().with(id),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let bg=if active {accent} else if b.hovered() || b.has_focus() {Ink::from_rgb(63,77,91)} else {surface};
                p.rect_filled(bounds,8.*k,bg);
                p.text(bounds.center(),Align2::CENTER_CENTER,title,font(13.5),if active {dark} else {white});
                b.clicked()
            };
            p.rect_filled(Rect::from_min_size(origin,size),18.*k,dark);
            p.text(at(20.,18.),Align2::LEFT_TOP,label(("Ателье","Atelier")),font(25.),white);
            p.text(at(324.,26.),Align2::RIGHT_TOP,label(("ИНТЕРЬЕР","INTERIOR")),font(11.),accent);
            for (i,&(name,en,_)) in ROOMS.iter().enumerate() {
                let cell=r(20.+155.*(i%2) as f32,60.+41.*(i/2) as f32,149.,35.);
                if button(cell,i,label((name,en)),self.room==i) {self.room=i;}
            }

            let room=self.room;
            let count=match room {1=>5,2=>3,_=>4};
            self.tab=self.tab.min(count-1);
            if already_open {
                ctx.input_mut(|input|{
                    let m=egui::Modifiers::NONE;
                    if input.consume_key(m,Key::ArrowRight) {self.tab=(self.tab+1)%count;}
                    if input.consume_key(m,Key::ArrowLeft) {self.tab=(self.tab+count-1)%count;}
                    if input.consume_key(m,Key::Home) {self.tab=0;}
                    if input.consume_key(m,Key::End) {self.tab=count-1;}
                });
            }
            let step=296./count as f32;
            let tabs=ui.id().with("finishes");
            p.rect_filled(r(20.,154.,304.,44.),11.*k,Ink::from_rgb(18,23,30));
            let x=ctx.animate_value_with_time(tabs.with("offset"),step*self.tab as f32,0.20);
            p.rect_filled(r(24.+x,158.,step,36.),8.*k,surface);
            for (i,item) in [("Стены","Walls"),("Пол","Floor"),("Стиль","Style"),("Модели","Models"),("Кухня","Kitchen")].into_iter().take(count).enumerate() {
                let cell=r(24.+i as f32*step,158.,step,36.);
                let b=ui.interact(cell,tabs.with(i),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                if b.clicked() {self.tab=i;}
                let color=if i==self.tab {accent} else if b.hovered() || b.has_focus() {white} else {dim};
                p.text(cell.center(),Align2::CENTER_CENTER,label(item),font(14.5),color);
            }
            if room==1 && self.tab==4 {

                p.text(at(21.,212.),Align2::LEFT_TOP,label(("ПАЛИТРА КУХНИ","KITCHEN PALETTE")),font(11.5),accent);
                p.text(at(21.,235.),Align2::LEFT_TOP,label(("Фасады, дерево, камень и плитка.","Fronts, wood, worktop and tiles.")),font(12.4),dim);
                for (i,&(title,description,colors)) in KITCHEN_PALETTES.iter().enumerate(){
                    let y=253.+i as f32*47.;
                    let card=r(20.,y,304.,42.);
                    let response=ui.interact(card,ui.id().with(("kitchen-palette",i)),Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked(){self.draft.kitchen_palette=i as u8;}
                    let selected=self.draft.kitchen_palette as usize==i;
                    let bg=if response.hovered() || response.has_focus(){Ink::from_rgb(63,77,91)}else{surface};
                    p.rect_filled(card,8.*k,bg);
                    if selected{p.rect_stroke(card,8.*k,Stroke::new(1.35*k,accent),egui::StrokeKind::Inside);}
                    p.text(at(31.,y+7.),Align2::LEFT_TOP,label(title),font(14.5),if selected{accent}else{white});
                    p.text(at(31.,y+24.),Align2::LEFT_TOP,label(description),font(11.2),dim);
                    for (j,[red,green,blue]) in colors.into_iter().enumerate(){
                        let dot=at(259.+15.*j as f32,y+16.);
                        p.circle_filled(dot,6.3*k,dark);
                        p.circle_filled(dot,5.2*k,Ink::from_rgb(red,green,blue));
                    }
                }
                p.line_segment([at(20.,446.),at(324.,446.)],Stroke::new(1.*k,surface));
                p.text(at(21.,455.),Align2::LEFT_TOP,label(("ЭМАЛЬ ТЕХНИКИ","APPLIANCE ENAMEL")),font(11.5),accent);
                p.text(at(324.,456.),Align2::RIGHT_TOP,label(("Холодильник и СВЧ","Fridge & microwave")),font(11.3),dim);
                for (i,&(title,[red,green,blue])) in APPLIANCE_ENAMELS.iter().enumerate(){
                    let cell=r(20.+103.*i as f32,476.,98.,29.);
                    let response=ui.interact(cell,ui.id().with(("kitchen-enamel",i)),Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if response.clicked(){self.draft.kitchen_appliance_enamel=i as u8;}
                    let selected=self.draft.kitchen_appliance_enamel as usize==i;
                    let bg=if response.hovered() || response.has_focus(){Ink::from_rgb(63,77,91)}else{surface};
                    p.rect_filled(cell,7.*k,bg);
                    if selected{p.rect_stroke(cell,7.*k,Stroke::new(1.25*k,accent),egui::StrokeKind::Inside);}
                    p.circle_filled(cell.left_center()+vec2(13.*k,0.),4.9*k,Ink::from_rgb(red,green,blue));
                    p.text(cell.left_center()+vec2(24.*k,0.),Align2::LEFT_CENTER,label(title),font(12.2),if selected{accent}else{white});
                }
            } else if self.tab==2 {
                let items=GROUPS[room];
                let page=self.selected[room]/8;
                let selected=self.selected[room]%items.len();
                let active=&mut self.draft.finishes[room];
                let palette=|i:usize|{let [r,g,b]=SWATCHES[i].2;Ink::from_rgb(r,g,b)};
                p.text(at(21.,212.),Align2::LEFT_TOP,label(("ПРЕДМЕТЫ","OBJECTS")),font(11.5),dim);
                if items.len()>8 && button(r(254.,205.,70.,23.),51,if page==0 {"1 / 2  >"} else {"<  2 / 2"},false){
                    self.selected[room]=if page==0 {8}else{0};
                }
                for (i,&name) in items.iter().enumerate().skip(page*8).take(8){
                    let j=i%8;
                    let cell=r(20.+155.*(j%2) as f32,234.+33.*(j/2) as f32,149.,29.);
                    let b=ui.interact(cell,ui.id().with(("piece",room,i)),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    if b.clicked(){self.selected[room]=i;}
                    let hot=i==selected;
                    p.rect_filled(cell,7.*k,if hot {accent} else if b.hovered(){Ink::from_rgb(59,72,88)}else{surface});
                    p.text(cell.left_center()+vec2(9.*k,0.),Align2::LEFT_CENTER,label(name),font(12.6),if hot{dark}else{white});
                    let dot=cell.right_center()-vec2(13.*k,0.);
                    p.circle_filled(dot,6.*k,dark);
                    let shade=active[i] as usize;
                    if shade>0 {p.circle_filled(dot,5.*k,palette(shade));}
                    else {p.circle_stroke(dot,4.*k,Stroke::new(k,dim));}
                }
                p.text(at(20.,375.),Align2::LEFT_TOP,label(items[selected]),font(15.),white);
                p.text(at(324.,376.),Align2::RIGHT_TOP,label((SWATCHES[active[selected] as usize].0,SWATCHES[active[selected] as usize].1)),font(13.),accent);
                for (i,&(a,b,_)) in SWATCHES.iter().enumerate(){
                    let cell=r(20.+52.*(i%6) as f32,401.+38.*(i/6) as f32,44.,30.);
                    let sample=ui.interact(cell,ui.id().with(("paint",room,selected,i)),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label((a,b)));
                    if sample.clicked(){
                        active[selected]=i as u8;
                        if room==1 && kitchen_preset_slot(selected){self.draft.kitchen_palette=0;}
                    }
                    if active[selected] as usize==i || sample.hovered(){p.rect_filled(cell.expand(2.*k),8.*k,accent);}
                    p.rect_filled(cell,6.*k,palette(i));
                    if i==0 {p.text(cell.center(),Align2::CENTER_CENTER,"–",font(18.),white);}
                    if i>=9 {
                        for j in 1..5 {
                            let pt=cell.left_center()+vec2(8.5*j as f32*k,0.);
                            p.line_segment([pt-vec2(3.,13.)*k,pt+vec2(3.,13.)*k],Stroke::new(2.*k,Ink::from_white_alpha(120)));
                        }
                    }
                }

                if let Some(wing)=curtain_group(room,selected){
                    p.text(at(21.,474.),Align2::LEFT_TOP,label(("ТКАНЬ","FABRIC")),font(10.),dim);
                    p.text(at(324.,474.),Align2::RIGHT_TOP,label(("Все варианты непрозрачны","All fabrics remain opaque")),font(10.),dim);
                    for (i,item) in CURTAIN_OPTIONS.into_iter().enumerate(){
                        if button(r(20.+77.*i as f32,488.,73.,23.),170+i,label(item),
                            self.draft.curtain_fabrics[wing] as usize==i) {
                            self.draft.curtain_fabrics[wing]=i as u8;
                        }
                    }
                } else if button(r(20.,480.,304.,27.),52,label(("Сбросить оттенки комнаты","Reset room accents")),false){
                    *active=[0;16];
                    if room==1 {self.draft.kitchen_palette=0;}
                }
            } else if self.tab==3 && room!=0 {
                // Living and kitchen share the great-room camera, but their
                // furniture changes independently. Bath is another slot.
                let slots:&[(usize,(&str,&str),(&str,&str))]=if room==1 {
                    &[(0,("Тумба под ТВ","TV cabinet"),("Жалюзийные и тканевые фасады","Louvred and woven doors")),
                      (1,("Обеденный стол","Dining table"),("Опоры-козлы и двойной пьедестал","Trestles and double pedestal"))]
                } else {
                    &[(2,("Тумба под раковиной","Vanity"),("Реечные и гладкие ящики","Reeded and slab-front drawers"))]
                };
                for (i,&(slot,title,detail)) in slots.iter().enumerate() {
                    let top=218.+i as f32*110.;
                    p.text(at(21.,top),Align2::LEFT_TOP,label(title),font(16.),white);
                    p.text(at(21.,top+23.),Align2::LEFT_TOP,label(detail),font(12.),dim);
                    let value=&mut self.draft.common_furniture[slot];
                    for (j,style) in [("Исходный","Original"),("Мастерская","Craft"),("Современный","Modern")].into_iter().enumerate() {
                        let cell=r(20.+103.*j as f32,top+45.,98.,32.);
                        if button(cell,90+i*3+j,label(style),*value as usize==j) {*value=j as u8;}
                    }
                }
                if room==3 {
                    p.text(at(21.,330.),Align2::LEFT_TOP,label(("Экран ванны","Bath screen")),font(16.),white);
                    p.text(at(21.,353.),Align2::LEFT_TOP,label(self.screen_block258.unwrap_or(("Стекло стоит только у душа","Glass shields only the shower end"))),font(12.),if self.screen_block258.is_some(){accent}else{dim});
                    for (i,item) in [("Шторка","Curtain"),("Матовое стекло","Frosted glass")].into_iter().enumerate(){
                        let glass=i==1;
                        if button(r(20.+155.*i as f32,375.,149.,30.),230+i,label(item),self.draft.bath_screen2==glass) && self.screen_block258.is_none(){
                            self.draft.bath_screen2=glass;
                        }
                    }
                }
                p.text(at(21.,453.),Align2::LEFT_TOP,
                    label(("Меняется модель, а не только цвет.","Changes the furniture geometry, not just colour.")),font(12.),dim);
            } else if self.tab==3 {
                for (i,item) in ITEMS.into_iter().enumerate() {
                    let top=218.+i as f32*99.;
                    p.text(at(21.,top),Align2::LEFT_TOP,label(item),font(16.),white);
                    let chosen=&mut self.draft.bedroom_furniture[i];
                    for (j,style) in STYLES.into_iter().enumerate() {
                        let x=20.+103.*j as f32;
                        let cell=r(x,top+29.,98.,56.);
                        if button(cell,40+i*3+j,label(style),*chosen as usize==j) {*chosen=j as u8;}
                        let colors=[
                            [0xe3ad80,0x966049,0x497e7f],
                            [0x354053,0x6a839c,0x77d5cc],
                            [0xedece6,0xb6c9c6,0x7d9b9d],
                        ];
                        for (n,rgb) in colors[j].iter().copied().enumerate() {
                            let dot=at(x+36.+n as f32*13.,top+73.);
                            p.circle_filled(dot,6.*k,dark);
                            p.circle_filled(dot,5.*k,Ink::from_rgb((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8));
                        }
                    }
                }
            } else {
                let floor=self.tab==1;
                let (finishes,palette,finish,pigment)=if floor {
                    (&FLOORS,&FLOOR_COLORS,&mut self.draft.floor_finishes[room],&mut self.draft.floor_colors[room])
                } else {
                    (&WALLS,&PAPERS,&mut self.draft.wall_finishes[room],&mut self.draft.wallpapers[room])
                };
                for (i,&item) in finishes.iter().enumerate() {
                    let cell=r(20.+155.*(i%2) as f32,216.+38.*(i/2) as f32,149.,32.);
                    if button(cell,20+self.tab*4+i,label(item),*finish as usize==i) {
                        *finish=i as u8;
                        if floor && i==0 {*pigment=0;}
                    }
                }
                p.text(at(21.,301.),Align2::LEFT_TOP,label(("ОТТЕНОК","TONE")),font(12.),dim);
                for (i,&(name,en,[red,green,blue])) in palette.iter().enumerate() {
                    let cell=r(20.+104.*(i%3) as f32,326.+62.*(i/3) as f32,96.,58.);
                    let b=ui.interact(cell,ui.id().with(("tone",floor,i)),Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if b.clicked() {
                        *pigment=i as u8;
                        if floor && i>0 && *finish==0 {*finish=if room<2 {1} else {2};}
                    }
                    let selected=*pigment as usize==i;
                    let sample=Rect::from_min_size(cell.min,vec2(96.,33.)*k);
                    if selected || b.hovered() || b.has_focus() {
                        p.rect_filled(sample.expand(2.5*k),9.*k,if selected {accent} else {dim});
                    }
                    let swatch=match (floor,i,*finish) {
                        (true,0,2)=>Ink::from_rgb(224,228,222),
                        (true,0,3)=>Ink::from_rgb(182,185,187),
                        _=>Ink::from_rgb(red,green,blue),
                    };
                    p.rect_filled(sample,7.*k,swatch);
                    if !floor && i==0 {
                        for (n,c) in [Ink::from_rgb(145,189,188), Ink::from_rgb(248,228,209), Ink::from_rgb(213,223,208)].iter().enumerate() {
                            p.circle_filled(sample.center()+vec2((n as f32-1.)*15.*k,0.),9.*k,*c);
                        }
                    }
                    if selected {
                        let c=sample.right_top()+vec2(-13.,13.)*k;
                        p.circle_filled(c,9.*k,dark);
                        p.line_segment([c+vec2(-4.,0.)*k,c+vec2(-1.,3.)*k],Stroke::new(1.6*k,accent));
                        p.line_segment([c+vec2(-1.,3.)*k,c+vec2(4.,-3.)*k],Stroke::new(1.6*k,accent));
                    }
                    p.text(cell.center_bottom()-vec2(0.,3.)*k,Align2::CENTER_BOTTOM,label((name,en)),
                        font(12.5),if selected {accent} else {dim});
                }
            }
            p.line_segment([at(20.,516.),at(324.,516.)],Stroke::new(1_f32,surface));
            if button(r(20.,520.,146.,26.),1150,label(("До","Before")),self.before[room]) {self.before[room]=true;}
            if button(r(178.,520.,146.,26.),1151,label(("После","After")),!self.before[room]) {self.before[room]=false;}
            if button(r(20.,554.,119.,42.),10,label(("Отмена","Cancel")),false) {self.cancel();}
            if button(r(147.,554.,177.,42.),11,label(("Применить","Apply")),true) {
                self.apply();
            }
        });
    }
}

const SWATCHES:[(&str,&str,[u8;3]);12]=[
 ("Оригинал","Original",[55,64,77]),("Слоновая кость","Ivory",[242,226,197]),("Песок","Sand",[197,158,113]),
 ("Орех","Walnut",[122,76,55]),("Графит","Graphite",[54,62,75]),("Индиго","Indigo",[61,85,135]),
 ("Шалфей","Sage",[143,168,133]),("Бриз","Sea glass",[61,139,143]),("Терракота","Clay",[199,101,78]),
 ("Лён · полоса","Striped linen",[187,162,136]),("Океан · полоса","Ocean stripe",[42,96,115]),("Ягода · полоса","Berry stripe",[153,73,89])];
const GROUPS:[&[(&str,&str)];4]=[
 &[("Покрывало","Quilt"),("Подушки","Pillows"),("Каркас","Bed frame"),("Шторы","Curtains"),("Ковёр","Rug"),("Кресло","Desk chair"),("Стол","Desk"),("Шкаф","Wardrobe"),
 ("Одежда","Clothes"),("Тумба","Bookcase"),("Полки","Shelves"),("Компьютер","Computer"),("Пуф I","Beanbag I"),("Пуф II","Beanbag II"),("Лампа","Lamp"),("Ящики","Drawers")],
 &[("Диван","Sofa"),("Подушки","Cushions"),("Плед","Throw"),("Ковёр","Rug"),("Шторы","Curtains"),("ТВ-тумба","TV unit"),("Стол","Dining table"),("Стулья","Chairs"),
 ("Фасады кухни","Cabinets"),("Столешница","Worktop"),("Эмаль","Enamel"),("Верстак","Workbench"),("Светильники","Lights")],
 &[("Дверь","Door"),("Рама","Frame"),("Фурнитура","Hardware"),("Коврик","Mat"),("Панели","Panels")],
 &[("Ванна","Tub"),("Тумба","Vanity"),("Полотенца","Towels"),("Смесители","Taps"),("Сантехника","Fixtures"),("Дверь","Door"),("Плитка","Tile")]];
impl Decor {
    pub fn accents(&self)->[[f32;4];64] {
        let d=self.materials115();
        let mut result=std::array::from_fn(|i|{
            let index=d.finishes[i/16][i%16] as usize;
            let [r,g,b]=SWATCHES[index].2.map(|c|c as f32/255.);
            [r,g,b,if index==0{0.}else if index>=9{2.}else{1.}]
        });
        // Preserve original user's broad enamel/worktop selections in
        // Custom, even though the preset assigns those surfaces narrower IDs.
        result[29]=result[26];
        result[30]=[0.;4];
        result[31]=result[25];
        // Original preserves the old manual enamel on the stationary shell.
        // Moving doors and microwave had no prior user tint.
        result[37]=[0.;4];
        result[38]=result[26];
        result[39]=[0.;4];
        if let Some(&(_,rgb))=APPLIANCE_ENAMELS.get(d.kitchen_appliance_enamel as usize).filter(|_|d.kitchen_appliance_enamel>0){
            let [r,g,b]=rgb.map(|c|f32::from(c)/255.);
            for slot in APPLIANCE_ENAMEL_SLOTS {result[slot]=[r,g,b,1.];}
        }
        if let Some((_,_,colors))=KITCHEN_PALETTES.get(d.kitchen_palette as usize).filter(|_|d.kitchen_palette>0){
            for (slot,rgb) in KITCHEN_TINT_SLOTS.into_iter().zip(*colors){
                let [r,g,b]=rgb.map(|c|c as f32/255.);
                result[slot]=[r,g,b,1.];
            }
        }
        let [bedroom,hall]=d.curtain_fabrics;
        result[CURTAIN_MATERIALS_SLOT]=[f32::from(bedroom),f32::from(hall),0.,0.];
        for (id,slot) in [bedroom,hall].into_iter().zip(CURTAIN_SLOTS){
            if id>0 && result[slot][3]==0. {
                let [r,g,b]=CURTAIN_DYES[id as usize].map(|c|f32::from(c)/255.);
                result[slot]=[r,g,b,1.];
            }
        }
        result
    }
    #[cfg(feature="room-dev")]
    pub(super) fn preview_curtain_fabrics(&mut self,bedroom:u8,hall:u8){
        self.saved.curtain_fabrics=[bedroom,hall].map(|x|x.min(3));
    }
    #[cfg(feature="room-dev")]
    pub(super) fn preview_kitchen(&mut self,id:usize,panel:bool){
        let value=id.min(KITCHEN_PALETTES.len()-1) as u8;
        if panel {
            if !self.visible {self.open();}
            self.room=1;self.tab=4;self.draft.kitchen_palette=value;
        }else{
            self.saved.kitchen_palette=value;
        }
    }
    #[cfg(feature="room-dev")]
    pub(super) fn preview_appliance_enamel(&mut self,id:usize,panel:bool){
        let value=id.min(APPLIANCE_ENAMELS.len()-1) as u8;
        if panel {
            if !self.visible {self.open();}
            self.room=1;self.tab=4;self.draft.kitchen_appliance_enamel=value;
        }else{
            self.saved.kitchen_appliance_enamel=value;
        }
    }
    #[cfg(feature="room-dev")]
    pub(super) fn preview(&mut self,id:usize){
        if !self.visible {self.open();}
        self.room=id.min(3);
        self.tab=2;
        self.draft.finishes[self.room][0]=10;
        self.draft.finishes[self.room][1]=8;
    }
}

// Classify authored surfaces independently of interaction as a load-time
// vertex attribute. Existing manual Kitchen slots remain fallback colors.
#[derive(Clone,Copy)]
pub(super) enum KitchenFinish { None, FixedFront, MovingFront, Counter, Backsplash, FridgeDoors, FridgeBody, MicrowaveBody }
impl KitchenFinish {
    pub(super) fn for_surface(name:&str,tag:&str)->Self {
        match (name,tag) {
            ("Kitchen","enamel.82aba0")=>Self::FixedFront,
            ("KitchenMeal","enamel.82aba0")=>Self::MovingFront,
            ("Kitchen","ceramic.ffffff")=>Self::Counter,
            ("Kitchen","tile.ffffff")=>Self::Backsplash,
            ("FridgeLower"|"FridgeUpper","enamel.fff3dc")=>Self::FridgeDoors,
            ("Kitchen","enamel.b5cac5")=>Self::FridgeBody,
            ("KitchenMicrowave","enamel.fff3dc")=>Self::MicrowaveBody,
            _=>Self::None,
        }
    }
    pub(super) fn slot(self,p:[f32;3],u:f32)->Option<usize>{
        let [x,y,z]=p;
        match self {
            Self::FixedFront if x> -3.92 && x< -3.10 && y>0.085 && y<0.902 && z>4.31=>Some(29),
            Self::MovingFront if (49.5..53.5).contains(&u)=>Some(29),
            Self::Counter=>Some(31),
            Self::Backsplash=>Some(30),
            Self::FridgeDoors=>Some(APPLIANCE_ENAMEL_SLOTS[0]),
            Self::FridgeBody=>Some(APPLIANCE_ENAMEL_SLOTS[1]),
            Self::MicrowaveBody=>Some(APPLIANCE_ENAMEL_SLOTS[2]),
            _=>None,
        }
    }
}

// Stable mesh names are shared by the three bedroom designs, including moving parts.
pub(super) fn finish_slot(name:&str,kind:&str,tag:&str)->f32 {
    let wood=matches!(kind,"wood"|"walnut");
    let cloth=matches!(kind,"fabric"|"suede"|"net"|"drape");
    let i=match name {
        "BedShared" if tag=="fabric.fff1db"=>1,
        "BedShared" if cloth || kind=="flowers"=>0,
        "Bed" if kind!="metal"=>2,
        "CurtainA"|"CurtainB" if cloth=>3,"Rug"=>4,"Seat" if cloth=>5,
        "Desk" if kind!="metal"=>6,
        "Wardrobe"|"Slider"|"WardrobeRight46" if wood||kind=="solid"=>7,
        "WardrobeShared" if cloth && !matches!(tag,"fabric.222738"|"fabric.f2e9d7")=>8,
        "BedCabinet" if wood=>9,"Library" if wood=>10,
        "Tower" if matches!(kind,"metal"|"solid")=>11,
        "Beanbag0" if kind!="metal"=>12,"Beanbag1" if kind!="metal"=>13,
        "TaskShade"|"TaskArm" if kind!="bulb"=>14,
        "Drawer0"|"Drawer1"|"Drawer2" if wood || kind=="solid"=>15,
        "Sofa" if matches!(tag,"suede.528a82"|"suede.c67669")=>17,
        "Sofa" if cloth=>16,"ThrowA"|"ThrowB"=>18,"HallRug"=>19,
        "HallCurtains" if cloth=>20,"MediaUnit" if wood=>21,"DiningTable" if wood=>22,
        "DiningChair0"|"DiningChair1" if cloth||wood=>23,"Kitchen" if wood=>24,
        "Kitchen" if kind=="ceramic"=>25,"Kitchen" if kind=="enamel"=>26,
        "Workbench" if wood=>27,"HallLights" if kind=="metal"||wood=>28,
        "Entrance" if kind=="solid"=>32,"Entrance" if wood=>33,"Entrance" if kind=="metal"=>34,
        "Entrance" if cloth=>35,"EntryShell" if kind=="solid"=>36,
        "Bath" if kind=="enamel"=>48,"Vanity"|"BathSoapPump203"|"BathCottonLid204"|"BathRinseCup204"|"BathBrushRose204"|"BathBrushTeal204" if wood||kind=="enamel"=>49,
        "Bath"|"Vanity"|"VanityDrawerLow"|"VanityDrawerHigh"|"BathShell"|"BathHandTowel203"|"BathCottonPad204" if cloth=>50,"Bath"|"Vanity"|"VanityDrawerLow"|"VanityDrawerHigh"|"BathSoapPump203" if kind=="metal"=>51,
        "Toilet" if kind=="enamel"=>52,"BathDoor" if wood=>53,"BathShell" if kind=="tile"=>54,
        _=>return 0.,
    };
    (i+1) as f32/256.
}


#[cfg(feature="room-dev")]
fn qa_kitchen_palettes(doc:&gltf::Gltf)->[usize;3] {
    // Exact current scene geometry: all vertices of a triangle must agree
    // because the shader consumes the finish slot as a flat varying.
    let mut coverage=[0;3];
    let mut exterior=[0;3];
    let data=doc.blob.as_deref().expect("palette geometry");
    for mesh in doc.meshes(){
        let name=mesh.name().unwrap_or_default();
        for primitive in mesh.primitives(){
            let mat=primitive.material();
            let finish=KitchenFinish::for_surface(name,mat.name().unwrap_or_default());
            if matches!(finish,KitchenFinish::None){continue;}
            let reader=primitive.reader(|b|(b.index()==0).then_some(data));
            let slots:Vec<_>=reader.read_positions().expect("palette positions")
                .zip(reader.read_tex_coords(0).expect("palette UVs").into_f32())
                .map(|(p,[u,_])|finish.slot(p,u)).collect();
            let faces:Vec<_>=reader.read_indices().expect("palette indices").into_u32().collect();
            for f in faces.chunks_exact(3){
                let slot=slots[f[0] as usize];
                assert!(f.iter().all(|&i|slots[i as usize]==slot),"mixed palette triangle in {name}");
                if let Some(k)=slot {
                    if let Some(i)=APPLIANCE_ENAMEL_SLOTS.iter().position(|&n|n==k){exterior[i]+=1;}
                    else {coverage[k-29]+=1;}
                }
            }
        }
    }
    assert!(coverage.iter().all(|&n|n>0));
    assert!(exterior[0]>20_000 && exterior[1]>1_700 && exterior[2]>=600);
    assert!(matches!(KitchenFinish::for_surface("FridgeUpper","solid.f4ead4"),KitchenFinish::None));
    assert!(matches!(KitchenFinish::for_surface("FridgeUpper","enamel.e8eeeb"),KitchenFinish::None));
    assert!(matches!(KitchenFinish::for_surface("KitchenMicrowave","glass.9bb7ae"),KitchenFinish::None));
    eprintln!("ATELIER_APPLIANCE_ENAMEL_OK exterior_triangles={exterior:?}");
    let mut room=Room::default();
    room.decor.open();
    room.decor.draft.finishes[1][8]=3;
    room.decor.draft.finishes[1][9]=2;
    room.decor.draft.finishes[1][10]=6;
    room.decor.draft.finishes[0][0]=8;
    room.decor.apply();
    let manual=room.decor_settings();
    let colors=room.decor.accents();
    assert_eq!(colors[29],colors[26]);assert_eq!(colors[31],colors[25]);
    room.decor.open();
    for (id,&(_,_,palette)) in KITCHEN_PALETTES.iter().enumerate().skip(1) {
        room.decor.draft.kitchen_palette=id as u8;
        let preview=room.decor.accents();
        for (slot,rgb) in KITCHEN_TINT_SLOTS.into_iter().zip(palette){
            let [r,g,b]=rgb.map(|c|f32::from(c)/255.);
            assert_eq!(preview[slot],[r,g,b,1.]);
        }
        for i in 0..64{
            if !KITCHEN_TINT_SLOTS.contains(&i){assert_eq!(preview[i],colors[i]);}
        }
        assert_eq!(room.decor_settings(),manual);
    }
    room.decor.cancel();
    assert_eq!(room.decor.accents(),colors);
    assert_eq!(colors[37],[0.;4]);assert_eq!(colors[39],[0.;4]);assert_eq!(colors[38],colors[26]);
    room.decor.open();
    for (id,&(_,rgb)) in APPLIANCE_ENAMELS.iter().enumerate().skip(1){
        room.decor.draft.kitchen_appliance_enamel=id as u8;
        let [r,g,b]=rgb.map(|c|f32::from(c)/255.);
        let preview=room.decor.accents();
        for i in 0..64 {
            if APPLIANCE_ENAMEL_SLOTS.contains(&i){assert_eq!(preview[i],[r,g,b,1.]);}
            else {assert_eq!(preview[i],colors[i]);}
        }
        assert_eq!(room.decor_settings(),manual);
    }
    room.decor.cancel();
    assert_eq!(room.decor.accents(),colors);
    room.decor.open();room.decor.draft.kitchen_appliance_enamel=2;
    room.decor.draft.kitchen_palette=3;room.decor.apply();
    let separate=room.decor_settings();
    assert_eq!(separate.kitchen_appliance_enamel,2);
    assert_eq!(separate.kitchen_palette,3);
    let before=room.decor_settings();
    let ini=serde_json::to_string(&before).expect("serialize kitchen palette");
    let mut again=Room::default();
    again.set_decor(serde_json::from_str(&ini).expect("deserialize kitchen palette"));
    assert_eq!(again.decor_settings(),before);
    assert_eq!(again.decor.accents(),room.decor.accents());
    again.decor.open();again.decor.draft.kitchen_palette=0;again.decor.apply();
    assert_eq!(again.decor_settings().kitchen_appliance_enamel,2);
    again.decor.open();again.decor.draft.kitchen_appliance_enamel=0;again.decor.apply();
    assert_eq!(again.decor_settings(),manual);
    assert_eq!(again.decor.accents(),colors);
    let legacy=serde_json::from_str::<DecorSettings>("{}").expect("legacy decor");
    assert_eq!(legacy.kitchen_palette,0);
    assert_eq!(legacy.kitchen_appliance_enamel,0);
    again.set_decor(DecorSettings{kitchen_appliance_enamel:250,..legacy});
    assert_eq!(again.decor_settings().kitchen_appliance_enamel,0);
    coverage
}


#[cfg(feature="room-dev")]
fn qa_curtain_materials() {
    let mut room=Room::default();
    let base=room.decor.accents();
    let legacy:DecorSettings=serde_json::from_str("{}").expect("legacy curtain decor");
    assert_eq!(legacy.curtain_fabrics,[0;2]);
    room.decor.open();
    for a in 0..4u8 {for b in 0..4u8 {
        room.decor.draft.curtain_fabrics=[a,b];
        let palette=room.decor.accents();
        assert_eq!(palette[CURTAIN_MATERIALS_SLOT],[f32::from(a),f32::from(b),0.,0.]);
        for (id,slot) in [a,b].into_iter().zip(CURTAIN_SLOTS){
            if id==0 {assert_eq!(palette[slot],base[slot]);}
            else {
                let [r,g,b]=CURTAIN_DYES[id as usize].map(|c|f32::from(c)/255.);
                assert_eq!(palette[slot],[r,g,b,1.]);
            }
        }
        for i in 0..64 {
            if !CURTAIN_SLOTS.contains(&i) && i!=CURTAIN_MATERIALS_SLOT {assert_eq!(palette[i],base[i]);}
        }
    }}
    room.decor.draft.finishes[0][3]=8;
    assert_eq!(room.decor.accents()[3][0],f32::from(SWATCHES[8].2[0])/255.);
    room.decor.cancel();
    assert_eq!(room.decor.accents(),base);
    room.decor.open();
    room.decor.draft.curtain_fabrics=[2,1];
    room.decor.apply();
    let encoded=serde_json::to_string(&room.decor_settings()).expect("curtain fabric serialize");
    let restored=serde_json::from_str::<DecorSettings>(&encoded).expect("curtain fabric deserialize");
    let mut again=Room::default();
    again.set_decor(restored);
    assert_eq!(again.decor.accents(),room.decor.accents());
    again.set_decor(DecorSettings{curtain_fabrics:[9,2],..DecorSettings::default()});
    assert_eq!(again.decor_settings().curtain_fabrics,[0,2]);
}

#[cfg(feature="room-dev")]
pub(super) fn qa_validate() -> String { qa_atelier_persist147(); qa_atelier_ui147();
    qa_curtain_materials();
    let mut compare=Decor::default();
    let originals=(compare.papers(),compare.floors(),compare.accents());
    compare.open();
    let rect=Rect::from_min_size(egui::Pos2::ZERO,vec2(1100.,710.));
    for room in 0..4 {
        compare.room=room;
        compare.draft.wallpapers[room]=1;
        compare.draft.floor_colors[room]=1;
        compare.draft.finishes[room][0]=8;
        compare.draft.bedroom_furniture[0]=1;
        let before_camera=compare.camera(rect);
        compare.before[room]=true;
        assert_eq!((compare.papers(),compare.floors(),compare.accents()),originals);
        assert_eq!(compare.current().bedroom_furniture[0],1);
        assert_eq!(compare.camera(rect),before_camera);
        compare.before[room]=false;
        assert_ne!(compare.papers()[room],originals.0[room]);
    }
    compare.before[3]=true;
    compare.cancel();
    assert_eq!((compare.papers(),compare.floors(),compare.accents()),originals);
    compare.open();
    assert_eq!(compare.before,[false;4]);
    eprintln!("ATELIER115_COMPARE_OK 4 rooms, same camera and geometry, cancel restores materials");
    let mut room=Room::default();
    let path=std::path::PathBuf::from(std::env::var_os("OPENANIMATES_ROOM_DIR").expect("room directory"));
    let bytes=std::fs::read(path.join("assets").join("studio.glb")).expect("QA scene");
    let doc=gltf::Gltf::from_slice(&bytes).expect("QA GLB");
    let palette_faces=qa_kitchen_palettes(&doc);
    let mut counts=[0usize;64];
    for mesh in doc.meshes() {
        let name=mesh.name().unwrap_or_default().split('@').next().unwrap_or_default();
        for p in mesh.primitives() {
            let mat=p.material();
            let tag=mat.name().unwrap_or_default();
            let kind=tag.split('.').next().unwrap_or_default();
            let slot=finish_slot(name,kind,tag);
            if slot>0. {counts[(slot*256.) as usize-1]+=1;}
        }
    }
    room.decor.open();
    let original=room.decor.saved;
    let mut tested=0;
    for (r,groups) in GROUPS.iter().enumerate() {
        for i in 0..groups.len() {
            assert!(counts[r*16+i]>0,"no material geometry for room {r} group {i}");
            for swatch in 0..SWATCHES.len() {
                room.decor.draft.finishes[r][i]=swatch as u8;
                let value=room.decor.accents()[r*16+i];
                assert_eq!(value[3],if swatch==0 {0.}else if swatch>=9 {2.}else{1.});
                assert!(value.iter().all(|v|v.is_finite()));
                tested+=1;
            }
        }
        for finish in 0..4 {
            for tone in 0..9 {
                room.decor.draft.wall_finishes[r]=finish;
                room.decor.draft.floor_finishes[r]=finish;
                room.decor.draft.wallpapers[r]=tone;
                room.decor.draft.floor_colors[r]=tone;
                assert!(room.decor.papers()[r].iter().all(|v|v.is_finite()));
                assert!(room.decor.floors()[r].iter().all(|v|v.is_finite()));
            }
        }
    }
    for style in 0..3 {room.decor.draft.bedroom_furniture=[style;3];}
    let mut model_combinations=0usize;
    let skins=super::furniture::Skins::load(b"{}",&doc).expect("Atelier mesh bindings");
    let bed_slots:[&[&str];3]=[&["Bed"],&["Desk","Drawer0","Drawer1","Drawer2"],&["Wardrobe","Slider"]];
    let sites=[super::vec3(-1.13,1.58,0.32),super::vec3(-0.78,1.58,-1.56),super::vec3(1.1,1.58,1.72),super::vec3(-1.92,1.58,-1.57),super::vec3(1.27,1.58,0.72)];
    let standard=sites.map(|x|room.walkable(x));
    let mut bedroom=0;
    for a in 0..3 {for b in 0..3 {for c in 0..3 {
        let choices=[a,b,c];
        room.decor.draft.bedroom_furniture=choices;
        let mask=super::furniture::choices(room.decor.current());
        for (slot,parts) in bed_slots.iter().enumerate(){for &part in *parts {for (index,suffix) in ["","@tech","@modern"].into_iter().enumerate() {
            let name=format!("{part}{suffix}");let (actual,m)=skins.binding(&name).unwrap_or_else(||panic!("missing bedroom mesh {name}"));
            assert_eq!(actual,part);assert_eq!(m & mask != 0,index==choices[slot] as usize,"render mask {name} config={choices:?}");
        }}}
        assert_eq!(standard,sites.map(|x|room.walkable(x)),"style changed room collision");
        bedroom+=1;
    }}}
    room.decor.draft.bedroom_furniture=[2,1,0];
    eprintln!("ACCEPT_BEDROOM_THEMES combinations={bedroom} geometry slots + walkability; mixed 2/1/0 persisted via checks below");
    let common=super::furniture::COMMON_PARTS;
    let names:std::collections::HashSet<_>=doc.meshes().filter_map(|m| m.name()).collect();
    let actual_variants=common.into_iter().all(|part| names.contains(format!("{part}@atelier_modern").as_str())
        && names.contains(format!("{part}@atelier_craft").as_str()));
    if actual_variants {
        for a in 0..3 { for b in 0..3 { for c in 0..3 {
            let selection=[a,b,c];
            room.decor.draft.common_furniture=selection;
            let mask=super::furniture::choices(room.decor.current());
            for (slot,part) in common.into_iter().enumerate() {
                for (style,suffix) in super::furniture::COMMON_STYLES.into_iter().enumerate() {
                    let name=if style==0 {part.to_owned()} else {format!("{part}@{suffix}")};
                    let (bound,mesh_mask)=skins.binding(&name).expect("Atelier variant binding");
                    assert_eq!(bound,part);
                    assert_eq!(mesh_mask & mask !=0,style==selection[slot] as usize);
                }
            }
            model_combinations+=1;
        }}}
        room.decor.draft.common_furniture=[1,2,1];
    }
    let expected=room.decor.draft;
    room.decor.cancel();
    assert_eq!(room.decor_settings(),original);
    room.decor.open();
    assert_eq!(room.decor.draft,original);
    room.decor.draft=expected;
    room.decor.apply();
    assert_eq!(room.decor_settings(),expected);
    let json=serde_json::to_string(&room.decor_settings()).expect("serialize decor");
    let restored=serde_json::from_str(&json).expect("deserialize decor");
    let mut next=Room::default();next.set_decor(restored);
    assert_eq!(next.decor_settings(),expected);
    format!("Groups: 41/41 actual material slots. Swatches: {tested}/492; wall/floor sets: 144/144 each; apply/cancel + profile JSON round trip: PASS.\nCommon furniture: {model_combinations}/27 geometry combinations; persistence included.\nSlot primitive counts: {counts:?}\nKitchen palette 3 sets + Custom, local triangle coverage (fronts, splashback, worktop): {palette_faces:?}; profile apply/cancel and unrelated swatches: PASS.\nCurtain fabrics: 16 bed/hall combinations; authored fallback, independent swatches, cancel and profile reload: PASS.\n")
}
include!("atelier152.rs");
