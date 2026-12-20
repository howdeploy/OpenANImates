# OpenXR session bring-up on Windows

This stage exercises headset discovery, session lifetime and stereo presentation.
The headset draws the same apartment and companion as the desktop. The
desktop camera and controls remain independent. The headset shows tracked hands in the apartment by default. The optional
calibration grid visualizes controller input. Object interaction, gesture
commands and in-headset menus are outside this stage.

## Build and run

Use the Windows MSVC toolchain with CMake on PATH for the static OpenXR loader.
The runtime is supplied by the user's PC VR software. The ordinary desktop build
does not depend on OpenXR.

```powershell
cargo run --locked --profile room-dev --features vr --bin openanimates-desktop
```

Enter the apartment and press F9 once. Check stderr for OpenXR session state
changes. Press F9 again to request exit. To attempt startup automatically on
entering the room, set `OPENANIMATES_VR=1` for the process. A failed attempt
leaves desktop controls available. Press F9 to retry after connecting a headset.

In this Windows build, F9 is reserved for XR inside the apartment. The existing
voice shortcut remains available outside the apartment and in normal desktop
builds. Right Alt still follows the voice settings.

## Apartment rendering

After F9, check stderr for `OpenXR: first stereo projection submitted`. This
indicates that the runtime accepted a frame with both eyes. The earlier
session-running notice can also follow an empty frame.

Look forward when starting XR. The first available apartment snapshot fixes
the player's horizontal position and yaw. The first usable pair of views
aligns the tracking space to that starting point. Desktop camera motion
does not drag the headset around. Press F9 to stop, move the player on the
desktop, then start again to choose a different location.

The desktop runs the simulation once. Its renderer publishes immutable CPU
snapshots to a single replaceable slot. The worker takes one snapshot per
pair, reusing the last one if necessary. It uses fresh OpenXR views for each
rendered pair. Meshes, shaders, avatar buffers and textures have separate
GL instances on the worker. Per-eye framebuffers use separate depth buffers.
Both eyes share room uploads and the shadow atlas within a pair. The desktop
keeps its own camera visibility rules. The headset considers all room wings
so that turning away from the monitor view does not hide the scene.

The VR feature retains decoded avatar textures and skin data in CPU memory
for session restarts. GPU memory use increases while the worker is active.
The worker uses compiled room assets even with the room-dev feature.
Desktop live asset reloads require rebuilding to appear in the headset.
The PC HUD, desktop player body and hands are excluded. Configured avatar
masks are rendered as solid bars projected separately for each eye.

## Apartment locomotion

- Center both sticks after entering VR. Walk with the left stick in the
  horizontal direction of your gaze, up to 1.6 m/s. Diagonal input has the
  same speed limit. Walking pauses within ten degrees of straight up or down and while
  upside down. Turning and physical head tracking remain active.
- Deflect the right stick horizontally to turn 30 degrees. Return it to
  center before turning again. To use continuous turning up to 90 degrees
  per second, set `$env:OPENANIMATES_XR_TURN = "smooth"` in PowerShell
  before launching. Use `"snap"` to restore the default.
- The worker moves both eyes and hands together. Virtual steps slide along
  obstacles using the current apartment snapshot. Physical head motion
  remains unrestricted. If a lean wedges the headset between obstacles,
  steer back toward your last clear position. The stick can retrace the
  overlap without entering a new obstacle. If that path is blocked, recenter.
  Doors can still be opened from the desktop.
- When the runtime recenters, the worker waits for tracking and tries the
  last clear position. If blocked, it uses the start position if clear.
  If both are occupied, it retains the last known clear location and allows
  steps that reduce overlap. Restart XR with F9 to reset to the desktop.
- In the headset, try a turn after a small physical step. Verify the scene
  rotates around your head and both hands stay aligned. Walk diagonally
  into a wall, then try a door before and after opening it on the desktop.
  Hold a stick while opening and closing the system overlay. Movement must
  wait for neutral. Check the same behavior after controller reconnection.
  Optical hands and the diagnostic grid do not drive locomotion.

## Apartment hands

Leave `OPENANIMATES_XR_GRID` and `OPENANIMATES_XR_COLORS` unset. Start VR
with F9 or `OPENANIMATES_VR=1`. The headset uses two [WebXR hand meshes](../src/vr/assets/README.md)
with 25 joints each. Both eyes share a single pose sampled for the predicted
display time. The hands use the room depth buffer before water and mist.

- With controllers, check that the solid hands follow grip position and aim
  direction. Trigger curls the index finger, squeeze curls the other three,
  and a face button or stick click bends the thumb.
- On Touch controllers, rest the thumb on the thumb rest, stick, X/Y or A/B
  without pressing. Verify that the thumb changes pose. Rest the index on
  the trigger, then pull it. Contact alone must never click or vibrate.
  Move from A to B or X to Y and back to the thumb rest. The two thumb
  hinges should bend further on press. Overlapping contacts switch to the
  new surface after 16 ms. Gaps shorter than 40 ms retain the last surface.
  With `XR_META_touch_controller_plus`, check thumb and index proximity
  and index curl if supplied by the PC runtime. Optical poses take priority.
- For free hands, enable hand tracking on the headset and put the controllers
  down. The PC runtime must expose `XR_EXT_hand_tracking` for the connected
  headset. Check individual finger movement, thumb position and wrist rotation
  on the translucent hands. Move a hand out of view, then pick up a controller.
- With `XR_EXT_hand_tracking_data_source`, a confirmed unobstructed hand
  takes priority over a resting controller. Without source information,
  optical tracking can take over when no controller grip is available.
- Move one hand and then both hands out of view. Each missing or incomplete
  hand should disappear even if the runtime still reports a parked controller.
  Bring the hands back into view to restore them. To switch back to a controller,
  pick it up, let its controls rest, then squeeze the grip or press a button.
  Each side switches independently. A held input across tracking or focus
  loss must be released before a new press can reclaim control.
- Verify that hands stay aligned after recentering and F9 off/on, disappear
  behind room objects, and leave the desktop camera and desktop hands unchanged.

## Controller input

The session worker creates one action set with left and right subaction paths.
It suggests bindings for Oculus Touch, Khronos Simple Controller, Valve Index
and HTC Vive. The runtime selects the active profile. If all profiles are
unsupported, head tracking and stereo rendering remain available.

| Profile | Primary / secondary | Trigger / squeeze | Directional input | Menu |
| --- | --- | --- | --- | --- |
| Touch / Touch Plus | X/Y left, A/B right | analog / analog | thumbstick and click | left |
| Simple | unavailable | select / unavailable | unavailable | both |
| Index | A/B per hand | analog / analog | thumbstick and click | unavailable |
| Vive | unavailable | analog / grip click | trackpad and click | both |

The [Oculus Touch profile](https://github.com/KhronosGroup/OpenXR-Docs/blob/main/specification/sources/chapters/semantic_paths.adoc#semantic-paths-oculus-touch-controller-profile)
provides contact independently of click. The optional [Touch Plus extension](https://github.com/KhronosGroup/OpenXR-Docs/blob/main/specification/sources/chapters/extensions/meta/meta_touch_controller_plus.adoc)
adds proximity and curl. Unsupported sensor paths fall back to simpler
bindings before the action set is attached.

Each focused frame syncs both hands together. Grip and aim use the same
base space and predicted display time as the eyes. Valid inferred poses
are accepted. An inactive or invalid pose disappears independently.
Neither hand reuses the previous frame. Controller input stays on the XR
worker and sends no mouse or keyboard events to the desktop.

### Hardware checks

Start with `OPENANIMATES_XR_GRID=1` and leave `OPENANIMATES_XR_COLORS` unset.
Enter the apartment and press F9 with the headset and controllers connected.

1. Look at each hand. The left grip is cyan, the right is pink. Each aim ray
   extends two metres along its own forward axis. Move your head, turn the
   controller and recenter. Check alignment in both eyes.
2. Release the trigger, then press it. The grip and ray turn yellow. Crossing
   75% produces one 35 ms pulse on that hand where supported. Release to
   25% or below to rearm. Only the grid requests feedback. It checks each
   hand's profile after sync and requires a fresh release on a new profile.
   Requesting exit disables input even if a late focus event arrives.
3. Move the stick or trackpad and press it. The white marker follows the
   input and turns green on click. A click without axis data appears
   at the centre. Squeeze widens a white strip. Primary,
   secondary and menu light up the three rear indicators from left to right.
4. Disconnect one controller, open the system overlay and restore focus.
   Check that a held trigger on return does not cause a pulse. Release,
   press again, then toggle F9 off and on. Also try starting without controllers.

## Diagnostics

Set `OPENANIMATES_XR_TRACE_TOUCH=1` for apartment diagnostics. After each
stereo frame, stderr shows changes to thumb contact, clicks (primary,
secondary, stick), proximity and the selected surface for each hand.
`rest: None` means the runtime did not supply the action, while
`rest: Some(false)` means it was active without contact. The controller
flag is true for a controller pose, false for optical joints, and absent
when the hand is hidden.

Set `OPENANIMATES_XR_GRID=1` before launch to replace the apartment with the
calibration scene. Looking straight up or down defers initial alignment. The
grid has one-metre lines and half-metre subdivisions. From left to right,
the orange, teal and blue cubes measure 0.5 m, 1 m and 1.5 m per side.
Lean sideways to check parallax and turn your head to check that the scene
stays fixed. Crouch to check the floor. STAGE uses the runtime floor. LOCAL
assumes an initial eye height of 1.65 m in both scenes. Recentring the
active reference space aligns the grid again at the announced change time.

Set `OPENANIMATES_XR_COLORS=1` before launch to run the earlier flat-color
test instead (blue left, amber right). Press F9 to stop and repeat to check
resource recreation.

- Camera matrices use the per-eye pose, including the runtime IPD, and an
  asymmetric OpenGL projection with near/far planes at 0.025 and 80 metres.
  Only rendering uses the tracking-to-world transform. The projection layer
  retains the original OpenXR views and reference space.
- Each eye uses a separate single-sample 2D color swapchain at its own
  recommended extent, with sRGB8 alpha preferred and RGBA8 as fallback.
- Both views use the same predicted display time and reference space as head
  tracking. The projection preserves each eye's runtime pose and asymmetric FOV.
- Each acquired image is waited on, attached to a worker-owned framebuffer,
  drawn, detached, flushed and released. OpenXR owns the textures.
  The acquired image index selects a texture. The array layer is always zero.
- Skipped frames, invalid views and failed draws submit no layers. A draw error
  ends the session after frame cleanup. The worker waits indefinitely for an
  acquired image because openxr 0.23 cannot distinguish timeout from success
  through its safe wait_image wrapper.

## Head tracking

The session worker locates VIEW at the frame's predicted display time when
the runtime requests rendering. STAGE reports metres relative to the floor.
LOCAL is the fallback when STAGE is unsupported. Its Y coordinate is relative
to the local origin and cannot be used directly as player height.

For a headset check, set `$env:OPENANIMATES_XR_TRACE_HEAD = "1"` before
launch. Enter the room, press F9 and watch stderr while turning, leaning
and crouching. Samples appear at most once per second on renderable frames.
Position uses metres (+Y up, -Z forward). Orientation is a quaternion (xyzw).
A valid inferred pose has `tracked: false`. Incomplete or invalid poses print
`None`. No pose is retained between frames or applied to the desktop camera.
Remove the setting with `Remove-Item Env:OPENANIMATES_XR_TRACE_HEAD`.

## Session ownership

One worker owns the OpenXR instance, session and a private hidden WGL window.
It never borrows the desktop context. The first successful frame confirms
startup. Before READY the worker sleeps up to 32 ms between polls and wakes
on commands. F9 or leaving the room cancels startup or requests exit once.
During shutdown the worker continues submitting frames until STOPPING, then
ends the session. Closing the application requests immediate teardown.

The connection budget is 30 seconds and the graceful exit budget is 2 seconds.
These limits cannot interrupt a blocked native call. The desktop stays usable
and prevents another worker from starting until the previous one finishes.
If the runtime never returns, restart the application to retry XR.

## Regression checks

- Enter the apartment with a loaded avatar and verify stereo depth, lighting,
  animation, and turning to look at objects outside the desktop view. Check
  F9 off/on, changing the model, and leaving the room while XR is active.

- Run `cargo test --locked --profile room-dev --features vr --test openxr -- --include-ignored`
  on Windows with an OpenGL driver. This includes real WGL recreation and
  texture readback tests. They do not require a headset or a running XR runtime.
  For portable protocol tests alone, run
  `rustc --edition 2021 --test tests/openxr.rs -o target/xr-tests.exe`
  and execute the resulting binary.
- Check that `cargo tree --locked --features desktop` contains no OpenXR packages.
- Start with VR off. Enter and leave the room without a headset. No OpenXR
  runtime should be contacted.
- With an unavailable runtime, try startup and F9. Verify one error per attempt
  and continued desktop interaction.
- With a headset, check READY and running frames, then F9 and STOPPING.
  Reconnect, leave the room, and close the app with a session active.
  Test runtime loss separately. A temporary loss of focus is not a session loss.
- Check desktop and room-dev on Linux without VR.
