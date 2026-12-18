//! Send tessellated egui meshes and the avatar in their original paint order.
//! Texture updates stay in CPU memory only for the lifetime of the egui texture,
//! so the font atlas can be restored after changing the avatar/device.
use super::*;
use std::cell::RefCell;
pub(super) struct Avatar {
    pub renderer: Arc<Renderer>,
    pub rect: egui::Rect,
    pub corner: f32,
    pub g: Arc<Geometry>,
    pub assets: Arc<Assets>,
}
#[repr(C)]
struct Vertex {
    xy: [f32; 2],
    uv: [f32; 2],
    rgba: [u8; 4],
}
#[repr(C)]
struct Batch {
    tex: u64,
    clip: [i32; 4],
    start: u32,
    count: u32,
}
extern "C" {
    fn ani_upload(tex: u64, pixels: *const u8, w: u32, h: u32) -> i32;
    fn ani_free(tex: u64);
    fn ani_present(
        hwnd: isize,
        w: u32,
        h: u32,
        v: *const Vertex,
        nv: u32,
        i: *const u32,
        ni: u32,
        b: *const Batch,
        nb: u32,
        readback: *mut u8,
    ) -> i32;
}
#[derive(Default)]
struct Ui {
    images: HashMap<u64, ([usize; 2], Vec<[u8; 4]>)>,
    dirty: std::collections::HashSet<u64>,
    frames: u32,
}
thread_local! {static STATE: RefCell<Ui>=RefCell::new(Ui::default());}
pub(super) fn invalidate() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let ids = s.images.keys().copied().collect();
        s.dirty = ids;
    });
}
fn key(id: egui::TextureId) -> u64 {
    match id {
        egui::TextureId::Managed(x) => x,
        egui::TextureId::User(x) => x | (1 << 63),
    }
}
fn screen(r: egui::Rect, p: f32) -> [i32; 4] {
    [r.left(), r.top(), r.right(), r.bottom()].map(|x| (x * p).round() as i32)
}
pub(in super::super) fn paint(
    hwnd: isize,
    [w, h]: [u32; 2],
    scale: f32,
    items: &[egui::ClippedPrimitive],
    textures: &egui::TexturesDelta,
) {
    use egui::epaint::Primitive;
    STATE.with(|state| unsafe {
        let mut ui = state.borrow_mut();
        for (id, delta) in &textures.set {
            let id = key(*id);
            let size = delta.image.size();
            let pix: Vec<[u8; 4]> = match &delta.image {
                egui::ImageData::Color(c) => c.pixels.iter().map(|p| p.to_array()).collect(),
                egui::ImageData::Font(c) => c.srgba_pixels(None).map(|p| p.to_array()).collect(),
            };
            if let Some([x, y]) = delta.pos {
                if let Some(([width, height], dest)) = ui.images.get_mut(&id) {
                    if x + size[0] <= *width && y + size[1] <= *height {
                        for j in 0..size[1] {
                            let k = (y + j) * *width + x;
                            dest[k..k + size[0]]
                                .copy_from_slice(&pix[j * size[0]..(j + 1) * size[0]]);
                        }
                    }
                }
            } else {
                ui.images.insert(id, (size, pix));
            }
            ui.dirty.insert(id);
        }
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        let mut batches = Vec::new();
        for item in items {
            let start = indices.len() as u32;
            let first = verts.len() as u32;
            let tex = match &item.primitive {
                Primitive::Mesh(mesh) => {
                    if mesh.indices.is_empty() {
                        continue;
                    }
                    for v in &mesh.vertices {
                        verts.push(Vertex {
                            xy: [v.pos.x * scale, v.pos.y * scale],
                            uv: [v.uv.x, v.uv.y],
                            rgba: v.color.to_array(),
                        });
                    }
                    indices.extend(mesh.indices.iter().map(|i| first + *i));
                    key(mesh.texture_id)
                }
                Primitive::Callback(c) => {
                    let Some(a) = c.callback.downcast_ref::<Avatar>() else {
                        continue;
                    };
                    if a.renderer.active.lock().unwrap().as_ptr() != Arc::as_ptr(&a.assets) {
                        continue;
                    }
                    let [l, t, r, b] = screen(a.rect, scale);
                    if r <= l || b <= t || a.g.vertices.is_empty() {
                        continue;
                    }
                    dx12::draw(&a.g, &a.assets, r - l, b - t, a.rect, a.corner);
                    for (x, y, u, v) in [
                        (l, t, 0., 0.),
                        (r, t, 1., 0.),
                        (r, b, 1., 1.),
                        (l, b, 0., 1.),
                    ] {
                        verts.push(Vertex {
                            xy: [x as f32, y as f32],
                            uv: [u, v],
                            rgba: [255; 4],
                        });
                    }
                    indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first));
                    u64::MAX
                }
            };
            if tex != u64::MAX && ui.dirty.remove(&tex) {
                if let Some(([width, height], pixels)) = ui.images.get(&tex) {
                    assert_ne!(
                        ani_upload(tex, pixels.as_ptr().cast(), *width as u32, *height as u32),
                        0
                    );
                }
            }
            batches.push(Batch {
                tex,
                clip: screen(item.clip_rect, scale),
                start,
                count: indices.len() as u32 - start,
            });
        }
        if w > 0 && h > 0 {
            ui.frames += 1;
            let capture = ui.frames == 90 && std::env::var_os("ANI_DX_VERIFY").is_some();
            let mut out = if capture {
                vec![0u8; w as usize * h as usize * 4]
            } else {
                Vec::new()
            };
            let result = ani_present(
                hwnd,
                w,
                h,
                verts.as_ptr(),
                verts.len() as u32,
                indices.as_ptr(),
                indices.len() as u32,
                batches.as_ptr(),
                batches.len() as u32,
                if capture {
                    out.as_mut_ptr()
                } else {
                    std::ptr::null_mut()
                },
            );
            assert_ne!(result, 0, "DXGI present failed, see dx12.log");
            if capture {
                let img = image::RgbaImage::from_raw(w, h, out).unwrap();
                eprintln!("Direct DXGI sample {:?}", img.save("direct-verify.png"));
            }
        }
        for id in &textures.free {
            let id = key(*id);
            ui.images.remove(&id);
            ui.dirty.remove(&id);
            ani_free(id);
        }
    });
}
