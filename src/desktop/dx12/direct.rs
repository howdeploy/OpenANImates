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
    fn ani_upload(auxiliary: u32, tex: u64, pixels: *const u8, w: u32, h: u32) -> i32;
    fn ani_free(tex: u64);
    fn ani_close_ui();
    fn ani_release_surface(auxiliary: u32, hwnd: isize);
    fn ani_preserve_visual(hwnd: isize, old_x: i32, old_y: i32) -> i32;
    fn ani_present(
        auxiliary: u32,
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
    // egui textures have one shared CPU namespace, but each renderer has its
    // own GPU atlas. Every update is consumed independently by both.
    dirty: [std::collections::HashSet<u64>; 2],
    frames: u32,
}
thread_local! {static STATE: RefCell<Ui>=RefCell::new(Ui::default());}
/// Compensate only a successful programmatic geometry move, never a user drag.
/// Native side is a no-op when handoff is disabled.
pub(crate) fn preserve_visual(hwnd: isize, old_origin: [i32; 2]) -> bool {
    unsafe { ani_preserve_visual(hwnd,old_origin[0],old_origin[1]) != 0 }
}
pub(super) fn invalidate() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let ids = s.images.keys().copied().collect();
        // Avatar resets only invalidate its atlas; secondary UI is persistent.
        s.dirty[0] = ids;
    });
}
pub(in super::super) fn close_ui() {
    unsafe { ani_close_ui(); }
    STATE.with(|s| {
        let mut s=s.borrow_mut();
        let ids=s.images.keys().copied().collect();
        s.dirty[1]=ids;
    });
}
#[cfg(test)]
mod auxiliary_atlas_tests {
    use super::*;

    #[test]
    fn avatar_reset_keeps_auxiliary_atlas_resident() {
        STATE.with(|state| {
            let mut s=state.borrow_mut();
            *s=Ui::default();
            s.images.insert(17, ([1, 1], vec![[255; 4]]));
            s.dirty[1].insert(23);
        });
        invalidate();
        STATE.with(|state| {
            let mut s=state.borrow_mut();
            assert!(s.dirty[0].contains(&17));
            assert!(!s.dirty[1].contains(&17));
            assert!(s.dirty[1].contains(&23));
            assert!(s.images.contains_key(&17));
            *s=Ui::default();
        });
    }
}
// Test-only, one-shot root backbuffer before Present, not an OS screenshot.
#[cfg(test)]
pub(crate) struct TestReadback {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    /// Submitted pixel-space destination quad and scissor.
    pub avatar_quads: Vec<([i32; 4], [i32; 4])>,
    pub presented: bool,
}
#[cfg(test)]
thread_local! {
    static TEST_READBACK_ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TEST_READBACK: RefCell<Option<TestReadback>> = const { RefCell::new(None) };
}
#[cfg(test)]
pub(crate) fn request_test_readback() {
    TEST_READBACK.with(|r| { r.borrow_mut().take(); });
    TEST_READBACK_ARMED.with(|a| a.set(true));
}
#[cfg(test)]
pub(crate) fn take_test_readback() -> Option<TestReadback> {
    TEST_READBACK.with(|r| r.borrow_mut().take())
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
    auxiliary: bool,
    [w, h]: [u32; 2],
    scale: f32,
    items: &[egui::ClippedPrimitive],
    textures: &egui::TexturesDelta,
) {
    use egui::epaint::Primitive;
    STATE.with(|state| unsafe {
        let mut ui = state.borrow_mut();
        let context=usize::from(auxiliary);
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
            for dirty in &mut ui.dirty { dirty.insert(id); }
        }
        // Zero-sized calls release a closing/minimized HWND without changing
        // either renderer, texture cache, or the other live viewport.
        #[cfg(test)]
        let requested = !auxiliary && TEST_READBACK_ARMED.with(|a| a.replace(false));
        if w == 0 || h == 0 {
            #[cfg(test)]
            if requested {
                TEST_READBACK.with(|r| *r.borrow_mut() = Some(TestReadback {
                    size: [w,h], rgba: Vec::new(), avatar_quads: Vec::new(), presented: false,
                }));
            }
            ani_release_surface(auxiliary as u32, hwnd);
            for id in &textures.free {
                let id=key(*id);
                ui.images.remove(&id);
                for dirty in &mut ui.dirty { dirty.remove(&id); }
                ani_free(id);
            }
            return;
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
                    // Avatar callbacks are exclusive to the root scene.
                    if auxiliary { continue; }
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
            if tex != u64::MAX && ui.dirty[context].remove(&tex) {
                if let Some(([width, height], pixels)) = ui.images.get(&tex) {
                    assert_ne!(
                        ani_upload(auxiliary as u32, tex, pixels.as_ptr().cast(), *width as u32, *height as u32),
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
            let verify_file = ui.frames == 90 && std::env::var_os("ANI_DX_VERIFY").is_some();
            let capture = verify_file;
            #[cfg(test)]
            let capture = capture || requested;
            let mut out = if capture {
                vec![0u8; w as usize * h as usize * 4]
            } else {
                Vec::new()
            };
            let result = ani_present(
                auxiliary as u32,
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
            #[cfg(test)]
            if requested {
                let avatar_quads = batches.iter().filter(|b| b.tex == u64::MAX && b.count >= 3).map(|b| {
                    let lo = &verts[indices[b.start as usize] as usize];
                    let hi = &verts[indices[b.start as usize + 2] as usize];
                    ([lo.xy[0] as i32,lo.xy[1] as i32,hi.xy[0] as i32,hi.xy[1] as i32],b.clip)
                }).collect();
                let rgba = if verify_file { out.clone() } else { std::mem::take(&mut out) };
                TEST_READBACK.with(|r| *r.borrow_mut() = Some(TestReadback {
                    size: [w,h], rgba, avatar_quads, presented: result == 1,
                }));
            }
            if verify_file && result == 1 {
                let img = image::RgbaImage::from_raw(w, h, out).unwrap();
                eprintln!("Direct DXGI sample {:?}", img.save("direct-verify.png"));
            }
        }
        for id in &textures.free {
            let id = key(*id);
            ui.images.remove(&id);
            for dirty in &mut ui.dirty { dirty.remove(&id); }
            ani_free(id);
        }
    });
}
