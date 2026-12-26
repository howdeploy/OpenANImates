# Renderer history: 547–596

[History index](HISTORY.md) | [Performance review](PERFORMANCE.md) | [Timing evidence](TIMINGS.md) | [Standalone build](README.md)

These are **historical engineering records**, not a catalogue of 50 validated releases. The private Windows trials used different executables, contexts and settings. “Paid” means that the recorded draw actually used its admitted specialist or depth route, rather than merely compiling or linking it. A/B/A compares a candidate between two stock controls. Exact comparisons cover the specified RGBA and D24 sample lanes and, where stated, the reflected image and shadow atlas. They do not establish a successful public build playthrough or displayed frame rate. The implementation references below point to the selected public 596 source, not unpublished historical commits.

## Room-only baseline and independent shader families

### 547 — Room-only diagnostic

The room-only executable omitted the avatar for isolation of the apartment's rendering cost. This was a diagnostic configuration, not removal of avatar support from the project. The historical executable exists; the available records do not establish an independently successful frame-time trial for this number. See [the room-only guard](src/desktop/game/render/ordinary478_guard.rs#L637). **Disposition:** superseded by 549/550.

### 548 — Evidence gap

No independent source delta or test result could be assigned to this number in the reviewed late-stage records. A numbered archival housekeeping record is not evidence of a renderer feature.

### 549 — Two room aliases

The bedroom and kitchen exact-range shader aliases were combined with room-only mode. A launch manifest digest typo initially prevented startup; that literal was corrected. The actual ordinary run subsequently logged 1,604 bedroom and 571 kitchen range encounters, but **zero** admitted or paid draws. Static warm-up did not reach its fence acknowledgement. Neither the corrected launcher nor the native isolated proofs demonstrated a gameplay improvement. **Disposition:** superseded by 550.

### 550 — Fence admission

The Windows fence allowlist omitted the room-only launch mode, so the renderer could not acknowledge real warm-up. The correction extended the exact mode admission and added bounded range/key diagnostics. The ordinary executable compiled and its launcher preflight passed; no separate player session proved this version. **Disposition:** intermediate predecessor of 551. See [instrumented eframe](vendor/eframe-present-trace361) and [renderer admission](src/desktop/game/render/ordinary478_guard.rs).

### 551 — Restore compact and kind-specific native programs

The earlier near-author GPU result was traced to a compact/kind shader combination rather than a replacement of the current apartment's geometry. The candidate retained the existing Room233 asset and restored the corresponding four source stages, three material masks, 26 linked routes and original native fence acknowledgement. A private fixed-camera comparison reduced GPU p90 by about 22% versus the faster bracket control. In an actual ordinary Windows session, 26 of 26 cache routes hit, 13 fence signals arrived and the expected generic work was paid after warm-up. The 12-view native screening still had three kitchen final-color mismatches traceable to an unchanged glass pass (stock controls also varied); depth and shadow comparisons matched. No displayed-FPS parity with upstream was established. **Disposition:** the real baseline for subsequent accumulation. See [the exact stage and route checks](src/desktop/game/render.rs#L2601-L2628) and [program binary cache](src/desktop/game/render/program_cache335.rs).

### 552 — Corridor and cross-room family

Specialized the exact six ranges in the generic `(0,-1)` material program with the certified kind set {0, 2, 52}. In native A/B/A, corridor GPU p90 was 15.81 / 15.17 / 15.88 ms; flight was 18.01 / 17.53 / 17.98 ms. The full sampled color and depth matched in corridor, flight and bedroom; in the kitchen, the stock repeat varied and the candidate matched that repeat. **Disposition:** test-only milestone underpinning 553.

### 553 — Corridor integration

Moved the independently tested 552 family into the 551 ordinary renderer with exact physical range and typed-uniform checks; its unsupported cases retain the normal route rather than forcing the specialist. The isolated source integration was prepared but not released separately. **Disposition:** integrated in the 559 lineage.

### 554 — Bathroom opaque family

The AF16 bathroom profiling identified opaque material shading as a larger cost than shadow preparation. A three-view native four-leg comparison retained the original scene, routes and two MSAA color/depth lanes. Open-bath GPU p90 was 25.09 / 20.09 / 25.11 ms in A/B/A; night was 25.74 / 20.76 / 25.72 ms. Exact typed uniform schema contained 439 entries. **Disposition:** native proof for the selected bathroom color family.

### 555 — Reflected shader family

Applied the exact native mirror specialization, retaining geometry, both reflected packets and original map and depth. At AF16, mirror p90 was 6.41 / 5.00 / 6.45 ms in day and 6.68 / 3.07 / 6.73 ms at night. The flight negative did no mirror work. Full and reflected RGBA/depth, shadows and routes matched; a separate binary-export trial verified native reload and schema. **Disposition:** combined into 558/559. See [mirror rendering](src/desktop/game/render/bath_mirror.rs).

### 556 — Kitchen family

Prepared the accumulated kitchen raw assembly 86 specialist on the current compact/kind renderer, retaining its exact 326,535-index range and typed dispatch. Its proof was a localized opaque improvement, not a new all-room speedup. **Disposition:** combined with the corridor and bathroom families; see [shader and renderer](src/desktop/game/room.frag), [draw engine](src/desktop/game/render.rs).

### 557 — Selective depth and color replay

The first native experiment failed before the candidate result: actual color write mask was enabled where a depth-only draw expected it disabled. No timing or quality result was accepted for that attempt. **Disposition:** corrected in 557b.

### 557b — Explicit depth-only state

Set, checked and restored the real color mask during depth-only draws; selected color draws used depth EQUAL/no-write, with original remaining draws using LEQUAL. Native GPU p90 sofa 13.10 / 8.36 / 13.09 ms and living 17.25 / 13.49 / 17.33 ms, with exact final sampled RGBA/D24. Kitchen opaque and depth matched, but its original transparent glass pass varied between stock controls. Per-draw queries increased CPU cost; the proof was not ordinary gameplay. **Disposition:** test-only structural basis for 560. See [coverage rules](src/desktop/game/render/coverage466.rs).

### 558 — Combine the families

Merged the corridor, bath, kitchen and mirror paths. The first ordinary compile failed because warm status was queried outside the GL callback. **Disposition:** compile-only failure, corrected by 558b.

### 558b — Callback-local warm status

Moved warm status reporting to the actual GL callback without changing draw admission. Strict compilation succeeded. Three new aliases still required native cache exports, and no ordinary session was accepted for this version. **Disposition:** superseded by cache-only 559.

### 559 — Cache-only combined ordinary build

Combined the independently certified families with 39 native cache seeds (35 from the rebase, one mirror and three new family binaries). Cache-only admission retained the original routes when receipts, schema or source identity did not match. Actual player-session telemetry showed eligible corridor and kitchen work paid; the contributor reported improved behavior. The later presentation analysis separated independent flip (67.55 displayed frames/s in that archived segment; display p99 41.647 ms) from composed flip (long gaps and drops). These are historical observations, not a controlled win against upstream. **Disposition:** accepted intermediate baseline for transactional depth work. See [native cache](src/desktop/game/render/program_cache335.rs) and [ordinary guards](src/desktop/game/render/ordinary478_guard.rs).

### 559b — Export correction (tooling variant)

The export test needed the exact proven bathroom family generator restored into its private fixture. This was an exporter correction, not a separate released game. The verified aliases were staged for the 559 ordinary cache-only package.

## Transactional depth, door first-use and trace work

### 560 — Coexisting depth replay

A native replay added the selected depth/color path without taking ownership of eight ranges already handled by the color aliases. Three views completed before the fixture incorrectly treated an existing safe corridor fallback as a fault. The completed sofa and living views were promising but did not validate the whole run. **Disposition:** incomplete test, superseded by 560b.

### 560b — Integrated structural test

The corrected fixture verified identical legitimate fallback counts between A/B/A. All 11 views had exact post-opaque RGBA/D24, final depth, shadows and route census. Final color matched in 8 of 11; the remaining three kitchen views had the same stock transparent variability. Sofa GPU p90 was 12.87 / 8.68 / 13.13 ms, living 16.47 / 13.37 / 16.54, corridor open 15.12 / 13.86 / 15.28. Diagnostic GL queries added CPU overhead. **Disposition:** test-only basis for backup and recovery trials.

### 561 — Seed and scratch safety trial

Four exact depth program binaries were exported and reloaded (43 total seeds when added to 559). A separate scratch transaction rendered with three same-sample full framebuffer copies. Eight injected failures recovered, and 17 fault/next-frame comparisons were exact. However, sofa GPU p90 rose from 12.76 to 16.86 ms and corridor from 15.22 to 36.14 ms. **Disposition:** three-copy drawing strategy rejected; native seed export retained.

### 562 — Direct draw with one backup

Instead of a separate scratch render, saved the existing multisample RGBA8/D24 target once, preflighted the immutable issue plan, then restored only on faults. The real draw and precise plan agreed; eight fault cases and 17 exact recovery/next-frame checks passed. Sofa GPU p90 13.02 / 8.81 / 13.04 ms, living 16.87 / 13.83 / 16.96, corridor open 15.47 / 14.26 / 15.47. Kitchen and flight did not justify broad admission. **Disposition:** retained as the targeted ordinary depth architecture.

### 563 — Kitchen depth experiment and direct runtime

The standalone kitchen depth fixture did not install the pinned kitchen color alias in the required order and failed before rasterization. No speed result was accepted. Separately, the `direct563` runtime family implemented the 562 transaction for exact profitable paired sofa keys, excluding flight and unsupported states. These are different uses of the same number. **Disposition:** the standalone kitchen trial was not adopted; the direct runtime is retained behind explicit guards. See [issue interception](src/desktop/game/render.rs#L5217) and [direct admission](src/desktop/game/render/ordinary478_guard.rs#L836).

### 563b — Fixture ordering correction

Prepared a correction that installed the already verified stock and kitchen color states before the depth variant. No independent completed timing result is established for this revision. **Disposition:** research only.

### 564 — Ordinary direct seed integration

The new ordinary build attempted to combine the real 562 transaction with 43 cached programs and a fatal-frame suppression path. Its first compile failed because a non-copy trace value was moved into a repeatedly invoked drawing closure. **Disposition:** compile failure; corrected in 564b.

### 564b — Direct runtime candidate

The corrected closure retained the original trace path once and refused unsupported candidates. The actual player session paid the direct depth route. Door opening nevertheless caused a user-reported hard freeze. Trace review showed initial typed uniform synchronization for the four direct keys occurring after the warm acknowledgement, despite the binaries already being cached. **Disposition:** superseded by the pre-ready direct warm path in 569; the exact cause of every freeze was not proven.

### 565 — Passive door/presentation instrumentation

Added bounded event, render and native swap timing on a shared QPC timeline to distinguish interaction-to-frame stalls from GPU averages. The first compile encountered an unsafe-code policy for the QPC FFI; the narrowly scoped fix compiled. This did not change door geometry. **Disposition:** retained diagnostic code, integrated with prewarm in 569. See [door event tracer](src/desktop/game/doortrace565.rs) and [instrumented native integration](vendor/eframe-present-trace361).

### 566 — Reproduce the doorway stall

The initial hidden motion fixture failed its alias guard before producing motion performance evidence. **Disposition:** corrected in 566b rather than relaxing the renderer guard.

### 566b — Corrected cold motion fixture

A cold opaque-stage stall of multiple seconds was reproduced in a private motion test. This showed that the driver could defer first-use work into drawing, but did not by itself prove that the same bathroom alias was unwarmed in the ordinary player session. **Disposition:** diagnosis only; inspect direct first-use separately.

### 567 — Actual-default-context prewarm

Added guarded, pre-ready use of the four direct keys, with completion fenced before player control and original frame state restored. Prepared as an isolated source candidate instead of delivering another unverified executable. **Disposition:** retained in 569.

### 568 — Cold vs prewarm evidence

Two private native runs compared cold and prewarmed direct draws. All ten corresponding RGBA/D24 snapshots matched and the four actual typed first-use events moved to warm stage 4. Target living CPU submit changed from 5.849 to 3.45 ms, GPU from 19.421 to 19.45 ms. The private experiment did not reproduce a multi-second direct-key stall. **Disposition:** proof of startup ordering, not evidence of a display cure.

### 569 — Integrated door diagnostic

Combined 565 timeline instrumentation and 567 real direct warm-up in the ordinary candidate. In the actual session, the four first-use syncs, paid warm attempt, backup and fence were recorded before control. Stage 4 took about 2.33 s and stage 5 about 4.10 s, so costly work was moved into startup, not eliminated. Two actual door opens had maximum displayed intervals of 24.654 and 38.104 ms within their measured windows, neither above 50 ms. Elsewhere in the capture there were still 16 composed-flip intervals above 100 ms. **Disposition:** retained door warm-up and diagnostics, later bathroom work needed. See [warm fence acknowledgement](src/desktop/game/render.rs#L4095-L4099).

### 570 — Prewarmed door motion proof

A detached native A/B replay moved both doors through opening and closing. All 120 candidate replay frame records paid the admitted route, including 104 actual motion frames; 64 paired sampled quality checks, pose, route, shadow and alias ledgers were exact. Maximum of the measured GPU p90 values fell from 21.76 to 14.65 ms. This fixed-camera replay did not test ordinary window presentation. **Disposition:** test-only reinforcement of the 569 path.

## Bathroom coverage and reflection work

### 571 — Match problem viewpoints

The earlier horizontal benchmark missed the severe vanity angle. Six native detached cases measured the separate main, mirror and shadow costs. Vanity-facing dark state GPU p90 was 43.86 ms (opaque 35.10, mirror 7.96). Looking down at the tub was 14.51 ms with no mirror. Generic opaque spans, including BathShell, vanity, bath floor/door and adjacent geometry, dominated. **Disposition:** diagnosis only.

### 572 — Target five generic ranges

Tested an output-only depth derivative of the existing generic shader for five certified spans (490,728 indices at the vanity case). Vanity GPU p90 was 43.66 / 25.11 / 43.68 ms; the mirror remained about 7.87 ms. All sampled color/depth, route and shadow comparisons matched. The both-down view had no eligible selected work and fell back normally. **Disposition:** targeted test supporting 574.

### 573 — Bath depth binary seed

Prepared a native cache export and typed reload of the new bath-depth pair (the fifth depth binary after the four 561 seeds). The 574b preflight verified the resulting 44-seed pack. **Disposition:** retained historical cache prerequisite; no separate GPU claim.

### 574 — Narrow bath admission

Prepared ordinary activation for real day, visible mirror, both doors fully open and exact geometry/state. Warm stage 12 was required. This was intentionally not a whole-bath solution. **Disposition:** integration predecessor of 574b.

### 574b — Ordinary bath prewarm candidate

Strict compilation and 44-seed preflight passed, after a launcher-intent syntax correction. Actual ordinary session showed five warm spans/490,728 indices and fence/restoration. However, only 34 actual paid camera states used all five spans; many used fewer or stock. GPU p90 was 23.98 ms in the admitted sample, and independent display p99 34.08 ms. The contributor still experienced bathroom slowdown. **Disposition:** narrow admission retained as a fallback layer; not a completed room optimization. See [bath warm acknowledgement](src/desktop/game/render.rs#L4099).

### 575 — Mirror and scope census

A native fixture investigated which reflected packets and door/light states were active before widening the bath geometry guard. The diagnostic compiled and ran separately from the player process. No independent accepted renderer speed claim is recorded for 575. **Disposition:** diagnostic only.

### 576 — Extend bath depth state coverage

The expanded native tests moved beyond the narrow open/day vanity state. The retained accepted revision is 576c; no separate final outcome is established for the initial numbered candidate.

### 576c — Closed, night and partial-door states

Twelve detached cases, 324 timed frames and 54 dual-lane snapshots matched exactly. Eight cases paid, four were no-ops. Closed vanity p90 37.34 / 20.84 / 37.42 ms; night 44.89 / 30.14 / 44.94; partial and lit views also gained. Tub-down, both-down and exit remained ineligible. **Disposition:** proof for expanded bath admission; not automatically active in every ordinary state.

### 577 — Ordinary bath telemetry

Added per-frame camera/state, main/mirror activity, timestamps, candidate paid/fallback and native presentation correlation. These records made it possible to identify the actual view that the earlier fixed benchmarks missed. **Disposition:** diagnostic source retained. See [bath telemetry](src/desktop/game/render/bath577.rs).

### 578 — Bounded mirror raster

Tested the reflected camera's raster/target scope separately, preserving the native reflected atlas and exact sampled output. The later accepted 582 combined proof used the 384-pixel mirror configuration. **Disposition:** precursor of the mirror overlay; do not interpret mirror-target changes as resolution reduction of the main scene.

### 579 — Additional tub and exit ranges

Added four exact spans beyond the five vanity targets. In native A/B/A the tub-closed case was 13.98 / 8.47 / 14.06 ms, night 15.34 / 9.62 / 15.29, both-down 15.93 / 12.76 / 15.93. Actual new tub plan comprised 262,308 indices; existing vanity routes remained exact. **Disposition:** test-only basis for additional ordinary depth warm stages.

### 580 — Expanded main depth overlay

Integrated the new main-depth scope while keeping original geometry and route ownership; the 583b ordinary telemetry recorded this layer. Its later fallback coverage remained limited. **Disposition:** retained as part of the combined lineage, not proven universally eligible.

### 581 — Mirror rectangle overlay

Applied the bounded reflected-rectangle path with its independent same-context warm stamp. A missing warm acknowledgement or unsupported state falls back to the original mirror rather than drawing unproven reflected work. **Disposition:** embedded in 583b and subsequent integrations. See [mirror fence](src/desktop/game/render.rs#L4101-L4104) and [mirror pass](src/desktop/game/render/bath_mirror.rs).

### 582 — Combined exact main and mirror proof

Ten native cases measured nine selected depth spans plus the bounded reflected path. Every measured candidate frame paid its intended work; reflected atlas and both final native RGBA/D24 lanes matched exactly. Vanity dark p90 43.74 / 22.95 / 44.02 ms, vanity lit 44.13 / 23.10 / 44.22, night 44.93 / 27.05 / 44.91, tub dark 14.53 / 9.09 / 14.58. **Disposition:** combined test prerequisite, not a whole-game FPS result.

### 583 — Ordinary combined candidate

The first compile failed due to borrowing the telemetry object while borrowing the pipeline. **Disposition:** corrected in 583b.

### 583b — Combined ordinary telemetry

The local-bool borrow correction compiled. Actual warm acknowledgements for the stage 12 vanity/mirror and stage 13 tub paths passed. But the contributor's entrance view still showed severe slowdown: a measured 337-frame partial/stock mirror group had p90 total 29.67 ms, opaque 25.99, mirror 3.53. The worst entrance position lay outside the previous narrow eye bound. **Disposition:** superseded by broader, exact issue selection after replay of real viewpoints.

### 584 — WC lookup-table experiment

Replaced an unconditional 264-value uniform lookup path with a packed representation; the test verified all 264 FP32 values bit-for-bit and intermediate shader representation. Four completed A/B/A views were sampled exactly, with some GPU savings, but the fixture failed when the expected generic WC rim kind 49 did not actually pay. No full proof was accepted and tub CPU cost rose. **Disposition:** quarantined; do not enable as a blanket optimization.

### 585 — Replay actual entrance frames

Reconstructed eight actual ordinary camera/door/state witnesses rather than substituting a convenient horizontal view. The worst sampled entrance state was approximately 39.08 ms GPU p90: opaque 35.39, mirror 2.67. Reflected atlas and sampled outputs matched. The run diagnosed missing range eligibility rather than adding a candidate. **Disposition:** evidence for 586/588 and later broader proof.

### 586 — Reflected packet specialization

Native A/B/A specialized both real reflected packets (90,096 and 62,820 indices). Mirror p90 for an entrance witness was 2.655 / 1.644 / 2.684 ms; another 3.850 / 2.536 / 3.799. All relevant atlas/final sampled lanes matched. **Disposition:** tested component, not proof of ordinary scene-wide coverage.

### 587 — Original-author doorway comparison

Replayed the same recorded world-space camera bits and nominal day, door, AF16, MSAA2, 1080p and shadow-2048 state against the original apartment. Author native GPU p90 for five positions was approximately 4.69–7.96 ms. The original and expanded room have different geometry; this comparison identifies the remaining gap rather than proving a like-for-like content speedup. **Disposition:** baseline diagnosis only.

### 588 — Exact entrance generic depth

Covered the previously skipped entrance using the actual certified stock issue roster (four generic ranges/651,645 indices at one pose; eight ranges/1,380,624 at another) without taking ownership of protected aliases. Native p90 examples: 35.12 / 20.11 / 35.17 and 39.53 / 24.66 / 39.53 ms, exact final and atlas RGBA/D24. **Disposition:** test prerequisite for the joint main/mirror candidate.

### 589 — Separate warm and mirror scope

Prepared warm views and independent mirror acknowledgements for the new entrance path so that a linked program alone would not count as ready. **Disposition:** retained preparatory runtime component, with no independently accepted ordinary timing result. See [recorded warm states](src/desktop/game/render.rs#L3620-L3633).

### 590 — Joint motion candidate

The joint doorway path integrated main depth and mirror work but retained strict per-frame issue matching. Its later revisions, rather than the initial source label, provide the usable evidence.

### 590b — Joint candidate revision

Prepared a separately pinned combination of 586/588 and the transition controls. No standalone accepted final receipt is established for this suffix.

### 590c — Rendered partial proof

All 373 rendering frames completed, with zero observed atlas/final sample differences; selected entry p90 improved from roughly 34–35 to 18–19 ms. However, five motion cases safely rejected the incomplete plan and the fixture deadlocked at teardown while holding the renderer mutex. The process had to be terminated after rendering. **Disposition:** partial rendering evidence only, not a successful completed test.

### 591 — Ordinary entrance candidate

The ordinary combined source compiled with independent warm stages 14/15/16, but the actual session recorded **zero** new 590 scope/outcome events despite those acknowledgements. GPU p90/p99 on inside-bath samples were 19.62/28.22 ms; worst sampled total 38.86 ms, opaque 34.40. The contributor still experienced lag. **Disposition:** not accepted as a fix; led to a general certified range selector instead of another camera-specific guard.

### 592 — Completed transition proof

Dropped the held renderer guard before destruction, and completed the independent transition fixture with nine of nine candidate states paying all five intended ranges, zero sampled quality mismatches and successful native teardown. Example p90 26.38 / 17.91 / 26.46 ms. **Disposition:** accepted native dependency of the later combined source; not a separate ordinary release.

### 593 — Broad range selection

The previous fixed camera gates did not generalize to the real doorway. The revised path used a union of 15 certified stock whole-range/key entries and required nonoverlap and identical selected depth/color ledgers rather than a camera/raster band. Native A/B/A on 29 recorded cases: 26 of 27 nonflight cases paid eight selected ranges; two flight controls were ineligible and one walking case had an empty plan. All reflected and final dual lanes matched. GPU p90 examples 42.87 / 24.52 / 43.24 and 35.52 / 19.53 / 35.84 ms. Not every paid case gained (10.20 / 10.37 / 10.28). **Disposition:** integrated in 596 with receipt and state guards; this was private stock A/B/A, not a matched ordinary 591 comparison. See [broad range admission](src/desktop/game/render/ordinary478_guard.rs#L1261).

### 594 — Two independent research branches

**Author sweep:** six corresponding real problem camera states, original apartment, nominal AF16/MSAA2/1080p and door/light settings. Native GPU p90 ranged 3.18–9.20 ms, substantially below the expanded apartment; the original had 4,587,555 indices compared with 8,655,615 in the expanded logical scene.

**Conservative mirror culling:** bounded static chunks outside the reflected frustum were rejected while unknown/dynamic content remained. All 15 reflected cases had zero sampled atlas/final differences, but the gain was typically only 0.1–0.3 ms and some draw counts increased. **Disposition:** original comparison is evidence only; culling experiment rejected, not adopted.

### 595 — Upper bathroom wall shader

The census isolated a 14,424-index upper-wall portion of BathShell that consumed up to 7.03 ms in one viewpoint. Instead of broadly reclassifying materials, the exact already linked kind-53 program was admitted for that certified wall subset. Eleven native cases matched exactly: six target cases (one paid 14,424-index draw per admitted frame) and five controls. GPU p90 for the severe nonmirror witness was 10.29 / 4.37 / 10.29 ms; author reference at that camera was 3.18. **Disposition:** integrated behind independent actual warm and guard in 596. See [wall admission](src/desktop/game/render/ordinary478_guard.rs#L1324).

### 596 — Selected combined bathroom candidate

The final contribution combines the full expanded Room233 scene and native renderer with broad 593, upper-wall 595, lower-tile 597 and reflected-domain 598 proof families. The original standalone Windows materialization verified 408 entries and its launcher preflight verified 50 distinct cache seeds; the original executable was built and manually used. The source package in this contribution is a portable public workspace, not that byte-identical executable. Its scene restoration, build notes and omissions are in [README](README.md).

The main candidate keeps certified selected depth/color ownership and preserves original stock ordering outside the selected plan. Mirror specialization has its own exact source/material range and warm stamps. Existing unsupported profiles, missing receipts, absent warm acknowledgement, incompatible physical range or unexpected native state cannot be treated as paid candidate work. The direct framebuffer transaction has an explicit failure restore path; unrecoverable corruption suppresses presentation rather than displaying a broken buffer. See [main draw resolver](src/desktop/game/render.rs), [ordinary guards](src/desktop/game/render/ordinary478_guard.rs), [reflection pass](src/desktop/game/render/bath_mirror.rs) and [native frame handling](vendor/eframe-present-trace361).

A later strict-hidden carrier using this exact combined renderer reproduced actual warm acknowledgement and 27 recorded route states with two door actions (26 complete sets of four paint witnesses, final set three). It observed broad 593, wall 595, tile 597 and mirror 598 paid counters of 104, 44, 104 and 36. That separate executable did not present a visible window, did not establish final RGB parity across its entire route, and cannot demonstrate continuous ordinary gameplay. The archived real 596 sessions still contain long presentation intervals. The contributor selected this rollback point; no performance-based claim is made that it is universally faster than every later trial. **Disposition:** selected snapshot; unresolved performance and portability remain.

## Numbered components outside the selected build number

The 596 manifest explicitly includes the following private component proofs. Their numbers are engineering identifiers, not a claim that a later standalone release has been imported.

### 597 — Lower-tile family

Specialized the exact lower-wall dynamic-kind color domain, retaining 595's upper wall on all arms and preserving the logical depth ledger. Eleven native cases matched sampled output, with p90 examples 20.40 / 18.40 / 20.51 and 14.60 / 12.74 / 14.59 ms. One already-fast case had no improvement. **Disposition:** component selected for 596; not a separate delivered release.

### 597c — Lower-tile cache export

Exported and reloaded both exact native tile family binaries, one generic and one part-specific, verifying native schema and previous raster proof identity. **Disposition:** two of the six new 596 cache seeds.

### 598 — Reflected domain families

The small mirror culling gains in 594 motivated a material-domain approach instead. Specialized the certified reflected sections 44, 59, 70 and 113; kept original vertex source, mirror clipping, geometry and typed uniform behavior. Nineteen native cases matched reflected atlas and both final color/depth lanes. Mirror p90 6.15 / 3.41 / 6.19 and 5.81 / 3.46 / 5.81 ms. **Disposition:** selected component of 596.

### 598c — Mirror cache export

Exported and verified native reload of all four distinct reflected domain binaries. Along with 597c, this brought the prior 44 unique cache seeds to 50. **Disposition:** local 596 launch prerequisite; private binaries and proof bundles are excluded from the public contribution.

## Subsequent research (not shipped in 596)

The following records describe what was investigated after selecting the 596 source lineage. They do not change this contribution. The native-window capability identifiers also reuse 597 independently of the tile family.

| Identifier | Investigation and outcome |
|---|---|
| 597, 597b, 597c, 597d (hidden-default capability) | Initial hidden topology and pixel-format trials rejected before claiming capability. A later authoritative WGL predicate established a real hidden native default RGBA8/D24, MSAA2 target and matching backup topology without swap/present. This was capability only. |
| 597e (hidden ordinary carrier) | A borrow correction compiled; external window watchdog rejected the first carrier. No success claimed. |
| 597g | Corrected the feature-specific hidden window transport, confirmed actual default renderer warm/route witnesses without visible window or presentation (see 596 record). Not a public executable. |
| 599/599b | Bounded timing of first use, separating link/load and startup costs from steady frames. |
| 600 | Split HallShell and exact family diagnostic; small gain at one case, near-neutral elsewhere. No broad integration. |
| 601 | Extended ordinary trace instrumentation, not a renderer speedup. |
| 602/602b | Original apartment/new-room replay and actual opaque census; matched difficult bathroom cameras, not equivalent scene content. |
| 603–606 | Sofa, dining and hall shader family/domain trials. 605b showed timing gains but two hall color mismatches. 606 exact quality proof was narrower; not equivalent to continuous ordinary activation. |
| 607 | Ordinary candidate combined selected work; actual replay subsequently showed a systemic CPU regression and no paid new sofa outcomes during the captured gameplay. Rejected. |
| 608–610 | Hall/source-key and dining cache discriminators tested the cause of the regression and cache eligibility. |
| 611/611b | Guard admission A/B/A isolated repeated hot validation work; the 596 control is reported in [TIMINGS](TIMINGS.md). |
| 612–615 | Guard correction and 596-derived replay. 613 native hidden CPU p90 renderer submit improved from 6.669 to 3.434 ms in 18 settled cases after removing repeated filesystem checks. 614 investigated stock opaque draw costs; 615 was an ordinary internal package, not the chosen snapshot. |
| 616–619 | Closed-door and residual-depth investigation. 618 exact closed-door GPU p90 ranged 19.5–31.9 ms before, 11.6–17.4 ms after on eight cases; interior residual analysis identified toilet rendering. |
| 621–628 | Toilet and partial-door proof/integration variants. 621 narrow toilet proof changed target GPU p90 from about 23 to 19 ms; broadened ordinary CPU validation encountered regression. Controlled 627/628 A/B/A tests narrowed the question. |
| 629 | Initial motion test failed shadow parity; corrected v4 dynamic opening/closing had exact main/shadow/quality checks (opening GPU 34.14 / 14.44 / 34.56 ms; closing 38.58 / 19.00 / 38.96). Native motion, not ordinary display. |
| 630–632 | Combined exact candidate had inconclusive/failed CPU gate at 631. Interleaved 632 structural/CPU proof covered 23 poses with 1,725 held and 1,656 timed records; did not prove whole-apartment GPU or display improvement. |
| 633–635 | 633 query drain rejected. Ordinary 634 was compiled and played but the contributor still reported severe drops; later 635 separate GPU-only room sampling passed on 12 fixed cases. No new released baseline. |
| 636 | Actual worst five 634 camera witnesses replayed for opaque issue census. At one case, opaque was about 30.9 ms of 33.7 ms GPU total; two stock merged issues consumed about 9.2 and 7.8 ms separately. The adjacent sofa can be legitimately visible through the open doorway, so hiding that room blindly is not safe. |
| 637 | Seven matched native hallway positions compared 596 against 634 and back to 596; no consistent classified GPU gain or regression under the recorded work-matched controls. This does not rule out different ordinary pacing or a different camera. |
| 638 | Later exact stock issue split/depth proof prepared, not completed at this stopping point; no performance result or release. |

## Coverage and limitations

All integer labels 547–596 were reconciled against the existing history and retained notes. Identifiable records exist for 49 integer labels; 548 remains unknown. Of those records, 547 is only an executable and scope witness; 573, 575, 576, 578, 589 and 590 have component or preparatory evidence rather than an independent completed result. Distinct historical suffixes documented here: 557b, 558b, 559b, 560b, 563b, 564b, 566b, 574b, 576c, 583b, 590b and 590c. The 597/598 component identifiers and later research are counted separately. No number is treated as a validated release merely because a file or trial is retained.

These records summarize locally retained comparison, build and telemetry evidence. Raw machine-bound proof files are deliberately not distributed. For reproducible public testing, start with [README](README.md) and the [performance integration checklist](PERFORMANCE.md); the public build does not include the private cache and receipt environment.
