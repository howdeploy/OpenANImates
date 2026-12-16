//! An in-room workspace, never a desktop handoff. One CanvasTTY session can
//! move between the two monitors and the phone without starting another shell.
mod bridge;
mod input;
mod panel;

use super::{control, russian, screens::{Snapshot, WIDTH, HEIGHT}, Mat4, Vec3, vec3};
use eframe::egui::{pos2,vec2,Pos2,Rect};
use serde_json::json;

const APP_HEIGHT:usize=676;
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Display { Monitor(usize), Phone }
fn tr(ru:&'static str,en:&'static str)->&'static str { if russian() {ru} else {en} }
fn half_height(aspect:f32)->f32 { 0.248_f32.max(0.427/aspect) }

pub(super) fn camera(i:usize,aspect:f32)->(Vec3,Mat4) {
    // Look straight at the panel. Keep its bezel in frame on narrow displays.
    let eye=vec3(control::center_x(i),1.2295,-1.906);
    let fov=2.*(half_height(aspect)/0.69).atan();
    (eye,Mat4::perspective_rh_gl(fov,aspect,0.035,96.)*Mat4::look_to_rh(eye,-Vec3::Z,Vec3::Y))
}

#[derive(Default)]
pub(super) struct Desktop {
    client:Option<bridge::Client>,
    owner:Option<Display>,
    error:Option<String>,
    buttons:u8,
}

fn point(uv:Pos2)->Pos2 { pos2(uv.x*WIDTH as f32,uv.y*HEIGHT as f32) }
fn box_at(x:f32,y:f32,w:f32,h:f32)->Rect {Rect::from_min_size(pos2(x,y),vec2(w,h))}
fn launcher()->Rect {box_at(80.,290.,352.,98.)}
fn home()->Rect {box_at(8.,679.,169.,38.)}
fn task()->Rect {box_at(182.,679.,161.,38.)}
fn other()->Rect {box_at(917.,679.,176.,38.)}
fn exit()->Rect {box_at(1100.,679.,172.,38.)}

impl Desktop {
    #[cfg(all(windows,feature="vr"))]
    pub(super) fn vr_terminal_error(&self)->Option<&str>{self.error.as_deref()}
    #[cfg(all(test,windows,feature="vr"))]
    pub(super) fn test_phone_screen(&mut self){self.owner=Some(Display::Phone);}
    pub fn on(&self,i:Display)->bool { self.owner==Some(i) }

    pub fn picture(&self,i:Display)->Option<Snapshot> {
        if !self.on(i) {return None;}
        self.client.as_ref()?.picture()
    }

    pub fn update(&mut self,fps:u8) {
        if let Some(result)=self.client.as_ref().and_then(bridge::Client::finished) {
            self.client=None;
            self.owner=None;
            self.buttons=0;
            self.error=result.err();
        }
        if fps<=8 {self.buttons=0;}
        if let Some(client)=&mut self.client {client.rate(fps);}
    }

    pub(super) fn launch(&mut self,i:Display) {
        if self.on(i) {return;}
        self.release();
        self.error=None;
        if self.client.is_none() {
            match bridge::Client::spawn() {
                Ok(client)=>self.client=Some(client),
                Err(message)=>{self.error=Some(message); return;}
            }
        }
        self.owner=Some(i);
    }

    pub fn release(&mut self) {
        self.buttons=0;
        if let Some(client)=&self.client {client.input(&[json!({"type":"release"})]);}
    }

    pub fn leave_display(&mut self,i:Display) {
        if self.on(i) && (i==Display::Phone || self.picture(i).is_none()) {self.hide(i);}
        else {self.release();}
    }

    pub fn hide(&mut self,i:Display) {
        if self.on(i) {
            self.release();
            if self.picture(i).is_none() {self.client=None;}
            self.owner=None;
        }
    }
}
