---
name: room-physics
description: Implement and review Rapier rigid bodies, release velocities, physical props and collision feedback in the OpenANImates room. Use with room-vr for XR input and PC regression checks.
---

# Room physics

Read docs/room-physics-plan.ru.md. Trace each prop through its original slot, owner, shader transform, hit test, simulation, regrab and reset. Avoid moving the same prop in the scripted room and the physics world simultaneously. Preserve scripted reservations and both hands. The two eyes and desktop mirror consume a shared pose, never advance time in draw calls.

Keep Rapier behind crates/room-physics. No room object IDs, input, sound, rendering, rig or chat dependencies in the simulation. Only src/vr/props imports room_physics. Pass numeric impacts to the frame coordinator, then route them to the rig and balance once. Run tools/check-room-boundaries.ps1 and cargo test --locked --profile room-dev -p room-physics.

Keep room coordinates in metres and convert between versions of glam explicitly. Inspect the locked Rapier API locally before upgrades. Use fixed ticks with a bounded backlog. Limit velocity spikes and use [CCD](https://rapier.rs/docs/user_guides/rust/rigid_body_ccd/) on fast dynamic props. Treat tracking discontinuities and focus loss as cancellation. For release estimate both linear and angular velocity from recent samples as in [XR grab interaction](https://docs.unity3d.com/ja/Packages/com.unity.xr.interaction.toolkit@2.0/api/UnityEngine.XR.Interaction.Toolkit.XRGrabInteractable.html). Separate the object centre from the render pivot.

Test a stationary release, different frame rates, a fast wall collision, settling, fresh pickup at the simulated location, handoff, lost tracking, reset and avatar contact. Check both cargo feature configurations and verify the desktop dependency tree excludes Rapier and OpenXR. Record actual headset observations separately.

Keep grip thresholds in src/vr/input.rs and pickup eligibility in the interaction layer. Validate cancellation separately from intentional release at the threshold. Reacquire a displaced prop at its simulated pose. Check the original spawn point cannot also grant ownership. Run tools/check-room-boundaries.ps1 after moving adapters.

## Grip and release regression checks

Capture the live rigid pose before removing the Rapier body or changing the authored slot. Preserve the hand-to-object transform through rotation, transfer and regrab. Keep menu and distance pickups separate. Use tracked_item for interaction, displayed for drawing while tracking is missing. Test the screen plane after any phone tilt change. Reset velocity without dropping the grip offset on skipped frames. Clear both on ownership loss.

Use consecutive predicted XR sample timestamps for throws. Accumulate recent displacement and shortest-path rotation over a time interval in tracking space. Account for the collider centre only once. Compare zero, slow and fast throws at 30, 60, 90 and 120 Hz, including a stationary release sample, a controller swap and a snap turn.

For baked room props keep the catalog, shader pose array, binding bounds, centre, selection bounds, collider and label consistent. Bind whole connected components once at load and preserve the original assembly tag. Verify the total vertex uniform budget. Run actual_glb_has_whole_props and verify no split triangles. Inspect both hands and the displaced object after regrab.

Separate player navigation boxes from physical supports. Model open containers with a bottom and walls. Keep water level, duck state and splash events in the room adapter. Only pass normalized immersion to room-physics. Test an empty and filled tub, retrieval, independent menu ducks and both hand sources. Gate thrown reactions on release velocity and first contact, never on a resting overlap.
