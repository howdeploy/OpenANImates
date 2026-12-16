---
name: room-companion
description: Design and verify companion posture, physical responses, gaze and short-lived AI observations in OpenANImates, including compatibility between desktop and OpenXR.
---

# Companion interaction

Read docs/companion-plan.ru.md. Treat a simulation step, semantic observation, motor response and rendered pose as separate stages. Keep engine types private to room-physics. A contact emits numerical data. Translate item and bone identifiers at the room boundary. Never update motion once per eye.

## Movement and autonomy

Respect ownership of the root. Reject movement when there is a scripted owner, seated pose, lost tracking or modal UI. Test both sides against Floor::clear and the live sliding doors. Walk using the existing stride and stance, keep feet on the floor, avoid accumulating displacement from the same corrected pose.

## Reactions and observations

For AI, use a small vocabulary of physical observations, no raw controller paths or user-provided prompt fragments. Distinguish current contact from a past event, deduplicate a sustained hold and expire stale observations. No extra inference per collision. Keep speech and keyboard submission on the same path.

For acceptance follow [room-vr-review](../room-vr-review/SKILL.md) and run room-physics independently. Verify the default dependency graph lacks OpenXR and Rapier. Separate headset observations from simulated input.

Add semantic actions in companion/events.rs with explicit priority and a static summary. Build observations in desktop or VR adapters. Use controlled timestamps to test priority, attention expiry and conversation expiry separately. Reject non-finite world positions and keep positions local to gaze. Test that an impact survives lower-priority contact in the same attention interval.

## Contact stability

Keep a sustained push anchored in bone coordinates. Derive compression from tracked travel, never from a second correction of the rendered hand. Treat pulling and pushing separately. Bound spinal reach without clipping the balance signal. Test a rapid sweep, free retreat, sustained palm pressure and an actual grip. Run vr_local_sustained_pressure on at least two local humanoids. Report missing contacts and worst stationary-frame displacement separately from headset observations.

For secondary contact motion run vr_local_soft_pose, vr_local_soft_contact and vr_local_sustained_pressure. Keep offsets out of the humanoid chain and balance feedback. Apply each secondary offset once after authored VRM simulation. Use equivalent radial weights for CPU vertices, GPU vertices and collision samples. Verify damping with fixed input at multiple frame rates.

Keep secondary collisions generic. Share corrected joint positions between controllers and optical tracking. Use contact_probes for both hand separation and surface picking. Keep the broader probes for gestures, hair and cloth. When tuning gaps, check the hand radius and mesh padding separately. Verify a swept fingertip, free retreat, sustained pressure and re-grab. Spring chains use unscaled rig coordinates and mesh cloth uses scaled model space. Project hand contacts before body collisions and keep pins, lengths, authored limits, and scripted controls. Never apply the local chest response twice. Test vr_local_secondary_contacts and compare with a no-contact run. Verify zero-tick frames, lost tracking, and that rigid geometry remains rigid.

## Simultaneous gestures

Keep gesture recognition in game/companion/gestures.rs. Adapters supply confirmed contacts, tracked motion, local normals and time. Reject jumps and stationary jitter, never combine different hands into one path. Consume a pending response once after room evaluation. Use existing expression channels and check shader fallbacks separately. Test the detector, input adapter, reaction decay and actual morph weights on multiple models.

Check eligibility per hand in src/vr/gestures.rs. Tune gesture clearance independently from collision geometry. Use head-local axes for the forehead. Check entry and exit with controller and optical samples, a tilted head and negative cases at eye level and behind the head. Holding a wrist with one hand must allow crown contact with the other. Exercise vr_response through expression application. Keep vr_pauses_autonomy separate from vr_guiding. The former stops planning and independent walking from first contact through a short release interval. Manual guidance remains available. Check an existing route, a stationary palm, re-gripping and loss of tracking.

## Leading and posture

- In src/vr/companion.rs select an unclaimed hand along the posed forearm, checking occlusion at the candidate. Keep the tracked grip independent of displayed palm correction. Test both arms near wrist and elbow, the farther hand, menu cancellation and release.
- In pair.rs track the midpoint and signed rotation of the grip line. Rebase when grips meet or one releases. Test opposite pulls, a turn around the player, head rotation alone and a blocked first backward step. Check 45, 72, 90 and 120 Hz, maximum walking speed and a delayed first step.
- In balance.rs use the room gait and pivot for standing turns. Keep separate arm loads for arm_response.rs before combining forces for locomotion. Seated turns retain pelvis and foot transforms. Validate opposite directions and return to neutral.
- Check low arms in idle_arms.rs before contact IK and the free arm after guidance IK. Measure both sides with each hand held. Distance from palm to thigh bone is a proxy. Inspect finger and garment intersections separately.
- For contact amplitude changes, compare equal input on both rigs. Distinguish authored springs, contact displacement, measured skin displacement and palm jitter. Preserve the stationary-pressure threshold and test release rebound independently. Keep changes local to the intended region.

## Registering local reactions

Use Interaction and LISTENERS in src/vr/reactions.rs. Emit from the simulation after validating input ownership. Keep listeners independent of per-eye drawing and the single observation chosen for Senses. Use HeadStroke.started for one-shot behavior and continuous samples for animation. TailGrab is a grip edge with a cooldown. Avoid network calls, speech synthesis or blocking work in frame handlers.

Cache accessory topology at import and use posed segments for selection. Verify a model with and without that accessory, exclude hair aliases, check seated root ownership and ensure cleanup on session loss. Test vr_local_tail_grip, vr_local_tail_and_pout and the stereo projection of the expression mark.

## VR gesture transitions

Keep motion loading in gesture_library, playback timing in transition, and pose retargeting in gesture_pose before contact IK. Sample the live base pose during fades. Do not retain the last rendered pose or feed corrected wrists into gesture detection. A repeated stroke must not restart a release. Let navigation own root motion and feet. Advance the clock once per simulation tick, never once per eye.

For Mixamo FBX inspect all takes. The first can be a static Take 001. Bake the mixamo.com track with tools/mixamo_gesture.py, keep user assets local, and verify cross-body reach and interruption with vr_local_angry_return. Test without a gesture file as well. For gaze or visits test individual eyelids in the posed head frame, seated route cancellation, both elbow and chin distances, and planted feet on two different rigs.

For autonomous seated loops, list only currently actionable seats in the apartment snapshot and revalidate the approach when accepting a command. Keep bed rest separate from sitting on the edge. Reuse furniture support through the approach, weight transfer and rise. Preserve ankle targets for Idle. Run voluntary_seats_reverse_to_aisle and vr_local_idle_seat_and_dance, and check the log for actual clip loads on machines with the optional library.

Keep optional Mixamo poses distinct from furniture interactions. Use one random decision per arrival and suppress rolls on retries or while a task owns the route. For a held decorative prop reuse the mesh index range with independent uniforms. Restore all player uniforms before the next draw. Never sample real display data in the companion prop shader. Check the thumb in screen-local coordinates with vr_local_texting_and_static_poses, then compare the HMD and mirror. Measure the support plane in world space after retargeting any wall pose.

Keep shared Windows room activities and pose sampling in src/desktop/game/leisure. Reserve src/vr/performance.rs for VR overlays. Exercise local_desktop_leisure_without_openxr without the vr feature and run test-vrm.ps1 with VR. Derive gratitude from the completed agent reply only. Keep the blush envelope independent of arm availability. For imported horizontal poses remove furniture orientation from the authored hip rotation before blending. Resolve gaze in support-local metres. Stop sampling the target when the player leaves the room. Test both sides of the doorway and a complete rise.

Select a seated variant once per invitation. Mirror the canonical pose with paired left and right bone names and sagittal quaternion reflection. Verify positive gaze alignment on both ends and centre of the sofa with vr_local_beside_both_sides. Never reroll when the headset moves.

Inspect FBX takes, rest pose and root travel before baking. A posed skeleton without bind matrices needs geometric retargeting. Use tools/meditation_gesture.py for the Meditate take and keep its output in the local gestures directory. Verify hip drop, knee separation and ankle position on both VRMs. Sample one idle choice per arrival, clear space against the navigation floor, and release on player contact. Keep floor sitting separate from standing foot IK.

## Mixing gestures with supported poses

Compose imported local rotations in src/desktop/rig/mixer.rs after the current support pose and before wrist IK. Pick Full for authored body poses, Upper for free gestures and SupportedUpper for gestures on a reclined base. Keep root translation and yaw with the support or locomotion. A reaction requiring a standing pivot needs a separate start condition when seated. Fade it out when the support changes or a stroke interrupts it. Verify vr_local_duck_bath_remix on two humanoids with the local Angry clip. Check both palms, hips, knees, feet and the anger mark independently.

## Sustained head strokes

Read docs/affection-response.ru.md when changing stroke duration or reach. Check existing touch_pose::Response and hands::hold_kettle before adding a solver. Count confirmed detector activity once per simulation tick across both hands. Never derive travel from the arm IK output. Apply bounded head rotation once after support clips and before physical wrist goals. Verify release, tracking loss, occupied limbs, bath, meditation and pillow support.

For mouse strokes in a supported room pose, keep the support clip through both Head reach and its release interpolation. Apply the angular touch response once after the mixer. Check desktop_stroke_keeps_bed_pose with a clean profile and imported clips. Do not treat limb IK, scripts or an active XR session as mouse input. Verify the twelve built-in roles without LOCALAPPDATA before relying on a local animation library.
