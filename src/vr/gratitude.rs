//! Completed assistant replies only. A future explicit agent cue can use
//! the same event without depending on the phrase recognizer.
use super::{gesture_library as clips, reactions::Interaction, transition::Transition, Room};
#[derive(Default)]
pub(super) struct Thanks {
    pending: bool,
    cheeks: Transition,
    body: Transition,
}
fn grateful(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.split(['.', '!', '?', '\n', '…']).any(|s| {
        let line = s.trim_start_matches(|c: char| {
            c.is_whitespace() || matches!(c, '—' | '-' | '*' | '❤' | '😊')
        });
        if line.starts_with(['«', '"', '“', '\'']) {
            return false;
        }
        let mut words = line
            .split(|c: char| !c.is_alphabetic())
            .filter(|v| !v.is_empty())
            .peekable();
        if matches!(words.peek(), Some(&"ой" | &"ох" | &"ах" | &"и" | &"oh")) {
            words.next();
        }
        let a = words.next().unwrap_or("");
        let b = words.next().unwrap_or("");
        let c = words.next().unwrap_or("");
        match (a, b, c) {
            ("спасибо", "ему" | "ей" | "им" | "всем" | "говорить" | "сказать", _) => {
                false
            }
            ("спасибо" | "благодарю" | "thanks", _, _)
            | ("большое" | "огромное", "спасибо", _)
            | ("я", "тебе" | "вам", "благодарна")
            | ("я", "благодарна", "тебе" | "вам")
            | ("thank", "you", _) => true,
            _ => false,
        }
    })
}
pub(super) fn receive(room: &mut Room, event: Interaction) {
    if let Interaction::Gratitude = event {
        room.vr.thanks.pending = true
    }
}
impl Room {
    pub(in crate::ui) fn vr_agent_reply(&mut self, text: &str) {
        if self.vr_active() && grateful(text) {
            self.emit_interaction(Interaction::Gratitude)
        }
    }
    pub(in crate::ui::game) fn thanks_tick(&mut self, free: bool, dt: f32) -> bool {
        let available = free
            && self.can_guide()
            && !self.vr_pauses_autonomy()
            && !self.resident.walking()
            && !self.resident.focused()
            && !self.apartment.holds_position()
            && !self.interactions.reserved()
            && !self.chess.viewing()
            && !self.invite;
        let state = &mut self.vr.thanks;
        if std::mem::take(&mut state.pending) && !state.cheeks.active() {
            let clip = clips::thanks();
            state.cheeks = Transition::start(clip.map_or(3., |m| m.duration));
            if let Some(m) = clip.filter(|_| available) {
                state.body = Transition::start(m.duration);
            }
        }
        if !available {
            state.body.interrupt()
        }
        state.cheeks.advance(dt);
        state.body.advance(dt);
        state.body.active()
    }
    pub(in crate::ui::game) fn thanks_clip(&self) -> Option<(&'static crate::ui::dance::Motion, f32, f32)> {
        let (t, w) = self.vr.thanks.body.sample()?;
        Some((clips::thanks()?, t, w))
    }
    pub(in crate::ui::game) fn thanks_blush(&self) -> f32 {
        self.vr.thanks.cheeks.sample().map_or(0., |s| 0.28 * s.1)
    }
    pub(in crate::ui::game) fn vr_thanking(&self) -> bool {
        self.vr.thanks.body.active()
    }
}
#[test]
fn recognize_direct_thanks_not_reports_or_negation() {
    for s in [
        "Спасибо тебе!",
        "Ой, огромное спасибо!",
        "Я тебе благодарна.",
        "Получилось! Спасибо!",
        "Thank you!",
    ] {
        assert!(grateful(s), "{s}")
    }
    for s in [
        "Нет, спасибо",
        "Она сказала спасибо",
        "«Спасибо»",
        "спасибочкина",
        "Спасибо ему",
        "Не благодари",
        "",
    ] {
        assert!(!grateful(s), "{s}")
    }
}
#[test]
fn busy_thanks_only_blushes_and_never_queues_body() {
    let mut r = Room::default();
    r.emit_interaction(Interaction::Gratitude);
    assert!(!r.thanks_tick(false, 0.04));
    for _ in 0..10 {
        assert!(!r.thanks_tick(true, 0.04))
    }
    assert!((r.thanks_blush() - 0.28).abs() < 0.001);
    for _ in 0..120 {
        r.thanks_tick(true, 0.04);
    }
    assert_eq!(r.thanks_blush(), 0.);
}
