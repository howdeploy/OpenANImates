# Dev Branch Handoff: Linux App Launcher & Agent Task Animations

Branch: `dev` (local-only, branched from `main` at `fb40267`)
Worktree: `<dev-worktree>`

This branch prepares the runtime plumbing and clean extension hooks for:
1. Reliable Linux application launching by the assistant (`desktop_launcher`), including automatic `.desktop` discovery, detached session spawning (`setsid`), early-exit verification, and lifecycle events.
2. State-driven avatar animations and diegetic HUD overlays reacting to assistant task phases (inspired by Astra's per-mode/per-task animations: listening, thinking/chat, launching apps, running tools, coding, completion checkmark, failure).

Each launch selects a high single tap or a lower double tap on either side. The eyes lead the neck and torso. The shoulder starts the reach, the elbow arcs through it, and fingertip IK completes contact. The double tap has a shallow recoil. The final contact timestamp also starts the window reveal. The native gesture and the browser preview share the 2.68-second timeline in `src/desktop/open_window.json`. Starting another launch changes the variant. Scrubbing or resuming preserves it.

Run `python tools/open_window/serve.py --model <path/to/model.glb> --three <path/to/three>` (optionally `--second-model <path/to/second.glb>`) from the repo root and open <http://127.0.0.1:8731/>. Click **Открыть окно** to replay the launch event, drag the timeline to inspect the skeleton or drag the model to orbit. The browser button simulates the event locally. On desktop the launcher publishes it when starting the application.

---

Successful desktop memory operations (direct commands and MCP) trigger a 4.8-second notebook gesture. The cover clears the posed left fingers, the open right hand follows directly above the pen cap, and a floating pen writes along the same page-space path that reveals the ink. Consecutive memory calls share the in-progress gesture. The local preview's **Записная книжка** button plays it without accessing memory.

**Спиной** and **Рассмотреть экран** share a 1.95-second half-turn. Each turn away from the front chooses a direction, a small change in stance width and a slight torso tilt. The head leads and the weight transfers from one forefoot to the other as the hips turn. Reversing the motion retraces the same foot placements and tilt. An offset pivot gives the hips real lateral travel. Both players read the foot travel, swivel, heel roll, weight-transfer windows and screen gaze targets from `backTurn` in `src/desktop/open_window.json`. Each rig supplies its own foot geometry. The desktop screen request keeps the gaze active until a reply, cancellation or capture failure and returns to the selected pose. The preview shows one gaze cycle.

During the turn and the back-facing hold, the desktop blends the live OpenANI-1 body pose into pitch and roll on the spine, chest and upper chest. This layer contributes 40% of the incoming tilt, capped at 2° per joint. It runs after foot placement and preserves the authored neck orientation. The preview uses a recorded OpenANI-1 idle loop with the same gain and angle limit.

The initial entrance of a rigged avatar uses the 2.6-second pirouette in `welcome`. Selecting another avatar uses the 2.68-second `avatarChange` timeline. The outgoing avatar turns its torso 18° as it drops into a planted squat over 0.46 s. After 0.03 s at the bottom, it rises over 0.60 s, unwinds and lifts both hands. The hip travel follows the normalized pelvis curves from `Crouch_Enter` and `Crouch_Exit`. [Quaternius Universal Animation Library](https://quaternius.com/packs/universalanimationlibrary.html)

The opaque rectangle starts rising with the hands at 0.49 s. Its top edge follows the mean screen height of the posed wrists through the middle of the lift and covers the entire silhouette at the apex (1.14 s). Models without hand anchors use the arm lift curve. Both players widen the padded silhouette bounds by 18% on each side. The desktop holds the rectangle while loading the selection. Its lower edge then travels upward to reveal the incoming avatar, or the original avatar if loading failed. The **Смена модели** preview alternates between `--model` and `--second-model` using the same timing. Wardrobe changes keep their finger snap.

## 1. Architecture & Data Flow

```text
DSH / MCP tool call (desktop_launcher / desktop_request)
        │
        ▼
src/dsh/desktop.rs  &  src/memory/mcp.rs
        │  publishes AgentTaskPhase transitions
        ▼
crate::agent_task::hub()   (src/agent_task.rs)
        │  snapshot()
        ├──► src/desktop/rig.rs  ──► task_anim::apply_pose(...)
        └──► src/desktop/app.rs  ──► task_anim::paint_overlay(...) + needs_repaint(...)
```

### Key Files
- `src/agent_task.rs`:
  - `TaskMode`: `Chat | Task | Code`
  - `AgentTaskPhase`: `Idle`, `Listening { transcript }`, `Thinking { mode }`, `LaunchingApp { app_id, app_name }`, `RunningTool { tool, label }`, `Succeeded { label }`, `Failed { label, reason }`
  - `AgentTaskSnapshot { phase, elapsed_sec, launch_elapsed_sec, generation }` keeps the gesture clock across successful startup and cancels it on failure.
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
  - `apply_pose(rig, local, world, weights, time, variant)` uses the authored launch clip when available or drives the look, torso turn, arm reach and finger tap during idle.
  - `paint_overlay(painter, cue, point, metre)` paints the tap target and window using the contact point from the same evaluated pose.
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

- `cargo check` / `cargo test` in the `dev` worktree.
- Test `desktop_launcher` with `action="discover"` (e.g. query `"firefox"`, `"discord"`, `"blender"`, `"telegram"`) and `action="launch"` on a real Linux session (Wayland & X11).
- Verify state transitions: `Idle -> LaunchingApp -> Succeeded/Failed -> Idle` trigger smooth pose blends and overlays without interfering with `Dance`, `Lift`, or hand/head grabs.
