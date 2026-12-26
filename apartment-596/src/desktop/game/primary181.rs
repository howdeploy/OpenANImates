/// Button reconciliation for first-person fixtures only. No clicks go to egui.
#[derive(Clone, Copy, Default)]
pub(super) struct Primary {
    pub(super) pressed: bool,
    pub(super) down: bool,
    pub(super) released: bool,
    pub(super) ordered_press: bool,
    pub(super) unordered_release: bool,
    pub(super) cancel: bool,
}
impl Primary {
    pub(super) fn events(pressed: bool, down: bool, released: bool) -> Self {
        Self { pressed, down, released, ordered_press: pressed, ..Self::default() }
    }
}

#[derive(Default)]
pub(super) struct NativePrimary {
    previous: Option<bool>,
    inherited: bool,
}

impl NativePrimary {
    pub(super) fn reconcile(&mut self, events: Primary, physical: Option<bool>) -> Primary {
        let Some(now) = physical else {
            // Lost focus, a real UI owns pointer, or HWND no longer belongs to us.
            self.previous = None;
            self.inherited = false;
            return Primary { cancel: true, ..Primary::default() };
        };
        let Some(before) = self.previous.replace(now) else {
            // Never drag from the click that focused the window/closed a real UI.
            self.inherited = now;
            return Primary::default();
        };
        if self.inherited {
            if !now { self.inherited = false; }
            return Primary::default();
        }
        if !events.pressed && events.released && now && before {
            // Actual release, but a fresh press was lost between polls. Do not
            // carry the old grip into that unrelated physical hold.
            self.inherited = true;
            return Primary { released: true, ..Primary::default() };
        }
        Primary {
            pressed: events.pressed || now && !before,
            down: now,
            released: events.released || before && !now,
            ordered_press: events.ordered_press,
            // Motion arriving on a release with no timestamp may be post-release.
            // Commit the last observed intent instead of feeding it to the fixture.
            unordered_release: before && !now && !events.released && !events.pressed,
            cancel: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn idle() -> Primary { Primary::default() }
    #[test]
    fn lost_press_and_release_recover_while_position_missing() {
        let mut state=NativePrimary::default();
        assert!(!state.reconcile(idle(),Some(false)).pressed);
        let start=state.reconcile(idle(),Some(true));
        assert!(start.pressed && start.down && !start.ordered_press);
        let held=state.reconcile(idle(),Some(true));
        assert!(!held.pressed && held.down && !held.released);
        let end=state.reconcile(Primary::events(false,true,false),Some(false));
        assert!(end.released && !end.down && end.unordered_release);
        assert!(state.reconcile(idle(),Some(true)).pressed);
    }
    #[test]
    fn focus_and_real_menu_cancel_without_inheriting_held_button() {
        let mut state=NativePrimary::default();
        state.reconcile(idle(),Some(false));
        assert!(state.reconcile(idle(),Some(true)).pressed);
        assert!(state.reconcile(idle(),None).cancel);
        assert!(!state.reconcile(Primary::events(true,true,false),Some(true)).pressed);
        assert!(!state.reconcile(idle(),Some(true)).down);
        assert!(!state.reconcile(idle(),Some(false)).pressed);
        assert!(state.reconcile(idle(),Some(true)).pressed);
    }
    #[test]
    fn ordinary_egui_clicks_keep_order_and_short_press() {
        let mut state=NativePrimary::default();
        state.reconcile(idle(),Some(false));
        let down=state.reconcile(Primary::events(true,true,false),Some(true));
        assert!(down.pressed && down.ordered_press);
        let pair=state.reconcile(Primary::events(true,true,true),Some(true));
        assert!(pair.pressed && pair.down && pair.released && pair.ordered_press);
        assert!(state.reconcile(Primary::events(false,false,true),Some(false)).released);
        let tap=state.reconcile(Primary::events(true,false,true),Some(false));
        assert!(tap.pressed && tap.released && !tap.down && tap.ordered_press);
    }
    #[test]
    fn cannot_reuse_old_grip_when_only_up_was_received() {
        let mut state=NativePrimary::default();
        state.reconcile(idle(),Some(false));
        state.reconcile(idle(),Some(true));
        let gap=state.reconcile(Primary::events(false,false,true),Some(true));
        assert!(gap.released && !gap.down && !gap.pressed);
        assert!(!state.reconcile(idle(),Some(true)).down);
    }
}
