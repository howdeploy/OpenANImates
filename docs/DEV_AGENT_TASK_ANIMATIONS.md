# Dev Branch Handoff: Linux App Launcher & Agent Task Animations

Branch: `dev` (local-only, branched from `main` at `fb40267`)
Worktree: `/home/kosya/vibecoding/OpenANImates-dev`

This branch prepares the runtime plumbing and clean extension hooks for:
1. Reliable Linux application launching by the assistant (`desktop_launcher`), including automatic `.desktop` discovery, detached session spawning (`setsid`), early-exit verification, and lifecycle events.
2. State-driven avatar animations and diegetic HUD overlays reacting to assistant task phases (inspired by Astra's per-mode/per-task animations: listening, thinking/chat, launching apps, running tools, coding, completion checkmark, failure).

The actual pose math, clip authoring, and HUD drawing are intentionally left as clean no-op stubs in `src/desktop/task_anim.rs` for the animation agent to implement.

---

## 1. Architecture & Data Flow

```text
DSH / MCP tool call (desktop_launcher / desktop_request)
        │
        ▼
src/dsh/desktop.rs  &  src/memory/mcp.rs
        │  publishes AgentTaskPhase transitions
        ▼
crate::agent_task::hub()   (src/agent_task.rs)
        │  snapshot() read once per frame
        ├──► src/desktop/rig.rs  ──► task_anim::apply_pose(...)
        └──► src/desktop/app.rs  ──► task_anim::paint_overlay(...) + needs_repaint(...)
```

### Key Files
- `src/agent_task.rs`:
  - `TaskMode`: `Chat | Task | Code`
  - `AgentTaskPhase`: `Idle`, `Listening { transcript }`, `Thinking { mode }`, `LaunchingApp { app_id, app_name }`, `RunningTool { tool, label }`, `Succeeded { label }`, `Failed { label, reason }`
  - `AgentTaskSnapshot { phase, elapsed_sec, generation }`
  - `AgentTaskHub` + `hub()` singleton with automatic `TRANSIENT_TTL` (`2.8s`) expiry of `Succeeded` / `Failed` back to `Idle`.
- `src/dsh/desktop.rs`:
  - `desktop_launcher` actions: `list`, `discover`, `launch`, `set`, `remove`.
  - Scans Linux `.desktop` directories (`/usr/share/applications`, `/usr/local/share/applications`, `~/.local/share/applications`, `/var/lib/flatpak/exports/share/applications`, `~/.local/share/flatpak/exports/share/applications`).
  - `launch` checks `desktop-apps.json` first, then falls back to discovered `.desktop` entries (auto-resolving unambiguous matches or returning candidate matches when ambiguous).
  - Spawns apps detached (`libc::setsid()` via `pre_exec`), strips `OPENANIMATES_*`, `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`, and `ANTIGRAVITY_*`, and checks `try_wait()` after `120 ms` to catch immediate startup crashes (`status: "exited_early"`).
  - Emits `hub().begin_app_launch(...)` and `hub().finish_app_launch(...)` around every launch attempt.
- `src/memory/mcp.rs`:
  - Exposes updated `desktop_launcher` instructions (`discover` + `launch`) in the system prompt.
  - Emits `hub().begin_tool(...)` / `hub().finish_tool(...)` for `desktop_request` (slash-command agent bridge).
- `src/desktop/task_anim.rs` (wired as `pub(super) mod task_anim;` in `src/desktop/rig.rs`):
  - `CLIP_LISTEN`, `CLIP_THINK`, `CLIP_LAUNCH_APP`, `CLIP_WORK`, `CLIP_CODE`, `CLIP_DONE`, `CLIP_FAIL`
  - `apply_pose(rig, local, weights, task, time_sec)` — called in `Rig::evaluate_inner` right before `Act::apply` when `state.activity() == Activity::Idle` and no `act`/`knock` is active.
  - `paint_overlay(painter, task, head, time_sec)` — called in `App::update` right after `emotions::paint`.
  - `needs_repaint(task)` — keeps the UI repainting at ~60 Hz while a task phase is active.

---

## 2. Guidelines for Implementing Animations

1. **Priority order (do not break existing interactions):**
   - `Activity::Dance`, `Activity::Lift(_)`, active `grab`, explicit `Rig::act` clips, and `knock` already take precedence in `rig.rs`. Keep `task_anim::apply_pose` scoped to `Activity::Idle` when `act.is_none()` and `self.knock_time.is_none()`.
   - Preserve `speech_mouth_open` lip-sync and `head_impact` recoil.
2. **Procedural fallback first, optional clips second:**
   - Check `clip_name(&task.phase)` in `rig.acts` so packages with authored `clips/task_*.json` can override any state.
   - Always provide procedural humanoid bone poses (`rig.bones`: `head`, `neck`, `spine`, `chest`, `leftUpperArm`, `leftLowerArm`, `rightUpperArm`, `rightLowerArm`, `leftHand`, `rightHand`) + VRM expression weights so arbitrary custom VRM/GLB models animate cleanly out of the box.
3. **Recommended state vocabulary:**
   - `LaunchingApp { app_name }`: quick attentive head tilt + purposeful hand gesture (e.g. tap/flick in the air) + floating compact pill `"Открываю <app_name>..."`.
   - `Succeeded { label }`: brief celebratory pose / nod + crisp green checkmark `✓` above `HeadAnchor` (auto-expires after `TRANSIENT_TTL`).
   - `Failed { label, reason }`: puzzled head tilt / shrug + subtle warning/question indicator above `HeadAnchor`.
   - `Listening { transcript }`: calm attentive lean + `"слушаю"` wave pill that updates with `transcript`.
   - `Thinking { mode }` / `RunningTool { label }`: subtle thinking hand-to-chin or typing/card-swiping gesture + lightweight floating translucent card(s) anchored near the upper body/head.
4. **Hooking voice/chat states (optional next step):**
   - `desktop_launcher` and `desktop_request` already feed `crate::agent_task::hub()`.
   - When ready, wire `Speech` (`DuplexState::Listening` / `Capturing` -> `AgentTaskPhase::Listening`) and DSH turn start/end (`AgentTaskPhase::Thinking`) in `src/desktop/app.rs` so the full voice + chat + tool loop drives `task_anim`.

---

## 3. Suggested Verification (for the next agent / user)

- `cargo check` / `cargo test` in `/home/kosya/vibecoding/OpenANImates-dev`.
- Test `desktop_launcher` with `action="discover"` (e.g. query `"firefox"`, `"discord"`, `"blender"`, `"telegram"`) and `action="launch"` on a real Linux session (Wayland & X11).
- Verify state transitions: `Idle -> LaunchingApp -> Succeeded/Failed -> Idle` trigger smooth pose blends and overlays without interfering with `Dance`, `Lift`, or hand/head grabs.
