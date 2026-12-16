---
name: room-vr-performance
description: Profile and optimize OpenANImates OpenXR frame pacing, WGL synchronization, stereo GPU time, skinning, Quest render resolution or reported FPS regressions. Use for VR performance work alongside room-vr and room-vr-review.
---

# Measure the room

Read docs/vr-performance.ru.md. Work in the room worktree. Preserve the existing log before relaunching. Use the same room-dev build, avatar, lights, runtime, refresh rate and view on both sides. Change one variable per run. Set environment variables only on the launched process or its temporary shell.

- OPENANIMATES_VR_PROFILE=1 enables runtime/profiler.rs. Redirect stderr to a new log. Compare with profiling off to check observer overhead.
- OPENANIMATES_VR_RENDER_PERCENT defaults to 100 and clamps to 60–100 per axis. Compare 80 against 100 at constant frequency. This changes eye buffers and the mirror, including text quality.
- OPENANIMATES_VR_NEAR_SKIN=0 restores distance-based eligibility. Check gpu_skin actually differs. Keep CPU fallback for picking, cloth, morphs and active interactions. Check local VRM equivalence tests after rig changes.
- Collect at least 3 full focused windows after warm-up for each scenario. Run scripts/measure.ps1 -Log target/vr-live.log from this skill or use its repo-relative path. Split runs by session, scale and target period. Do not mix idle and focused observations.

## Interpret the log

OpenXR app is submitted application FPS. Profile windows contain 180 focused submissions. Work percentiles exclude xrWaitFrame. Other keys are mean elapsed milliseconds between checkpoints, including stalls. Input includes xrBeginFrame. Avatar includes view and pose setup. Contacts includes Room::show through observe_room. Prepare includes UI and scheduling. Sync includes glFinish or glFlush. Submit includes state restoration, release and xrEndFrame. Never infer compositor FPS, ASW or network latency from this log.

GPU query spans cover the eye clear, room, hands and UI. The right eye includes mirror capture. Samples arrive in later windows. Zero samples mean unknown. GPU overlaps wall time. Never add both. Check GL_QUERY_RESULT_AVAILABLE before reading, skip when the pool is full and destroy on the owning context. See [OpenGL queries](https://docs.gl/gl4/glGetQueryObject).

- Preserve [OpenXR frame and swapchain order](https://github.com/KhronosGroup/OpenXR-Docs/blob/main/specification/sources/chapters/rendering.adoc). Acquire and wait before drawing, finish shared writes before release, restore WGL context and desktop framebuffer even on failure. No new blocking reads or per-eye glFinish.
- Invalidate [uniform locations](https://wikis.khronos.org/opengl/GLAPI/glGetUniformLocation) on every program replacement or relink. Never cache view matrices across eyes.
- Run both feature suites, local VRM checks and tools/check-room-boundaries.ps1. Record results in docs/vr-audit.ru.md. Verify in-headset motion, contact, menus, mirror, focus loss and desktop return separately. Report untested hardware honestly.

## Stereo reuse

Keep StereoPass local to a single room render callback. Share the room program's view-independent values, monitor upload and room shadow atlas only while the same program and scene are bound. Refresh vp, eye, visibility tests, texture bindings and actor data for each eye. Test the desktop path with no stereo cache. Reuse final bone palettes for collision samples. Keep pose changes ahead of palette construction. Exclude compiler activity from frame-rate comparisons.
