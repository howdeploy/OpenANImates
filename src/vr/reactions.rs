//! Dispatch typed local events synchronously, once in simulation.
//! Subscribers receive the same event independently of the AI attention winner.
use super::super::companion::gestures::HeadStroke;
use super::{Room, Vec3};

#[derive(Clone, Copy)]
pub(in crate::ui::game) enum Interaction {
    Gratitude,
    AgentAnger,
    HeadStroke {
        hand: usize,
        started: bool,
        stroke: HeadStroke,
    },
    ThrownImpact {
        point: Vec3,
    },
    TailGrab {
        hand: usize,
        point: Vec3,
    },
}

// Register additional local subscribers here. A future dialogue adapter can
// queue a cue on the first sample, without generating speech in the input loop.
type Listener = fn(&mut Room, Interaction);
const LISTENERS: &[Listener] = &[expression, protest, feedback, super::gratitude::receive];

impl Room {
    pub(in crate::ui) fn vr_agent_anger(&mut self) {
        if self.vr_active() {
            self.emit_interaction(Interaction::AgentAnger);
        }
    }
    pub(in crate::ui::game) fn emit_interaction(&mut self, event: Interaction) {
        for listener in LISTENERS {
            listener(self, event);
        }
    }
}
fn expression(r: &mut Room, event: Interaction) {
    if let Interaction::HeadStroke { stroke, .. } = event {
        // Both hands can emit events. Drive facial animation once per tick.
        r.vr.gestures.pending.get_or_insert(stroke);
        r.vr.tail.interrupt();
    }
}
fn protest(r: &mut Room, event: Interaction) {
    if matches!(event, Interaction::ThrownImpact {point} if !point.is_finite()) {
        return;
    }
    let point = match event {
        Interaction::TailGrab { point, .. } => Some(point),
        Interaction::ThrownImpact { .. } | Interaction::AgentAnger
            if !r.vr.tail.active() && !r.vr_guiding() && !r.vr_contact_blocked() =>
        {
            None
        }
        _ => return,
    };
    r.vr.tail.start(
        point,
        r.eye - r.resident.position,
        r.resident.yaw,
        r.can_guide() && !r.vr_guiding(),
    );
    if matches!(event, Interaction::ThrownImpact { .. }) && r.vr_seated_reaction() {
        if let Some(clip) = r.vr.angry {
            r.vr.tail.seated_gesture(clip.duration);
        }
    }
}
fn feedback(r: &mut Room, event: Interaction) {
    match event {
        Interaction::TailGrab { hand, .. } => r.vr.pulse(hand),
        Interaction::HeadStroke {
            hand,
            started: true,
            ..
        } if !r.vr.touching[hand] => r.vr.pulse(hand),
        _ => {}
    }
}
