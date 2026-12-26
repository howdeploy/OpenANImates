# Renderer handoff — optimization is unfinished

**Goal:** sustained native-detail 144 Hz gameplay. This leaves about 6.94 ms for the complete frame, not merely one GPU phase. The [recorded sessions](TIMINGS.md) still contain substantial long-frame intervals. Neither isolated shader timings nor a favorable fixed camera demonstrates this goal. No claim of parity or superiority to upstream is made.

## Reading the evidence

The [build history](HISTORY.md) records both accepted components and unsuccessful trials. Start with [547–596: the selected rollback lineage](HISTORY-547-596.md), then read the earlier chapters for the source and test rationale. An experiment may be technically useful without being suitable for ordinary gameplay:

- **Native sampled parity:** controlled rendering compared specific RGBA and D24 samples, route ownership, reflected targets or shadow atlases. It verifies the cases tested, not untested camera motions, settings, or avatar states.
- **Native GPU phases:** timestamp queries measured work in the controlled GL context. Their values are neither CPU cost nor displayed interval. Individual phase percentiles do not add to total p90.
- **CPU/structural proof:** unchanged draw or interaction plans, correct packets and faster submission are necessary but not evidence of GPU throughput.
- **Ordinary presentation:** the actual app's presented and displayed frames include callback, scheduling, driver and compositor effects. Unmatched sessions do not establish a causal speedup.

## Representative engineering results

These controlled comparisons describe specific tests, not the FPS of the delivered apartment. Candidate controls use identical sampled state and output checks where stated. Milestones that failed ordinary pacing or broader coverage remain explicitly unpromoted.

| Milestone | Observed result | Disposition |
|---|---|---|
| [486](HISTORY-425-546.md#486--rejected-for-promotion) | Living GPU p90 16.18 → 10.61 → 16.23 ms (A/B/A), with exact matched color/depth comparisons. | Rejected for general promotion because the displayed/CPU cadence did not improve correspondingly. |
| [510](HISTORY-425-546.md#510--test-only) | CPU p99 21.99 → 14.64 ms over 384 sampled poses and 2,016 exact interaction queries. | Demonstrated guarded CPU work reduction, not actual GPU/present gains or live avatar parity. |
| [562](HISTORY-547-596.md#562--direct-draw-with-one-backup) | Target sofa GPU p90 13.02 → 8.81 → 13.04 ms in native A/B/A, with explicit fault/recovery checks and stock fallback. | Native transaction proof, not portable driver admission or stable apartment FPS. |
| [582](HISTORY-547-596.md#582--combined-exact-main-and-mirror-proof) | Severe vanity view GPU p90 43.74 → 22.95 → 44.02 ms, with exact sampled atlas and color/depth comparisons in the controlled fixture. | Selected proof component; ordinary movement and unsupported states still need validation. |

## How the work evolved

| Phase | Change and reason | Review points |
|---|---|---|
| 64–72 | Display options, resolution scale, MSAA fixes, shadow softness, presets, performance test, window lighting, weather and exposure. | [Settings](src/desktop/game/settings.rs), [desktop](src/desktop/app.rs), [profile](src/profile.rs). Read effective rather than requested options; verify restart, resizing and composition. |
| 94–186 | Kitchen visibility, liquid and grip geometry, grounding shadows, phone bounce and object-specific response. | [Render entry](src/desktop/game/render.rs), [fragment shader](src/desktop/game/room.frag), [vertex shader](src/desktop/game/room.vert). Retain the expanded apartment's visual and interaction baseline. |
| 268–299 | Selective depth, static room slices, wardrobe occlusion, dirty shadow work, GPU phase and invocation counters, camera and actor CPU investigations. | [Phase timing](src/desktop/game/render/phase277.rs), [shadow gather](src/desktop/game/render/shadow_gather272.rs), [static diagnostics](src/desktop/game/static_diag280.rs), [route timing](src/desktop/game/route_perf115.rs). Distinguish shadow refresh and reflected geometry from ordinary opaque draws. |
| 300–351 | Draw ranges, material and vertex specialization, pre-shader, program cache, flight culling, vertex fetch, compact spans and kind masks. | [Draw](src/desktop/game/render/draw306.rs), [pre-shader](src/desktop/game/render/preshader324.rs), [program cache](src/desktop/game/render/program_cache335.rs), [vertex fetch](src/desktop/game/render/vertex_fetch337.rs). Check actual admitted programs rather than the number compiled. |
| 356–390 | Split startup work, asynchronous specialists, passive preview, native pacing, shadow rectangles, borrowed scene buffers, parallel texture decode, geometry weld, native warm-up, RGB atlas transport and face emission. | [Reload](src/desktop/game/reload.rs), [weld](src/desktop/game/render/geometry_weld377.rs), [shadow rectangles](src/desktop/game/render/shadow_rect372.rs), [eframe fork](vendor/eframe-present-trace361). Check first use separately from steady rendering. |
| 391–425 | Overview uniform-write reduction, packet census, grouping, repeated state, actor occupancy, moving-camera work, fences and routing. | [Dynamic work](src/desktop/game/dynamic418.rs). Keep CPU and GPU wins separate and retain unchanged geometry. |
| 426–546 | Coverage and rejection paths, ordinary admission, depth variants, compact shader trials, opaque aliases, assembly checks and rear-standing avatar experiments. | [Coverage](src/desktop/game/render/coverage466.rs), [follow-up](src/desktop/game/render/coverage467.rs), [guard](src/desktop/game/render/ordinary478_guard.rs), [domain](src/desktop/game/render/domain521.rs), [assembly](src/desktop/game/render/assembly541.rs). A guard in source does not prove activation during play. |
| 547–596 | Room-only investigation, native rebase, corridor/kitchen/bath/mirror families, cache-only and backup/restore depth work, door and first-use traces, reflection and broad range proofs, combined package. | [Late history](HISTORY-547-596.md), [door trace](src/desktop/game/doortrace565.rs), [bath trace](src/desktop/game/render/bath577.rs), [mirror](src/desktop/game/render/bath_mirror.rs). 597/598 are component proof identifiers in the selected 596 materialization, not new delivered versions. |

## What the evidence says

### Startup and presentation

The 549 experiment admitted both cached aliases but performed no accelerated draws during its ordinary session. The cause was not missing geometry: warm-up did not complete and the fence allowlist omitted that launch mode. 550 corrected the allowlist; the 551 ordinary run recorded 26/26 route cache hits, 13 actual fence signals and paid generic work. Later 559 accumulated independently verified aliases. Native program caches must be rebuilt on a compatible driver and source configuration.

The 564b session revealed another startup hole: direct depth programs had their first real typed synchronization after the ready acknowledgement. 569 moved those actual paid uses into fenced startup (approximately 2.33 s direct stage and 4.10 s subsequent renderer stage in one session). In that session the two recorded door-open episodes had maximum displayed intervals of 24.654 and 38.104 ms, neither above 50 ms. There is no controlled ordinary A/B baseline for those episodes; expensive work was moved rather than eliminated. Composed-mode presentation still showed occasional very long gaps unrelated in magnitude to the measured GPU work. A private prewarmed motion benchmark cannot stand in for a real whole-window interaction trace.

### Main opaque shader cost, not just geometry

The initial matched historical regression investigation localized a major increase to earlier common shader changes. Replacing only that shader in the same early scene/executable substantially recovered the measured cost. Later experiments returned to the current project shaders and kept the expanded geometry. Fixed-camera AF16 native measurements identified the dominant opaque pass, for example approximately 17.91 ms in the kitchen and 18.41 ms in the bath, with a distinct 6.51 ms bath mirror phase. Material families and selective depth reduce the work the fragment shader performs, not the physical apartment detail.

The successful one-backup transaction evolved from a rejected three-copy scratch design. Its actual raster operations are validated before any selected draw, selected depth and selected color agree on exact issue ownership, and failure restores the original framebuffer or suppresses an unrecoverable frame. Do not replace that logic with unguarded depth EQUAL or alter the stock order arbitrarily; overlapping geometry, glass, liquid and moving objects must preserve depth and blending behavior.

### Bathroom: coverage, not one mirror switch

The dark vanity-facing private census measured around 43.86 ms total GPU p90, of which the opaque phase was about 35.10 ms and mirror about 7.96. The five-span depth candidate accelerated that exact view, but ordinary player movement often fell outside its previous admission bounds. Broader precise range selection in 593, the upper-wall kind-53 path in 595, the 597 tile family and 598 reflected domain families each had exact sampled evidence. They do **not** add together arithmetically to predict gameplay. In conservative mirror culling 594, exact sampled output cost little but the improvement was typically only 0.1–0.3 ms and draw counts increased. That approach was deliberately not adopted.

The original author's apartment remained substantially faster at several corresponding recorded camera positions (3.18–9.20 ms GPU p90 in the native 594 sweep). The original and expanded room geometry and visibility differ, so this is an engineering baseline, not a normalized content-equivalent comparison.

### Animation, input and UI

Earlier trials reduced CPU garment work and unnecessary updates, but unsupported contact/deformation states require the original behavior. Avatar-free room-only experiments isolate GPU cost; they do not validate live avatar contact or prove that the avatar implementation is optimized. Ordinary input, menu overlays, sleep/wake, desktop capture, window sizing and visibility should be measured alongside the render callback. Do not attribute every long displayed interval to the main fragment shader.

## Precise stopping point: 596

The selected Windows rollback materialization used Room233, the full expanded scene and current shaders, a prewarmed profile, and a strictly admitted instrumented eframe path. Its local source manifest had 408 verified entries; the original launcher checked 50 discrete cache seeds before running. The final six were two tile-family and four reflected-domain binaries from the 597c/598c native export/reload proofs. The source and scene package delivered here has documented omissions and public artwork substitutions; it is not the original byte-identical executable or private launch environment. See [build and restoration instructions](README.md), [asset attribution](CREDITS.md) and [file comparison](FILES.md).

The ordinary main/direct route uses guarded exact physical ranges, compatible source/schema, actual same-context warm-up and fence/restoration witnesses. The 593 broad range proof and 595/597/598 component proofs are dependencies of the local candidate. In the public source the historical receipt paths are inert, private proof bundles and native binary caches are absent, and missing admission evidence must fall back safely. A machine-independent cache and evidence lifecycle is unresolved. In particular, successful source compilation does not prove that every specialized local route is active or faster in the portable executable.

### What remains unresolved

- Long present intervals in the actual original 596 captures, including a third trace p99 near two seconds; no sustained 144 Hz result.
- Cold compilation, delayed first use, repeat entrance and dynamic door stalls under other window, light and actor states.
- Remaining opaque pixel cost and reflected geometry around the bathroom, especially door-open, mirror/vanity-facing views; fixed-camera parity does not cover every real route.
- Portable native program-cache identity and invalidation, and exact safe fallback across different drivers and quality settings.
- CPU submission and system presentation stalls; repeat matched visible traversal is required.
- Avatar integration, ordinary interaction latency, startup, effective graphics/window options, and Windows versus macOS/OpenXR behavior.
- Public Windows GNU build reported 103 library warnings; filtered room tests 71 passed, 1 failed, 3 ignored. The Russian cookbook range `5-7 минут` used an ordinary space where the test expected U+00A0. The separate parallel asset check passed; two CPU diagnostics were not run. No fresh end-to-end public playthrough or cross-platform graphical acceptance is claimed; native Linux Cargo results are in [LINUX.md](LINUX.md).

Later work is kept in the [research-only appendix](HISTORY-547-596.md#subsequent-research-not-shipped-in-596). Most importantly, ordinary 607 was rejected after a measured CPU guard regression, and 634 did not solve the reported drops. 636 attributed much of one actual worst 634 view to two stock issue groups, while 637's seven matched native hallway positions could not establish a consistent GPU gain or regression over 596. The 638 exact issue proof was not completed at the stopping point. None of these later changes are part of the selected game snapshot.

## Suggested integration order

1. Preserve the upstream game-room entry, OpenXR locomotion, controller/hand visibility, macOS pointer capture and native window behavior. Compare the standalone sources with current upstream before moving desktop changes across.
2. Convert machine-pinned cache admission to a portable versioned key over actual renderer/driver identity, shader stages, quality options and scene inputs. Build locally; retain verified cold fallback. Make receipt checks one-time where the validated inputs are immutable and invalidate on change.
3. Measure present, displayed interval, CPU callback/submit, GPU query phases and actual wall-clock interaction timestamps on one timeline. Walk from the sofa through the hall into the bathroom; open and close doors, turn toward the mirror, change outlet/fixture state and return. Cover bedroom, kitchen, wardrobe, desk, windows and flight, both with and without a live avatar.
4. Use the measured main/reflected issue ledger to target expensive opaque shading and reflected geometry. Keep transparent edges, moving props, shadow updates, depth ordering and actual portal visibility. An occluded room may become visible through an open doorway or reflection: validate the exact observer and state before dropping any work.
5. Audit Graphics and Window/Scene independently. A representative native-quality reference is 1920×1080, scale 100%, MSAA 2×, AF 16×, shadow 2048, textures 100%, indirect 1 and kitchen 2. Confirm effective render target and actual GL sample count, VSync/frame limit, power/thermal and focus/composition conditions. Several historical native fixtures used AF4; do not compare them directly against AF16 ordinary runs.
6. Repeat comparable A/B/A traversal and quality checks before claiming a win. Report p50/p90/p99, long frames, input responsiveness, 1% low and sustained displayed rate on ordinary gameplay. Only declare the 144 Hz goal if the complete real path consistently meets the budget.
