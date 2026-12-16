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

#[derive(Default)]
pub(super) struct Decor {
    pub visible:bool,
    saved:DecorSettings,
    draft:DecorSettings,
    room:usize,
    tab:usize,
}

impl Room {
    pub(in crate::ui) fn set_decor(&mut self,mut values:DecorSettings) {
        let valid=|v:u8,len:usize| if (v as usize)<len {v} else {0};
        values.wallpapers=values.wallpapers.map(|v| valid(v,PAPERS.len()));
        values.wall_finishes=values.wall_finishes.map(|v| valid(v,WALLS.len()));
        values.floor_colors=values.floor_colors.map(|v| valid(v,FLOOR_COLORS.len()));
        values.floor_finishes=values.floor_finishes.map(|v| valid(v,FLOORS.len()));
        values.bedroom_furniture=values.bedroom_furniture.map(|v| valid(v,STYLES.len()));
        self.decor.saved=values;
        self.decor.visible=false;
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
        self.visible=true;
    }

    pub fn current(&self)->&DecorSettings {
        if self.visible {&self.draft} else {&self.saved}
    }

    #[cfg(all(windows,feature="vr"))]
    pub fn restore_world(&self,pose:&mut super::interior::Pose) {
        let saved=Self{saved:self.saved,..Default::default()};
        pose.edit_bounds=[0.;4];
        pose.papers=saved.papers();
        pose.floors=saved.floors();
        pose.variants=super::furniture::choices(&self.saved);
        pose.bed_style=self.saved.bedroom_furniture[0];
    }

    pub fn papers(&self)->[[f32;4];4] {
        let d=self.current();
        std::array::from_fn(|i| {
            let index=d.wallpapers[i] as usize;
            let [r,g,b]=PAPERS[index].2.map(|x|x as f32/255.);
            // Keep the legacy 0 / 1 values. Negative finishes use the original pigment.
            let finish=d.wall_finishes[i] as f32;
            [r,g,b,if index==0 {-finish} else {1.+finish}]
        })
    }

    pub fn floors(&self)->[[f32;4];4] {
        let d=self.current();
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
        if self.visible { ROOMS[self.room].2 } else { [0.;4] }
    }

    pub fn camera(&self,rect:Rect)->(Vec3,Mat4) {
        let [x,z,x1,z1]=self.bounds();
        let target=vec3((x+x1)*0.5,1.42,(z+z1)*0.5);
        let eye=target+vec3(-7.3,10.8,9.5);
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
            self.visible=false;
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
            p.text(at(20.,18.),Align2::LEFT_TOP,label(("Оформление дома","Home decor")),font(23.),white);
            for (i,&(name,en,_)) in ROOMS.iter().enumerate() {
                let cell=r(20.+155.*(i%2) as f32,60.+41.*(i/2) as f32,149.,35.);
                if button(cell,i,label((name,en)),self.room==i) {self.room=i;}
            }

            let room=self.room;
            let count=if room==0 {3} else {2};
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
            for (i,item) in [("Стены","Walls"),("Пол","Floor"),("Мебель","Furniture")].into_iter().take(count).enumerate() {
                let cell=r(24.+i as f32*step,158.,step,36.);
                let b=ui.interact(cell,tabs.with(i),Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                if b.clicked() {self.tab=i;}
                let color=if i==self.tab {accent} else if b.hovered() || b.has_focus() {white} else {dim};
                p.text(cell.center(),Align2::CENTER_CENTER,label(item),font(14.5),color);
            }
            if self.tab==2 {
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
            p.text(at(20.,528.),Align2::LEFT_TOP,label(("Esc   Выйти без сохранения","Esc   Discard changes")),font(13.),dim);
            if button(r(20.,554.,119.,42.),10,label(("Отмена","Cancel")),false) {self.visible=false;}
            if button(r(147.,554.,177.,42.),11,label(("Применить","Apply")),true) {
                self.saved=self.draft;
                self.visible=false;
            }
        });
    }
}
