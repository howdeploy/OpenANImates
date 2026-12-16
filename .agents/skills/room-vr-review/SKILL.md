---
name: room-vr-review
description: Audit OpenANImates room interaction coverage, Quest controller and optical gestures, OpenXR tracking loss, avatar wrist IK, menu routing and desktop regressions. Use before releasing or testing changes to the game room.
---

# Room interaction review

Read AGENTS.md, the room-vr skill and docs/vr-audit.ru.md. Work in the checkout containing the current VR changes. Confirm the branch, diff and running binary path before testing.

1. Enumerate Object and Action in src/desktop/game/mod.rs. Trace targeting, available actions, reservations, input, state transition, animated pose and renderer for each. Check the real geometry and positions against hit tests. Record missing or menu-only routes in the audit matrix.
2. Test each portable object in each hand. Check simultaneous grabs, transfer, release outside a slot, height reach, wall occlusion and occupant conflicts. For a hand that loses tracking, distinguish visual pose retention from actionable input. Reconnect while squeezing, then release and grab again. Verify F9 and session loss with both hands full.
3. Check that the gesture opening a panel cannot activate the first button. Test both sticks, finger pads and controller rays. Try to walk away, dismiss, reopen and move the window. Verify cancellation of voice on input loss without sending a real message.
4. Test head, torso and wrist contact with differently sized rigs. Compare both wrist end positions with targets in the same coordinate system. Check a seated exit, a second calibration, and that hand corrections do not alter the gesture source.
5. Run the room-vr checks. For avatar changes run [test-vrm.ps1](scripts/test-vrm.ps1) from the worktree in PowerShell with two different local humanoid rigs. Keep private models outside the repository. Pass explicit paths or use OPENANIMATES_TEST_AVATAR for a single model.

```powershell
$models = (Get-ChildItem -LiteralPath "$env:LOCALAPPDATA/OpenANImates/characters" -Filter '*.vrm' -File).FullName
& ./.agents/skills/room-vr-review/scripts/test-vrm.ps1 -Avatar $models
```

The runner selects ignored tests marked with OPENANIMATES_TEST_AVATAR in src/vr. Keep that marker immediately before the test function. It uses Cargo's current artifact and checks each name before running. Report counts for each model and retain failing test names. A broad vr_local_ filter also selects an audio device test.

Run the runtime probe separately when checking the headset.

```powershell
cargo test --locked --profile room-dev --features room-dev,vr --lib game::vr::tests::probe_runtime -- --ignored --nocapture
```

Record observed runtime, session state, skipped cases and failing test names. A successful runtime probe does not establish a focused session. A loaded mesh does not establish contact. For headset acceptance require observed control response, stereo rendering and the mirror. Record unavailable physical verification separately.

Check actual capture before testing IK alone. The visible palm can move over 20 cm from the wrist while a finger touches its collision surface. Use tracked input to resolve intent, reject occluded anchors and verify both rendered wrist positions after applying room scale and rotation. Test release and contact with a missing torso anchor.

For offline speech, point OPENANIMATES_TEST_SPEECH at a synthetic Russian PCM16 WAV saying «Проверка голоса» and OPENANIMATES_VR_GIGASTT at the installed CLI. Run `cargo test --locked --profile room-dev --features room-dev,vr --lib vr_offline_speech_roundtrip -- --ignored --nocapture`. Verify that a second press during recognition requires a fresh release and that lost tracking cancels capture. Keep speech text out of diagnostic logs.

For handheld displays, verify input and shader UV coordinates on both sides after a handoff. Confirm that the held display receives updates without entering desktop mouse mode. Test the launcher separately from external clients. Never auto-approve a terminal connection. Clip text and textured triangles to the egui panel rectangle before stereo projection. Verify that partially visible controls keep their UV coordinates.
For body contact, run the ignored vr_local_body_motion test with OPENANIMATES_TEST_AVATAR. Verify the direction of the resulting skin movement on both sides, the fallback when the neck is missing, independent release of both hands and the difference between pressing and gripping. In the headset test pushing with an open palm, pulling a forearm or shoulder, a seated companion, and releasing into idle. Record which tests exercised a synthetic hand, a real rig or live OpenXR.

For each action compare what the UI offers with what the commit path accepts. Change ownership between opening and confirming the menu. Check both hands occupied, a closed drawer and a displaced prop. Compare scaled wheel sectors and phone orientation against touch and ray hits. Use room-interactions for the regression matrix.

For object wheels, check that the world transform survives head translation, yaw, controller movement and submenu navigation. Check that closing and reopening picks a new location. For headset-only hand artifacts compare the same motion with opaque and translucent controller hands, then inspect five seconds of focused OpenXR timing. Keep mirror observations distinct from headset output. App submission timing cannot measure compositor or streaming artifacts.
