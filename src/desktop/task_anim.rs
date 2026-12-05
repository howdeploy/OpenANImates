//! Extension point for state-driven assistant task animations and diegetic HUD overlays.
//!
//! This module is intentionally scaffolded as a no-op on the `dev` branch so another agent
//! can author procedural poses, clip playback (`clips/*.json`), and 2D/egui overlays
//! without rewiring `rig.rs`, `app.rs`, or the Linux launcher pipeline.
//!
//! See `docs/DEV_AGENT_TASK_ANIMATIONS.md` for the full contract and priority rules.

use super::{Rig, Trs};
use crate::agent_task::{AgentTaskPhase, AgentTaskSnapshot, TaskMode};
use crate::ui::emotions::HeadAnchor;
use eframe::egui;

/// Canonical optional clip names (`<package>/clips/<name>.json`) that can be loaded
/// through `Rig::acts` when present on an avatar package.
pub(crate) const CLIP_LISTEN: &str = "task_listen";
pub(crate) const CLIP_THINK: &str = "task_think";
pub(crate) const CLIP_LAUNCH_APP: &str = "task_launch_app";
pub(crate) const CLIP_WORK: &str = "task_work";
pub(crate) const CLIP_CODE: &str = "task_code";
pub(crate) const CLIP_DONE: &str = "task_done";
pub(crate) const CLIP_FAIL: &str = "task_fail";

/// Maps an `AgentTaskPhase` to its canonical optional clip name in `Rig::acts`.
pub(crate) fn clip_name(phase: &AgentTaskPhase) -> Option<&'static str> {
    match phase {
        AgentTaskPhase::Idle => None,
        AgentTaskPhase::Listening { .. } => Some(CLIP_LISTEN),
        AgentTaskPhase::Thinking { mode: TaskMode::Code } => Some(CLIP_CODE),
        AgentTaskPhase::Thinking { .. } => Some(CLIP_THINK),
        AgentTaskPhase::LaunchingApp { .. } => Some(CLIP_LAUNCH_APP),
        AgentTaskPhase::RunningTool { .. } => Some(CLIP_WORK),
        AgentTaskPhase::Succeeded { .. } => Some(CLIP_DONE),
        AgentTaskPhase::Failed { .. } => Some(CLIP_FAIL),
    }
}

/// Returns `true` when the desktop UI should keep repainting at ~60 Hz for task feedback.
pub(crate) fn needs_repaint(task: &AgentTaskSnapshot) -> bool {
    !task.phase.is_idle()
}

/// Hook called from `Rig::evaluate_inner` right before `Act::apply` when the avatar is in
/// `Activity::Idle` and no explicit `Act` or `knock` animation is overriding the body.
///
/// Implementation guidelines for the animation author:
/// - Check `clip_name(&task.phase)` in `rig.acts` first if package-authored clips exist.
/// - Fall back to procedural upper-body / head / arm poses on `local` + facial `weights`
///   so every custom VRM/GLB model works out of the box without authored clip files.
/// - Smoothly blend in/out using `task.elapsed_sec` and respect `rig.bones` lookup.
pub(crate) fn apply_pose(
    _rig: &Rig,
    _local: &mut [Trs],
    _weights: &mut [Vec<f32>],
    _task: &AgentTaskSnapshot,
    _time_sec: f32,
) {
    // Intentionally a no-op scaffold for the animation implementation pass.
}

/// Hook called from `App::update` right after `emotions::paint` to draw lightweight
/// diegetic HUD overlays anchored to `HeadAnchor` (e.g. "слушаю" badge, app-launch pill,
/// floating task cards, green checkmark on `Succeeded`, subtle error mark on `Failed`).
pub(crate) fn paint_overlay(
    _painter: &egui::Painter,
    _task: &AgentTaskSnapshot,
    _head: Option<HeadAnchor>,
    _time_sec: f64,
) {
    // Intentionally a no-op scaffold for the animation implementation pass.
}
