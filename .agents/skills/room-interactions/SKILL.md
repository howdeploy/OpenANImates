---
name: room-interactions
description: Use when adding or reviewing room objects, seats, grip gestures, radial menus or touch panels shared across desktop and VR in OpenANImates.
---

# Room interactions

Trace one action from discovery through release before changing it. Shared room files are relative to src/desktop/game. VR paths start at the repository root. Use the relevant recipe and include a negative test that reproduces a stale choice or a lost input source.

## Object

1. Locate the Object, Action, authored pose and owner. For shared portable items extend portable.rs. Check reservations, held state and service state there. Leave desktop reach and animation in the desktop caller.
2. Follow src/vr/targeting.rs for menu choices and src/vr/pickups.rs for direct pickup. Recheck availability when committing. Query the simulated transform after displacement. Preserve unrelated actions when both hands are occupied.
3. Exercise desktop pickup, each VR hand, a blocked or reserved object, second-hand handoff, release and reacquisition away from home. If the item can be thrown use room-physics.

## Input and display

- Interpret grip edges in src/vr/input.rs. Test below, exactly at and above both thresholds plus controller-to-optical transitions. Verify losing a pose cannot commit a gesture or launch an object.
- For wheels use radial.rs and src/vr/menu.rs. Project the same rendered sector into stick, ray and finger input. Check dead centre, outer margin, adjacent sectors and a non-default scale.
- For a panel define pixel extent and metres per pixel once. Compare ray and fingertip coordinates against an independently known point on the visible surface. For phones exercise portrait and landscape with both hands. Check that closing the panel releases input.

## Seat

Define room-space anchors in seating.rs. Distinguish hips from eyes. Follow desktop interpolation separately from src/vr/station.rs tracking. Check sitting, leaning, standing, re-entry and switched seats. Test both dining chairs and the reclining sofa.

## Verification from the repository root

```powershell
cargo test --locked --profile room-dev --features room-dev --lib
cargo test --locked --profile room-dev --features room-dev,vr --lib
powershell -NoProfile -ExecutionPolicy Bypass -File tools/check-room-boundaries.ps1
```

On Windows confirm that the VR run lists VR-specific tests. Record which cases were simulated, used a real avatar fixture or ran in the headset in docs/vr-audit.ru.md.

## Quest regression checks

- Compare a held item's rendered centre in hand space with the throw sample on both hands under wrist rotation. Use palm-space axes from src/vr/hands.rs. For phone pitch, verify display, ray, touch and release together and preserve the optical pose.
- Check only left Y opens settings from the controllers. B goes back without opening settings. Test actual egui button activation from both controllers with trigger jitter, another hovering ray, and a short press. Cancel on tracking loss and check slider drag separately. Exercise a real egui ScrollArea with nonzero width and overflowing content. Assert offsets after scrolling both directions without a ray. Verify focused navigation separately from scrolling, confirmation and camera turns.
- Calibrate twice with the same headset pose. Confirm the second pass does not accumulate offsets. Change companion size at the avatar transform before support placement and verify contacts, including default desktop scale.

When changing eye height, verify the saved target actually moves the world-space headset, both controller grips and the settings panel. Cover STAGE and LOCAL, an old profile with a target and zero offset, inactive tracking, seated deferral, physical crouching and repeated calibration. Reset throw velocity samples across height jumps.

## TV screen and Windows application sharing

Use the occluded world hit before screen_pixel. Keep the screen separate from the bezel and modal panels. Invert the same letterbox dimensions as cast::fit. On owner change, release, cancellation, F9 or teardown, never send a click to a different process. Use a disposable offline Chromium window for tests, never a user's desktop or tabs. Test chromium_background_click, capture_synthetic_window_and_stop, chromium_audio_routes and vr_local_output serially. Check restoration before closing the test process. Window audio is per application and may include other tabs. Never replace a failed process capture with global desktop capture.
