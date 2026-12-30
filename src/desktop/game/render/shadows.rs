//! One depth atlas for both windows, pendant and articulated task light.
//! Only the opaque room is cached. Camera motion, fan blades, water, the
//! resident and held props must never invalidate a stationary room.
use super::{surface_gl::{RoomAtlas,Shadow}, Frame, Mat4, Mesh, Vec3, vec3};
use eframe::glow::{self, HasContext};
use std::time::{Duration, Instant};

const SIZE: [i32; 2] = [2048, 2048];
// Keep in sync with shadowTile in room.frag.
const TILES: [(i32,i32,i32); 4] = [(1280,0,768),(0,0,1280),(1280,768,768),(0,1280,768)];

#[derive(PartialEq)]
struct Casters {
    variants: u16,
    enabled: [bool;4],
    slope: [f32;2],
    joints: [f32;3],
    drawers: [f32;4],
    lounge: [f32;4],
    opponent: [f32;4],
    worn_throws: [bool;2],
    dining: [f32;2],
    door: f32,
    shade: Mat4,
    cup: Option<Mat4>,
    remote: Option<Mat4>,
    accessories: [Mat4;3],
    hinges: [f32;2],
    games: [Mat4;3],
    chess: (Mat4,super::super::chess::Pieces),
    books: [Mat4;2],
}

impl Casters {
    fn new(frame: &Frame, visible_wings: u8) -> Self {
        let p=&frame.pose;
        let l=&frame.light;
        let hall=l.sources[0]>0.015 && l.hall_curtain<0.992 && visible_wings & super::interior::LIVING!=0;
        Self {
            variants:p.variants,
            enabled:[l.sources[0]>0.015 && l.sources[3]<0.991, l.ceiling>0.01, l.sources[1]>0.01,hall],
            // The analytic drape aperture changes every frame without re-baking the room.
            slope:l.slope, joints:[p.joints[0],p.joints[2],p.joints[3]], drawers:p.drawers, lounge:p.lounge,
            opponent:p.opponent, door:p.home[0], shade:l.desk_lamp, cup:(!frame.carried[0]).then_some(p.cup),
            worn_throws:[0.,1.].map(|i|if i==p.home[3] {p.home[2]>0.} else {p.guest_drape[0][3]>0.}),
            dining:if hall {[p.dining[0],p.dining[1]]} else {[0.;2]},
            remote:(!frame.carried[1]).then_some(p.remote), accessories:p.accessories,
            hinges:[p.pack_fold,p.smoking[2]],
            games:p.games, books:p.books, chess:(p.chess.lid,p.chess.pieces.clone()),
        }
    }

    fn views(&self) -> [Mat4;4] {
        // Shear the sun's parallel rays onto the actual opening. This keeps
        // the 768 texels on the light shaft instead of the full 6 m shell.
        let [rise,drift]=self.slope;
        let window=Mat4::from_cols_array(&[
            -drift,rise,1./3.,0.,
            0.,1.,0.,0.,
            1.,0.,0.,0.,
            1.6-2.73*drift,2.73*rise-1.64,2.73/3.-1.,1.,
        ]);
        let ceiling=Mat4::perspective_rh_gl(2.*1.72_f32.atan(),1.,0.105,3.8)*
            Mat4::look_at_rh(vec3(0.,2.632,0.),Vec3::ZERO,-Vec3::Z);
        let bulb=self.shade.w_axis.truncate();
        let lamp=Mat4::perspective_rh_gl(2.*1.65_f32.atan(),1.,0.039,1.8)*
            Mat4::look_at_rh(bulb,bulb-self.shade.y_axis.truncate(),-self.shade.z_axis.truncate());
        let dx=0.26-drift;
        let hall=Mat4::from_cols_array(&[
            1./2.3,0.,0.,0.,
            0.,1./1.30,0.,0.,
            -dx/2.3,-rise/1.30,-1./3.6,0.,
            (9.74*dx-1.23)/2.3,(9.74*rise-1.44)/1.30,9.74/3.6-1.,1.,
        ]);
        [window,ceiling,lamp,hall]
    }
}

#[derive(Default)]
pub(super) struct Cache {
    atlas: Option<Shadow>,
    failed: bool,
    last: Option<(Casters,Instant)>,
}

impl Cache {
    pub(super) fn invalidate(&mut self) { self.last=None; }

    pub(super) unsafe fn destroy(self, gl:&glow::Context) {
        if let Some(atlas)=self.atlas {
            gl.delete_framebuffer(atlas.fbo);
            gl.delete_texture(atlas.depth);
        }
    }

    pub(super) unsafe fn prepare(&mut self, gl:&glow::Context, program:glow::Program,
                                 mesh:&Mesh, frame:&Frame, camera:super::Camera, fallback:glow::Texture) -> Option<RoomAtlas> {
        let uniform=|name| gl.get_uniform_location(program,name);
        let key=Casters::new(frame,camera.visible_wings);
        let active=uniform("shadowMask");
        gl.uniform_4_f32(active.as_ref(),0.,0.,0.,0.);
        if self.failed || !key.enabled.contains(&true) || active.is_none() { return None; }
        if self.atlas.is_none() {
            match Shadow::sized(gl,SIZE) {
                Ok(atlas)=>self.atlas=Some(atlas),
                Err(e)=>{
                    self.failed=true;
                    eprintln!("Room shadow atlas: {e}");
                    return None;
                }
            }
        }
        let atlas=self.atlas.as_ref()?;
        // Limit updates during a long slide or a drag. A light switch takes
        // effect immediately, and the final transform is always redrawn.
        let refresh=self.last.as_ref().is_none_or(|(old,at)| old.enabled!=key.enabled ||
            (old!=&key && at.elapsed()>=Duration::from_millis(66)));
        if refresh {
            let previous=gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
            let scissor=gl.is_enabled(glow::SCISSOR_TEST);
            let mut viewport=[0;4];
            gl.get_parameter_i32_slice(glow::VIEWPORT,&mut viewport);
            if cfg!(target_os = "macos") {
                // The driver validates every sampler even though shadowPass never samples.
                // Do not bind the atlas that is about to become the depth attachment.
                for unit in 0..super::ROOM_SAMPLERS as u32 {
                    gl.active_texture(glow::TEXTURE0+unit);
                    gl.bind_sampler(unit,None);
                    gl.bind_texture(glow::TEXTURE_2D,Some(fallback));
                }
                gl.active_texture(glow::TEXTURE0);
            } else {
                gl.bind_texture(glow::TEXTURE_2D,None);
            }
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,Some(atlas.fbo));
            gl.disable(glow::SCISSOR_TEST);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(1.45,3.);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            let pass=uniform("shadowPass");
            let vp=uniform("vp");
            for (i,matrix) in key.views().iter().enumerate() {
                if !key.enabled[i] { continue; }
                let (x,y,size)=TILES[i];
                gl.viewport(x,y,size,size);
                gl.uniform_1_i32(pass.as_ref(),i as i32+1);
                gl.uniform_matrix_4_f32_slice(vp.as_ref(),false,&matrix.to_cols_array());
                gl.uniform_matrix_4_f32_slice(uniform(["sunView","pendantView","taskView","hallView"][i]).as_ref(),
                                              false,&matrix.to_cols_array());
                mesh.draw_opaque(gl,*matrix,None,program,None,&frame.pose);
            }
            gl.uniform_1_i32(pass.as_ref(),0);
            gl.uniform_matrix_4_f32_slice(vp.as_ref(),false,&camera.matrix.to_cols_array());
            gl.disable(glow::POLYGON_OFFSET_FILL);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER,previous);
            gl.viewport(viewport[0],viewport[1],viewport[2],viewport[3]);
            if scissor { gl.enable(glow::SCISSOR_TEST); }
            self.last=Some((key,Instant::now()));
        }
        let cached=&self.last.as_ref()?.0;
        let enabled=cached.enabled.map(|v| v as u8 as f32);
        gl.uniform_4_f32_slice(active.as_ref(),&enabled);
        Some(RoomAtlas {depth:atlas.depth,views:cached.views(),enabled})
    }
}
