//! VR launcher. Touch, ray and paint use the same portrait pixel coordinates.
use super::super::{openani_os::Display, render, russian};
use super::egui::{self, pos2, vec2, Align2, Color32 as Color, FontId, Pos2, Rect, Stroke};
use super::{Object, Room};

pub(super) const SCALE: f32 = 0.1344 / 1280.;
pub(super) fn screen_size(landscape: bool) -> egui::Vec2 {
    let portrait = vec2(720., 1280.);
    if landscape {
        vec2(portrait.y, portrait.x)
    } else {
        portrait
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Ceiling,
    Lamp,
    Music,
    Tv,
    Settings,
    Terminal,
}
const TILES: [Tile; 6] = [
    Tile::Ceiling,
    Tile::Lamp,
    Tile::Music,
    Tile::Tv,
    Tile::Settings,
    Tile::Terminal,
];

fn bounds(i: usize) -> Rect {
    Rect::from_min_size(
        pos2(40. + 332. * (i % 2) as f32, 270. + 256. * (i / 2) as f32),
        vec2(308., 232.),
    )
}
fn pixels(uv: Pos2) -> Pos2 {
    let size = screen_size(false);
    pos2(uv.x * size.x, uv.y * size.y)
}
fn tile(uv: Pos2) -> Option<Tile> {
    TILES
        .into_iter()
        .enumerate()
        .find_map(|(i, t)| bounds(i).contains(pixels(uv)).then_some(t))
}
impl Room {
    pub(super) fn vr_phone_launch(&mut self, uv: Pos2) {
        if !self.phone.held || self.vr_phone_app() {
            return;
        }
        match tile(uv) {
            Some(Tile::Ceiling) if !self.apartment.reserved(Object::CeilingSwitch) => {
                self.ceiling = !self.ceiling
            }
            Some(Tile::Lamp) if !self.apartment.reserved(Object::Lamp) => self.lamp = !self.lamp,
            Some(Tile::Music) if !self.apartment.reserved(Object::Speaker) => self.speaker.open(),
            Some(Tile::Tv) if !self.apartment.reserved(Object::Television) => {
                self.tv.visible = true
            }
            Some(Tile::Settings) => self.vr.settings.toggle(self.vr.head),
            Some(Tile::Terminal) => self.displays.os.launch(Display::Phone),
            _ => {}
        }
    }

    pub(super) fn vr_phone_home(&self, p: &egui::Painter) {
        let ru = russian();
        let minutes = (self.settings.hour.unwrap_or_else(render::hour) * 60.).round() as u32 % 1440;
        let mint = Color::from_rgb(132, 244, 211);
        let dim = Color::from_rgb(163, 188, 207);
        let ink = Color::from_rgb(14, 29, 44);
        let text = |at: Pos2, s: &str, sz, color| {
            p.text(
                at,
                Align2::CENTER_CENTER,
                s,
                FontId::proportional(sz),
                color,
            );
        };
        p.rect_filled(
            Rect::from_min_size(Pos2::ZERO, screen_size(false)),
            32.,
            Color::from_black_alpha(112),
        );
        text(pos2(360., 62.), "OpenANI OS", 32., mint);
        text(
            pos2(360., 166.),
            &format!("{:02}:{:02}", minutes / 60, minutes % 60),
            108.,
            Color::WHITE,
        );
        let hot = self.vr.phone_uv.and_then(tile);
        let labels = if ru {
            [
                "Верхний свет",
                "Лампа",
                "Музыка",
                "Телевизор",
                "Настройки",
                "CanvasTTY",
            ]
        } else {
            [
                "Ceiling light",
                "Lamp",
                "Music",
                "Television",
                "Settings",
                "CanvasTTY",
            ]
        };
        for (i, t) in TILES.into_iter().enumerate() {
            let b = bounds(i);
            let active = match t {
                Tile::Ceiling => self.ceiling,
                Tile::Lamp => self.lamp,
                Tile::Tv => self.tv.playing(),
                _ => false,
            };
            let hover = Some(t) == hot;
            let bg = if active {
                mint
            } else if hover {
                Color::from_rgb(53, 84, 108)
            } else {
                ink
            };
            let fg = if active { ink } else { Color::WHITE };
            let accent = if active { ink } else { mint };
            p.rect_filled(b, 34., bg);
            if hover {
                p.rect_stroke(
                    b,
                    34.,
                    Stroke::new(5.0_f32, Color::WHITE),
                    egui::StrokeKind::Inside,
                );
            }
            let c = b.center() - vec2(0., 30.);
            let stroke = Stroke::new(7.0_f32, accent);
            let line = |x, y, u, v| {
                p.line_segment([c + vec2(x, y), c + vec2(u, v)], stroke);
            };
            match t {
                Tile::Ceiling => {
                    p.circle_stroke(c, 25., stroke);
                    for n in 0..8 {
                        let d = egui::Vec2::angled(n as f32 * std::f32::consts::FRAC_PI_4);
                        p.line_segment([c + d * 36., c + d * 49.], stroke);
                    }
                }
                Tile::Lamp => {
                    line(-24., -40., 24., -40.);
                    line(-24., -40., -42., 8.);
                    line(24., -40., 42., 8.);
                    line(-42., 8., 42., 8.);
                    line(0., 8., 0., 40.);
                    line(-27., 40., 27., 40.);
                }
                Tile::Music => {
                    for (n, h) in [15., 32., 46., 26., 17.].into_iter().enumerate() {
                        let x = (n as f32 - 2.) * 17.;
                        line(x, -h, x, h);
                    }
                }
                Tile::Tv => {
                    p.rect_stroke(
                        Rect::from_center_size(c - vec2(0., 7.), vec2(102., 69.)),
                        9.,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    line(-25., 40., 25., 40.);
                }
                Tile::Settings => {
                    for (y, x) in [(-31., -13.), (0., 19.), (31., -22.)] {
                        line(-44., y, 44., y);
                        p.circle(c + vec2(x, y), 10., bg, stroke);
                    }
                }
                Tile::Terminal => {
                    line(-38., -31., -7., 0.);
                    line(-7., 0., -38., 31.);
                    line(0., 31., 44., 31.);
                }
            }
            text(b.center() + vec2(0., 56.), labels[i], 38., fg);
        }
        if let Some(message) = self.displays.os.vr_terminal_error() {
            let g = p.layout(
                message.to_owned(),
                FontId::proportional(27.),
                Color::WHITE,
                630.,
            );
            p.galley(pos2(45., 1060.), g, Color::WHITE);
        } else {
            text(
                pos2(360., 1125.),
                if ru {
                    "Касание или курок"
                } else {
                    "Touch or trigger"
                },
                34.,
                dim,
            );
            text(
                pos2(360., 1192.),
                if ru {
                    "Grip   Положить"
                } else {
                    "Grip   Put down"
                },
                30.,
                dim,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{vec3, Input, Mat4, Vec3, SIDES};
    use super::*;
    fn uv(i: usize) -> Pos2 {
        let p = bounds(i).center();
        pos2(p.x / 720., p.y / 1280.)
    }
    fn setup(i: usize) -> Room {
        let mut r = Room::default();
        assert!(r.vr_pickup(i, r.phone.hit_box().0));
        r.vr.input.pads[i].grip = Some(Mat4::from_translation(vec3(0.1, 1.3, -0.5)));
        r
    }
    #[test]
    fn controller_phone_is_flatter_and_touch_plane_follows_glass() {
        for i in 0..2 {
            let r = setup(i);
            let model = r.vr_phone_model().unwrap();
            let panel = r.vr_phone_panel().unwrap();
            assert!(model.y_axis.y > 0.95);
            assert!(model.y_axis.truncate().distance(panel.z_axis.truncate()) < 1e-5);
            assert!(
                (model.inverse() * panel)
                    .w_axis
                    .truncate()
                    .distance(Vec3::Y * 0.006)
                    < 1e-5
            );
        }
    }
    #[test]
    fn phone_tiles_work_with_both_index_pads_and_do_not_repeat() {
        for i in 0..2 {
            let mut r = setup(i);
            let m = r.vr_phone_panel().unwrap();
            let at = uv(0);
            let p = vec3((at.x - 0.5) * 0.0756, (0.5 - at.y) * 0.1344, 0.);
            let mut j = [p + Vec3::Z * 0.16; 25];
            j[6] = p + Vec3::Z * 0.09;
            j[7] = p + Vec3::Z * 0.06;
            j[8] = p + Vec3::Z * 0.023;
            j[9] = p - Vec3::Z * 0.013;
            r.vr.input.pads[1 - i].joints = Some(j.map(|v| m.transform_point3(v)));
            let before = r.ceiling;
            assert!(r.vr_phone_input(Input::default()));
            assert!(r.vr_phone_input(Input::default()));
            assert_ne!(before, r.ceiling);
            let j = r.vr.input.pads[1 - i].joints.take();
            assert!(!r.vr_phone_input(Input::default()));
            r.vr.input.pads[1 - i].joints = j;
            assert!(r.vr_phone_input(Input::default()));
            assert_eq!(before, r.ceiling);
        }
    }
    #[test]
    fn phone_handoff_rotates_glass_and_home_closes_app() {
        let mut r = setup(0);
        r.displays.os.test_phone_screen();
        r.vr.input.pads[1].grip = r.vr.input.pads[0].grip;
        let at = r.vr.prop(SIDES[0]).unwrap().w_axis.truncate();
        assert!(r.vr_handoff(1, at));
        let m = r.vr_phone_panel().unwrap();
        let home = m * Mat4::from_translation(vec3(-0.058, -0.035, 0.2));
        r.vr.input.pads[0].aim = Some(home);
        r.vr.input.pads[0].press = true;
        assert!(r.vr_phone_input(Input::default()));
        assert!(!r.vr_phone_app() && r.phone.held);
        r.vr_grab(1);
        assert!(!r.phone.held);
    }
    #[test]
    fn terminal_screen_uv_matches_both_handed_meshes() {
        for i in 0..2 {
            let mut r = setup(i);
            r.displays.os.test_phone_screen();
            let panel = r.vr_phone_panel().unwrap();
            let model = r.vr_phone_model().unwrap();
            for uv in [pos2(0.1, 0.2), pos2(0.4, 0.85), pos2(0.96, 0.14)] {
                let p =
                    panel.transform_point3(vec3((uv.x - 0.5) * 0.1344, (0.5 - uv.y) * 0.0756, 0.));
                let local = model.inverse().transform_point3(p);
                let mut tex = pos2(0.5 + local.z / 0.1344, 0.5 - local.x / 0.0756);
                if i == 0 {
                    tex = pos2(1. - tex.x, 1. - tex.y);
                }
                assert!(tex.distance(uv) < 0.0001);
            }
        }
    }

    #[test]
    fn controller_clicks_lamp_then_returns_phone_to_desk() {
        for i in 0..2 {
            let mut r = setup(i);
            let m = r.vr_phone_panel().unwrap();
            let at = uv(1);
            let local = vec3((at.x - 0.5) * 0.0756, (0.5 - at.y) * 0.1344, 0.3);
            r.vr.input.pads[1 - i].aim = Some(m * Mat4::from_translation(local));
            let before = r.lamp;
            let old = r.vr.input;
            r.vr.input.pads[1 - i].press = true;
            assert!(r.vr_phone_input(old));
            assert!(r.vr_phone_input(r.vr.input));
            assert_ne!(before, r.lamp);
            r.vr.input.pads[i].grip = Some(Mat4::from_translation(r.phone.hit_box().0));
            r.vr_grab(i);
            assert!(!r.phone.held && r.phone.spot == 0);
        }
    }

    #[test]
    fn phone_controls_use_room_panels() {
        let mut r = setup(1);
        r.vr_phone_launch(uv(2));
        assert!(r.speaker.visible);
        r.vr_ui_close();
        r.vr_phone_launch(uv(3));
        assert!(r.tv.visible);
        r.vr_ui_close();
        r.vr_phone_launch(uv(4));
        assert!(r.vr_settings_visible());
        assert!(tile(pos2(0.5, 0.5)).is_none());
    }
}
