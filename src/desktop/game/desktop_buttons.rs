//! Recover missing button edges while the game confines the desktop cursor.
use super::{egui, Room};
use egui::{Event, PointerButton, RawInput};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_LBUTTON, VK_RBUTTON};

impl Room {
    pub(in crate::ui) fn reconcile_buttons(&mut self, ctx: &egui::Context, input: &mut RawInput) {
        if !self.captured
            || self.vr_active()
            || !input.focused
            || !ctx.input(|i| i.focused)
            || input
                .events
                .iter()
                .any(|e| matches!(e, Event::WindowFocused(_)))
        {
            self.native_buttons = None;
            return;
        }
        let pos = ctx.input(|i| {
            i.pointer
                .latest_pos()
                .unwrap_or_else(|| i.screen_rect().center())
        });
        let current =
            [VK_LBUTTON, VK_RBUTTON].map(|key| unsafe { GetKeyState(i32::from(key)) } < 0);
        let last = self.native_buttons.replace(current);
        for (idx, button) in [PointerButton::Primary, PointerButton::Secondary]
            .into_iter()
            .enumerate()
        {
            let down = current[idx];
            if down && last.is_none_or(|old| old[idx]) {
                continue;
            }
            let previous = ctx.input(|i| i.pointer.button_down(button));
            reconcile(input, button, previous, down, pos);
        }
    }
}
fn reconcile(
    input: &mut RawInput,
    button: PointerButton,
    previous: bool,
    down: bool,
    pos: egui::Pos2,
) {
    if previous == down
        || input
            .events
            .iter()
            .any(|e| matches!(e,Event::PointerButton{button:b,..} if *b==button))
    {
        return;
    }
    input.events.push(Event::PointerButton {
        pos,
        button,
        pressed: down,
        modifiers: input.modifiers,
    });
}

#[test]
fn repairs_missing_edges_without_repeating_native_presses() {
    let mut raw = RawInput::default();
    let b = PointerButton::Primary;
    for _ in 0..2 {
        reconcile(&mut raw, b, false, true, egui::Pos2::ZERO);
    }
    assert_eq!(raw.events.len(), 1);
    raw.events.clear();
    reconcile(&mut raw, b, true, true, egui::Pos2::ZERO);
    assert!(raw.events.is_empty());
    reconcile(&mut raw, b, true, false, egui::Pos2::ZERO);
    assert!(matches!(
        raw.events.as_slice(),
        [Event::PointerButton { pressed: false, .. }]
    ));
}
