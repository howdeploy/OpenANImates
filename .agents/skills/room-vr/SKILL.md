---
name: room-vr
description: Develop and review OpenANImates game-room PCVR features, OpenXR hand and controller input, object interactions, seated poses, mirroring and optional Rust dependencies. Use when changing VR or shared room code affecting VR and desktop parity.
---

# OpenANImates room VR

## Boundaries

- Check the current worktree and local diff. Read docs/quest-room.ru.md and the actual object path from Object through available, actions, act, tick, Pose and render before editing it.
- Keep XR bindings and mutable VR state in src/vr/mod.rs and src/vr/. Gate shared call sites with cfg(all(windows, feature="vr")) and runtime activity. Preserve desktop mouse, keyboard, camera trajectories, scripted poses and studio.glb when XR is inactive. Keep shared hooks narrow and reuse object availability, reservations, placement sockets, sound and collision rules.
- Read raw tracking in metres before virtual locomotion. Transform head, joints, controller rays and props together. Apply avatar collision to the displayed pose without feeding correction into gestures. Cancel pending input on tracking loss or focus changes. Never confirm a menu or grab on controller disconnect.
- Drive VR seats with a tracking origin and exit location. Preserve head pitch and roll. Maintain a single owner per hand. Menus consume sticks before locomotion. Check both left and right hands.
- Preserve the desktop GL context and framebuffer state. Copy an eye for the mirror before releasing its swapchain image. Keep resource destruction on the owning context.

## Frame and ownership contracts

- Keep OpenXR session changes, missed presentations, focus loss and pose conversion in src/vr/frame.rs. A skipped presentation may retain the placed menu. Focus loss cancels input. Neither should replay an already held button.
- Route actions in src/vr/routing.rs. Keep vr_route read-only. Add a frame test for competing inputs before introducing an early return. A menu button plus Grip must not pick up a prop. Test controller-to-hand transitions and a reconnect with Grip held.
- Use vr_held in src/vr/ownership.rs as the read model for hand ownership. Add the corresponding move_held and release paths and extend the two-way transfer test for each new portable family. Keep script-owned items out of the throw path. Do not duplicate the inventory in physics.
- Build the UI in src/vr/overlay/mod.rs. Keep src/vr/overlay/eyes.rs free of room state, input and simulation. Project the same immutable Overlay twice, upload textures before the first eye and free them after the second. Test left, right, then left again.

## Tracking and failure paths

- Trace a frame from Runtime::begin through vr_sample, vr_dispatch, room simulation and stereo submission. Check the predicted time, reference space and unit conversion at each boundary. A tracked pose can be valid while the desktop window is unfocused. XR input availability and desktop keyboard focus are separate signals.
- Exercise three cases separately. A missed presentation drops input but retains a placed wheel. Focus loss cancels modal interaction. A failed begin must neutralize input before the rest of the same update, even if session teardown is deferred. Check the first held button on recovery and test release before reactivation.
- When motion stalls, inspect the requested stick delta, actual player displacement, avatar clearance, Floor::clear_guided and final gait. A test that feeds displacement directly into the gait skips player collision. Include the blocked first step and a door that prevents retreat.

## Libraries

- Inspect Cargo.toml, Cargo.lock and cargo tree before adding crates. Prefer existing abstractions. Keep new XR-only crates optional, Windows-scoped and activated explicitly by vr. Verify the selected version's upstream API, license, Rust compatibility, native build tools and transitive features. Avoid unrelated lockfile updates. Check that the desktop graph excludes openxr. Document new asset origins and licenses.
- Follow the upstream OpenXR specification and feature detection. Keep vendor extensions optional. For interaction references distinguish published behavior from implementation choices.

## Checks

From the repository root in the Windows build environment run

```powershell
cargo check --locked --profile room-dev --features room-dev --bin openanimates-desktop
cargo tree --locked --features room-dev -e normal | Select-String 'openxr'
cargo test --locked --profile room-dev --features room-dev --lib
cargo test --locked --profile room-dev --features room-dev,vr --lib
powershell -NoProfile -ExecutionPolicy Bypass -File tools/check-room-boundaries.ps1
cargo build --locked --profile room-dev --features room-dev,vr --bin openanimates --bin openanimates-desktop
rustfmt --edition 2021 --check src/vr/mod.rs
git diff --check
```

A filter such as `game::vr::` omits rig tests compiled under `ui::rig::wrist_ik`. Use the full library suite for acceptance. For real model tests follow [room-vr-review](../room-vr-review/SKILL.md). Check the exit code of each native command before using its output. The desktop dependency query should have no matches.

Add focused tests for gesture edges, loss, handedness, seated transitions and changed object limits. Run the affected desktop tests too. With a headset available verify F9, both hands, sticks, menu cancel, seated exit, recording mirror and return to desktop. Distinguish tests, runtime logs and actual headset observations in the report.

## References and acceptance

- Use [finger tracking](https://wiki.vrchat.com/wiki/Finger_Tracking), [settings](https://wiki.vrchat.com/wiki/Settings/en), [pickups](https://creators.vrchat.com/worlds/components/vrc_pickup/) and [stations](https://creators.vrchat.com/worlds/components/vrc_station/) as interaction references. Keep our input mappings, assets and code independent. Push-to-talk is local behavior.
- Keep docs/vr-audit.ru.md synchronized with Object and Action. For each new item document its input, ownership, tracking loss, release or fallback, then verify both controllers and bare hands.
- Test height with floor and local origins, recenter twice, sit, stand and toggle F9. Apply offsets to all poses once. Check snap hysteresis, smooth turn at different frame rates, and vignette fade after blocked motion. Ensure UI navigation does not rotate the player.
## Physical interaction with the companion

Use [PLANCK](https://www.nexusmods.com/skyrimspecialedition/mods/66025) for the idea of restoring a character toward the animation, and [physical animation drives](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Engine/PhysicsEngine/FPhysicalAnimationData?application_version=5.5) for distinctions between position, velocity and force limits. This room uses damped IK with bounded angular corrections. Do not assume a rigid body engine, free falls or per-triangle collision.

Read actual posed bone transforms after correction. Use the same geometry for hand collision and selection. Cache the selected point in bone space and the hand offset in metres on grab. Preserve animation scale and segment lengths. Recompute the target in model space every frame. Release ownership on loss, modal UI or unreachable targets. A hand that grabs the companion cannot also operate a prop. Test the final rendered pose including room placement, two simultaneous grips, and models lacking optional joints.

Keep WGL calls and context restoration in src/vr/runtime/graphics.rs, action bindings and haptics in runtime/actions.rs, and per-eye swapchains in runtime/eye.rs. Preserve frame order in runtime.rs. Test early returns after acquiring resources and verify restoration on a live runtime when available. Use src/vr/input.rs for grip state and room-interactions for shared geometry.

## Frame timing and panels

- Start XR in src/vr/frame.rs before borrowing the avatar for rendering. Locate views, controllers and joints at the predicted display time. Process each sample once. Finish settings before the same frame's stereo submission. Avoid staging stale cursor or click events across frames.
- Keep shared settings widgets in App::settings_ui. Use the XR context, Canvas::compose and Navigation from src/vr/ui.rs for panel presentation. The desktop context must never receive synthetic XR pointer events.
- Use src/vr/pointer.rs for dual-controller and optical selection. Preserve the active pointer during a press, tolerate small angular drift, allow deliberate dragging and cancel on tracking loss.
- Verify a real sidebar tab in a scroll area, hover from the other hand, both controller triggers, loss and drag. Check panel-local pixels round trip through the rendered transform at several scales. Verify both eyes use the same draw data.

Use src/vr/audio_route.rs for playback device policy. Scope changes to the OpenXR session, leave OS defaults and capture devices alone, and preserve the music decoder across F9. Mirror mixed samples without advancing the source twice or feeding echo cancellation twice. Exercise different rates, identical endpoints, missing devices and restoration. Check external TV players separately. A silent stream test verifies device access only.

For OpenXR frame time, rendering performance and GPU profiling, apply [room-vr-performance](../room-vr-performance/SKILL.md).
