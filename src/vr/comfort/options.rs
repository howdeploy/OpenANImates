//! One settings page for desktop and the pinned headset window. The caller
//! owns persistence and runtime changes. Rendering this form does no I/O.
use super::{egui, Preferences, MENU_RANGE};
use crate::ui::{theme, vr_audio::Mode};
use std::ops::RangeInclusive;

pub(super) struct Status {
    pub active: bool,
    pub standing_cm: Option<f32>,
    pub headset: Option<String>,
    pub english: bool,
}

// Keep the shared settings rail while retaining integer steps and D-pad input.
fn slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut i32,
    range: RangeInclusive<i32>,
    step: i32,
    unit: &str,
) -> bool {
    let (lo, hi) = range.into_inner();
    let mut at = *value as f32;
    let shown = format!("{value}{unit}");
    let title = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(13.),
        egui::Color32::WHITE,
    );
    let label = if title.size().x + 70. > ui.available_width() {
        theme::caption(ui, label);
        ""
    } else {
        label
    };
    let response = theme::slider(ui, label, &mut at, lo as f32..=hi as f32, &shown);
    if response.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        let delta = ui.input_mut(|i| {
            let right = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight);
            let left = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft);
            i32::from(right) - i32::from(left)
        });
        at += (step * delta) as f32;
        ui.painter().rect_stroke(
            response.rect.expand(3.),
            5.,
            egui::Stroke::new(1., ui.visuals().selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    }
    if at == *value as f32 {
        return false;
    }
    let next = (lo + ((at - lo as f32) / step as f32).round() as i32 * step).clamp(lo, hi);
    std::mem::replace(value, next) != next
}

pub(super) fn show(ui: &mut egui::Ui, p: &mut Preferences, status: Status) -> bool {
    let t = |ru: &'static str, en: &'static str| if status.english { en } else { ru };
    let cm = t(" см", " cm");
    let mut tidy = false;

    theme::card_title(ui, t("Рост и масштаб", "Height and scale"));
    theme::card(ui, |ui| {
        if slider(
            ui,
            t("Высота глаз", "Eye height"),
            &mut p.eye_cm,
            100..=210,
            1,
            cm,
        ) {
            p.height_pending = true;
        }
        if let Some(height) = status.standing_cm {
            ui.horizontal_wrapped(|ui| {
                theme::caption(ui, &format!("{} {height:.0}{cm}", t("Сейчас", "Current")));
                if theme::button(ui, t("Калибровать", "Calibrate")).clicked() {
                    p.height_pending = true;
                }
            });
        } else {
            theme::caption(
                ui,
                if status.active {
                    t(
                        "Высота изменится, когда встанешь с сиденья.",
                        "Eye height updates when you leave the seat.",
                    )
                } else {
                    t(
                        "Укажи расстояние от пола до глаз. Калибровка доступна в шлеме.",
                        "Set the distance from the floor to your eyes. Calibrate in the headset.",
                    )
                },
            );
        }
        theme::rule(ui);
        let offset = |ui: &mut egui::Ui| {
            slider(
                ui,
                t("Смещение", "Height offset"),
                &mut p.offset_cm,
                -80..=100,
                1,
                cm,
            )
        };
        let companion = |ui: &mut egui::Ui| {
            slider(
                ui,
                t("Масштаб компаньона", "Companion scale"),
                &mut p.companion_percent,
                90..=120,
                1,
                "%",
            )
        };
        let (manual, _) = theme::two_col(ui, offset, companion);
        if manual {
            p.height_pending = false;
        }
    });

    theme::card_title(ui, t("Повороты и ходьба", "Turning and walking"));
    theme::card(ui, |ui| {
        theme::segmented_modes(
            ui,
            "vr-turn",
            &mut p.smooth,
            &[
                (false, t("По шагам", "Snap"), true, ""),
                (true, t("Плавно", "Smooth"), true, ""),
            ],
        );
        if p.smooth {
            slider(
                ui,
                t("Скорость поворота", "Turn speed"),
                &mut p.speed,
                30..=240,
                5,
                t("°/с", "°/s"),
            );
        } else {
            slider(
                ui,
                t("Шаг поворота", "Turn angle"),
                &mut p.degrees,
                10..=90,
                5,
                "°",
            );
        }
        theme::rule(ui);
        let mut on = p.strength > 0;
        if theme::toggle(ui, &mut on, t("Виньетка при ходьбе", "Walking vignette")).changed()
        {
            p.strength = if on { 75 } else { 0 };
        }
        if on {
            slider(
                ui,
                t("Затемнение краёв", "Edge darkening"),
                &mut p.strength,
                1..=100,
                1,
                "%",
            );
        }
    });

    theme::card_title(ui, t("Руки и предметы", "Hands and objects"));
    theme::card(ui, |ui| {
        theme::toggle(
            ui,
            &mut p.solid_controllers,
            t(
                "Непрозрачные руки с контроллерами",
                "Opaque hands with controllers",
            ),
        );
        slider(
            ui,
            t("Наклон телефона в руке", "Phone tilt with controllers"),
            &mut p.phone_degrees,
            -30..=60,
            1,
            "°",
        );
        theme::rule(ui);
        theme::toggle(
            ui,
            &mut p.physics,
            t("Физика предметов и броски", "Object physics and throwing"),
        );
        theme::caption(
            ui,
            if p.physics {
                t(
                    "Удерживай хват, чтобы нести предмет. Отпусти, чтобы бросить.",
                    "Hold grip to carry an item. Release to throw.",
                )
            } else {
                t(
                    "Повторный хват возвращает предмет на место.",
                    "Grab again to return an item to its place.",
                )
            },
        );
        let tidy_label = if ui.available_width() < 230. {
            t("Вернуть предметы", "Tidy up")
        } else {
            t("Вернуть предметы на места", "Tidy up loose items")
        };
        tidy = theme::button(ui, tidy_label).clicked();
    });

    theme::card_title(ui, t("Меню и графика", "Menus and graphics"));
    theme::card(ui, |ui| {
        slider(
            ui,
            t("Расстояние до кругового меню", "Radial menu distance"),
            &mut p.menu_cm,
            MENU_RANGE,
            1,
            cm,
        );
        let mut percent = p.render_percent as i32;
        if slider(
            ui,
            t("Разрешение на глаз", "Per-eye resolution"),
            &mut percent,
            60..=100,
            1,
            "%",
        ) {
            p.render_percent = percent as u32;
        }
        theme::caption(
            ui,
            t(
                "Новое разрешение применится при следующем запуске VR (F9).",
                "Resolution changes take effect next time you start VR (F9).",
            ),
        );
    });

    theme::card_title(ui, t("Вывод звука", "Audio output"));
    theme::card(ui, |ui| {
        let both = if ui.available_width() < 320. {
            t("Оба", "Both")
        } else {
            t("Шлем и ПК", "Headset + PC")
        };
        let items = [
            (Mode::Headset, t("Шлем", "Headset"), true, ""),
            (Mode::Both, both, true, ""),
            (Mode::Pc, t("ПК", "PC"), true, ""),
        ];
        if ui.available_width() >= 220. {
            theme::segmented_modes(ui, "vr-audio", &mut p.audio, &items);
        } else {
            for (mode, label, _, _) in items {
                if theme::choice(ui, label, p.audio == mode).clicked() {
                    p.audio = mode;
                }
            }
        }
        if status.active && p.audio != Mode::Pc {
            theme::caption(
                ui,
                status.headset.as_deref().unwrap_or(t(
                    "Шлем не найден. Звук идёт через Windows.",
                    "Headset unavailable. Using Windows audio.",
                )),
            );
        }
    });

    ui.add_space(12.);
    if theme::button(ui, t("Сбросить настройки VR", "Reset VR settings")).clicked()
    {
        *p = Preferences::default();
    }
    ui.add_space(6.);
    tidy
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_fits_compact_and_headset_panes_without_changing_values() {
        for width in [218., 266., 366., 595.] {
            for english in [false, true] {
                let mut p = Preferences {
                    smooth: english,
                    strength: 65,
                    ..Default::default()
                };
                let original = p;
                let ctx = egui::Context::default();
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width, 2200.),
                    )),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let status = Status {
                                active: true,
                                standing_cm: Some(165.),
                                headset: Some("OpenXR Virtual Headset Audio Device".to_owned()),
                                english,
                            };
                            assert!(!show(ui, &mut p, status));
                            assert!(
                                ui.min_rect().width() <= width + 1.,
                                "width {width}, got {:?}",
                                ui.min_rect()
                            );
                        });
                });
                assert!(p == original);
            }
        }
    }
}
