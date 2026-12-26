# Renderer history: builds 425–546

[History index](HISTORY.md) · [Performance handoff](PERFORMANCE.md) · [Timing evidence](TIMINGS.md)

These are historical experimental identifiers, not consecutive releases. Dates: 23–24 December 2026. Source links point to the implementation areas in the **selected public 596 tree**, not to archived copies of every experimental build. Some archived variants were never compiled; others compiled but never produced usable measurements. Native proofs used explicit RGBA8/D24 per-MSAA-sample comparisons, generally at 1920×1080, 100% scale, MSAA 2× and AF16 unless otherwise noted. A/B/A brackets compare a candidate between two controls; times are milliseconds. GPU phase time, CPU time, callback rate and displayed frame intervals are distinct.

## Isolating the shared room shader (425–451)

The late bathroom additions to shared shaders coincided with a regression even in non-bathroom views. The first experiments isolated non-bathroom material domains while preserving original scene geometry. A later audit established that an early old-shader substitution was also affected by differences in runtime shader injection; it does **not** isolate the bathroom code alone. See [renderer](src/desktop/game/render.rs), [room vertex shader](src/desktop/game/room.vert) and [room fragment shader](src/desktop/game/room.frag).

### 425 — Rejected

Tried a separate non-bathroom shader with certified sofa, kitchen and dining geometry. Runtime source fingerprint did not match; actual rendering fell back to stock.

### 425b — Rejected

Repaired shader-rewrite anchors around runtime injections. The alias linked but was never selected by actual draw routes.

### 426 — Superseded

Remapped an existing sofa program to the isolated material path (257,112 indices). It actually drew 85,704 triangles per covered frame, but the first native proof encountered a default-framebuffer mismatch.

### 426b — Test-only

Forced the correct native scratch target for comparison. Three route snapshots matched RGBA and D24 exactly; the prior living-room speed gain was modest, not whole-room certification.

### 427 — Rejected

Attempted the same isolation for kitchen and dining sections in the generic program. All mixed ranges remained stock because no whole original range satisfied admission.

### 428 — Test-only

Split mixed draw ranges only at certified triangle boundaries; 614,922 candidate indices, 204,974 triangles, unchanged order. Native kitchen/dining snapshots matched; no corridor coverage.

### 428c — Rejected

Attempted exact proof-seeded timing after the presentation trace ended before its warm-restore receipt. The replacement runner stopped on a null error before launch.

### 428d — Test-only; not promoted

Corrected the runner. Kitchen GPU p90 was 22.26 versus 23.19–24.28 controls; living improvement was marginal and corridor tail worse.

### 429 — Test-only

Tested narrow base-part isolation. Only 372 indices were eligible; native comparison passed but coverage was too small for a meaningful result.

### 430 — Test-only

Extended isolation to the existing part-zero generic key; 83,259 indices, ordered split and exact day snapshots on three routes.

### 430c — Rejected

Seeded timing; control completed, candidate stopped during route validation. No full A/B/A result.

### 431 — Test-only

Broader named non-bath domain was drafted; separate base-only stock diagnostic measured 63.75 GPU p90 without normal specialists.

### 431b — Diagnostic only

Corrected native harness and compared stock/older shader in the base-only diagnostic: 63.75 to 51.36 GPU p90, matching PNG, no depth capture. This was not the optimized ordinary renderer.

### 432 — Historical playable baseline

Combined the proven sofa and kitchen/dining aliases. Day/night snapshots exact, 872,034 indices affected. OFF/ON/OFF GPU p90 kitchen 24.03/22.10/23.58, living 22.23/21.87/23.03, corridor 18.14/18.16/18.12. A historical playable build was launched and both aliases were actually admitted.

### 432c — Test-only

Proof-seeded A/B/A runner with exact two cache entries; no separate executable improvement claimed.

### 433b — Rejected

Added grouped actual-program timers and invocation counters; initial compile missed a shadow call site.

### 433c — Superseded

Corrected shadow-call signature, compiled, but launcher incorrectly required the older executable fingerprint.

### 433d — Rejected

Fixed executable provenance; native movement completed but counter capacity left incomplete data.

### 433e — Diagnostic only

Bounded asynchronous profiler completed three accepted samples per route. Kitchen highlighted 4.47 ms generic alias and 4.24 ms base WC program; living generic part zero 5.54 ms. These are sampled program groups, not total frame costs.

### 434 — Test-only

Specialised part 86 (kitchen) across ten existing whole ranges without extra splitting. Exact native day/night quality for 268,356 indices.

### 434c — Rejected for promotion

Seeded timing: kitchen p90 22.31 to 20.77, but other route lows worsened and final control failed.

### 435 — Test-only

Expanded part-zero branch to named non-bath domains. 720,096 eligible indices, day/night snapshots exact; full-route timing stopped at watchdog.

### 435b — Superseded

Manifest/build correction for the same materialized source; not a separate feature.

### 435c — Test-only

Proof-seeded runner confirmed day/night quality, but one timing route did not complete.

### 436 — Rejected globally

Introduced one-leg native route timing so watchdog/minimization failures could be separated. Living p90 21.84/21.37/21.86 and lows 26.75/34.70/24.25; kitchen regressed 22.88/23.63/22.54.

### 437 — Draft only

Planned ordinary admission of 435/436; not materialized after kitchen regression.

### 438 — Rejected

Restricted 435 to the living region and retained identical 432 fallback elsewhere. Exact day/night but living lows and tail regressed; no repeatable improvement.

### 439 — Rejected

Moved expensive shower/basin calculations into existing material guards; generated source referenced a variable outside the new scope, so stock fallback remained.

### 439b — Test-only

Restored basin tap scope while keeping safe shower/waste calculations conditional. Exact original geometry and native samples across 95 ranges.

### 439c — Rejected for promotion

Warm timing: living p90 21.46/21.35/21.92, effectively noise; no deployment.

### 440 — Rejected

Whole-frame phase profiler initially interfered with ordinary warm features through a generic QA flag.

### 440b — Diagnostic only

Corrected profiling activation and actual viewport check. Day opaque p90 was 19.52 kitchen, 17.43 living and 15.75 corridor; depth below 1.12, mirrors and shadows generally inactive on these routes. The main opaque pass became the measured priority.

### 441 — Diagnostic only

Material-kind census across 95 dynamic part-zero ranges (1,522,845 indices): kind 0 accounted for 659,751. Recorded homogeneous runs and added-draw cost without changing drawing.

### 442 — Rejected globally

Extended certified depth coverage, adding two draws; day/night pixels and depth exact. Living p90 21.62/20.11/22.51; kitchen lows fell despite similar GPU time.

### 443 — Rejected globally

Constant-kind shader for homogeneous kind-zero runs. Exact quality; corridor p90 17.95/16.59/18.01, but lows 29.39/21.08/28.98 and CPU p99 worsened.

### 443c — Test-only

Proof-seeded native timing runner used for the preceding comparison; no separate implementation.

### 444 — Draft only

Ordinary promotion draft of expanded prepass was parked after the kitchen tail regression.

### 445 — Rejected

Added a threshold of 600,000 selected depth indices. Turning the camera made kitchen and corridor exceed it, so this was not a reliable regional guard.

### 445b — Test-only

Added actual living-region membership as well as index threshold. Exact day/night and fallback; living GPU benefit, kitchen p99 slightly outside acceptance despite no added depth.

### 446 — Test-only; not promoted

Restricted kind-zero substitution to whole original homogeneous spans, avoiding draw fragmentation. Corridor p90 18.00/17.69/18.02; no meaningful global result.

### 447b — Historical playable test

Short-circuited region selection outside living room, preserving ordinary fallback. Day/night exact. Full route living tail failed threshold; independent targeted repeat p90 21.61/20.16/22.30 passed. Historical test launcher with rollback to 432 was used; no all-room promotion.

### 448 — Rejected

Tested conservative wardrobe/desk occlusion census; initial source admission failed before collecting candidates.

### 448b — Superseded

Corrected a runner fingerprint typo, but actual scene eligibility still failed.

### 448c — Diagnostic only

Corrected diagnostic eligibility. No hidden candidates on kitchen/living routes; 16 corridor samples identified potential coverage up to 366,166 triangles. No geometry removed.

### 449 — Rejected for promotion

Actually skipped certified hidden wardrobe and desk sections in main pass. Day/night exact with combined roles; corridor triangles fell 20.7%, but GPU p90 18.07/18.05/18.13 was unchanged and low/tail tests did not justify promotion.

### 450 — Diagnostic only

Census of sparse planar depth candidates ranked projected area and index cost. Only 13.8% of full depth additions were planar; independent unique screen coverage was not demonstrated.

### 451 — Draft only

Draft to specialise indirect lighting mode was stopped: an earlier equivalent test saved only about 0.49% GPU.


## Cost attribution, alternate compilation and coverage (452–480)

Shader groups were measured first rather than assuming that shadow or mirror work caused all GPU cost. Review [phase instrumentation](src/desktop/game/render/phase277.rs), [performance counters](src/desktop/game/render/perf.rs), [coverage](src/desktop/game/render/coverage466.rs), [coverage follow-up](src/desktop/game/render/coverage467.rs), [sample comparison](src/desktop/game/render/uniform_depth367_sample.rs) and [program cache](src/desktop/game/render/program_cache335.rs).

### 452 — Superseded

Created fixed-camera 432 diagnostic matching author sofa pose, 1080p, AF4, MSAA2 and requested shadow 2048; runner initially failed executable check.

### 452b — Rejected

Timing completed but the actual allocated shadow size and post-run eligibility were not verified; directional numbers only.

### 452c — Diagnostic only

Verified actual 2048 shadow allocation and native profile. Current GPU p90 14.48 versus author 11.08; scene contents, presenter and sample duration differed. Measured GPU gap ~31%, not identical gameplay or FPS.

### 453 — Rejected

Source-only alternate branch ablations; first compile failed on a lifetime syntax error.

### 453c — Diagnostic only

Fixed compile; individually disabled diffuse/shadow/reflection contribution in the same actual part-zero shader for counterfactual measurements. Opaque p90 effects about 1.17/0.44/0.72 ms. These intentionally alter pixels, not proposals to remove features.

### 454 — Diagnostic only

Separated material and late shading counterfactuals; late group saved ~1.28 ms at most, material reset did not help. Confirmed actual driver exposes ARB_gl_spirv and binary format 0x9551; no SPIR-V draw yet.

### 455 — Diagnostic only

Exported exact linked route vertex/fragment sources and checked the program-interface-query capability.

### 456 — Rejected

First offline explicit-binding transformation failed because a local name was reserved.

### 456b — Test-only

Reversible identifier rename and explicit location map compiled and validated both unoptimized SPIR-V stages offline; 216 map names and 462 uniform locations. No native link or speed claim.

### 457 — Test-only

Native driver linked both stages; all 115 active resources mapped, sampled uniform elements and 13 samplers read back, prior program restored; no draw.

### 458 — Rejected

Same-frame SPIR-V substitution rejected before drawing (113 stock vs 115 active candidate uniforms).

### 458b — Diagnostic only

Schema-only inspection identified two extra active variables, bathScreen2 and bedMotion, without relaxing the gate.

### 458c — Superseded

Explicitly populated these two unreachable variables from actual frame state; uniform copy passed, native source framebuffer gate failed.

### 458d — Rejected

Corrected scratch target; 28,116/28,136 RGB pixels changed across two sample lanes, maximum 74, despite exact depth and alpha.

### 459 — Rejected

Mapped GLSL text control compiled, but incorrect AF4 check blocked AF16 native proof.

### 459b — Test-only

Corrected profile gate. Mapped GLSL text exact over 27 draws, 486,096 indices, 113 uniforms and 13 samplers. The explicit-location transform itself was not the SPIR-V color mismatch.

### 460 — Rejected

SPIR-V scratch A/B/A timing showed the alternative was 2.14–2.90 ms slower than stock across five settled samples, in addition to 458d's color mismatch. Stopped this alternate compiler path.

### 461 — Draft only

Drafted material visibility census before selecting high-pixel-coverage domains.

### 461b — Diagnostic only

Actual sample-visible material census on three routes. Living target covered about 864,095 MSAA samples, kind 0 ~38%, kind 54 ~32%; visible counts are lower bounds, not invocation or timing attribution.

### 462 — Diagnostic only

Ideal final-depth oracle isolated avoidable expensive color invocations; all three day routes matched native A/B/C, but scratch timing excluded the cost of constructing depth. Living stock 31.9–42.7 versus ideal 6.1–6.7 ms; kitchen and corridor showed similar reserve.

### 463 — Diagnostic only

Instrumented startup separately from steady rendering. Exact native instrumentation run completed; no startup speed claim.

### 464 — Test-only

Specialised six certified shell material ranges (129,420 indices, kinds 0/2/52), removing 182 unreachable predicates; day/night six route proofs exact.

### 464b2 — Test-only

Actual live same-range A/B/A. Corridor p90 17.88/16.54/18.08 day; kitchen neutral and living modest. Not universal benefit.

### 465 — Draft only

Small finish lookup diagnostic prepared; no independently accepted runtime evidence retained in the reviewed records.

### 466 — Rejected

Tried depth-only coverage program with actual original vertex and fragment coverage logic, but unsupported attributes/final output and issue usage mismatch blocked proof.

### 466b — Test-only

Corrected typed route accounting and retained stock coverage fallback for unsupported depth-writing programs. Six native frames matched full RGBA/D24 with actual coverage and color EQUAL pass. Scratch depth plus color 8.82–10.14 vs stock 32.3–42.8 ms; CPU depth work 7.3–11.1 ms.

### 466c — Draft only

Prepared private source/driver-keyed coverage program cache; no separate runtime result established.

### 467 — Test-only

Mirrored actual stock uniform setters on CPU instead of repeated driver getters. Native scratch proof exact; depth+color 8.55–10.33 ms vs stock 31.43–42.93, CPU depth 4.66–7.28 ms, still costly.

### 469 — Rejected

Native live coverage path with private exact program cache; cache seed passed, then actual target proof rejected.

### 469b — Superseded

Verified actual default/backup sample-lane correspondence and restoration, but unsupported live GL state blocked quality.

### 469c — Rejected for promotion

Corrected native live proof, exact main quality; GPU p90 22.08/14.17/22.27, but CPU p90 7.36/14.17/7.37 and lows worsened.

### 470 — Diagnostic only

Actual avatar caster/color phase census: upload around 0.408 ms GPU, caster blend ~0.1 ms; many tiny blend ranges, but not primary GPU bottleneck.

### 472 — Test-only; foundation for guarded ordinary trials

Reduced CPU issue overhead in the real coverage path. Exact native proof and actual A/B/A; living p90 22.14/13.12/22.18, CPU 7.31/9.02/7.06, tail still not universally acceptable. Kitchen/corridor measured separately.

### 473 — Source trial

Startup workspace changed app/reload/program cache and window integration; independent accepted startup benefit not established.

### 474c — Rejected

Compiled isolated actor caster grouping experiment; candidate not active in native proof.

### 475 — Test-only

Tested dense/dirty CPU uniform path over 472. Initial timing invalid due external load; later idle retest GPU p90 22.78/13.15/22.27 compared the whole MAIN path, not isolated 475.

### 476 — Diagnostic only

Separate real phase census of paid main path on living, kitchen and corridor; diagnostic timestamps, not ordinary display proof.

### 478c — Rejected

Guarded ordinary coverage prototype failed compile due an extraneous source token.

### 478d — Superseded

Compiled, but ordinary guard rejected internally generated start/texture settings; stock fallback worked.

### 478e — Superseded

Allowed exact required room-start and texture settings; true warm path started, but window integration refused the private path and no real GPU fence acknowledgement occurred.

### 478f — Test-only

Corrected private-slot fence eligibility while retaining actual GL fences. Thirteen warm fence stages, linked programs and native backup restoration verified; navigation proof incomplete.

### 479 — Diagnostic only

Corrected baseline runner and exercised wardrobe open/partial/closed states in both directions with exact native snapshots. No culling applied.

### 480 — Diagnostic only

Sparse actual color issue profiler collected 704 samples across 94 groups; two large base ranges stood out. Recorded individual issue costs, not additive frame time.


## Ordinary route instrumentation and CPU geometry (482–500)

The intermediate GPU gain did not automatically improve presentation. The renderer, avatar pose, pack and application/update phases were measured separately. Review [ordinary guard](src/desktop/game/render/ordinary478_guard.rs), [dynamic route](src/desktop/game/dynamic418.rs), [avatar rig](src/desktop/rig.rs), [garment fit](src/desktop/garment_fit.rs), [surface GL](src/desktop/surface_gl.rs), [frame](src/desktop/frame.rs) and [window integration](vendor/eframe-present-trace361/src/native/glow_integration.rs).

### 482 — Diagnostic only

Packed whole-range hotspot certificates derived from actual startup arrays, rather than assuming triangle labels imply shader eligibility.

### 483 — Rejected for promotion

Closed wardrobe culling preserved open fallback; six exact native frames, removed up to 254,521 triangles. Actual A/B/A showed modest GPU and mixed frame-rate results.

### 484 — Superseded

Automated collision-route proof with actual ordinary path and no external keyboard simulation; 18 native frames matched, but asset-readiness receipt absent.

### 484b — Test-only

Corrected private asset-readiness gate; all 18 scripted native quality cases passed.

### 485 — Rejected for promotion

G1 shader domain removed 323 unreachable conditions over certified whole ranges; seed and six native samples exact. GPU p90 17.09/16.06/17.21, but lows/tail worsened.

### 486 — Rejected for promotion

Controlled ordinary three-route A/B/A, exact native quality and actual paid work. GPU p90 kitchen 20.84/15.57/20.93, living 16.18/10.61/16.23, corridor 10.58/8.73/10.52. CPU submission increased; actual callback intervals and lows did not establish better pacing.

### 487 — Test-only

G2 certified adjacent shader domain: 95,040 triangles, exact six native snapshots and two actual substitutions. Kitchen p90 16.20/15.79/16.16 only; no meaningful tail improvement.

### 488 — Diagnostic only

Instrumented real ordinary timeline. UI p90 16–18 ms, swap ~0.08 ms; bimodal UI duration suggested pose cadence, not simply swap wait.

### 489 — Diagnostic only

Due-vs-cached pose counters confirmed the 16 ms bimodality. Due app p50 ~16 ms versus cached ~0.45 ms; rig p90 10–10.48 and nested geometry 5.82–6.65 ms.

### 490 — Rejected

Tested viewport/context-reuse option; stock proof completed but candidate lost foreground/viewport eligibility twice. No quality or timing conclusion.

### 491 — Superseded

Deeper avatar timing instrumentation first failed compile on a large array lacking required Default implementation.

### 491b — Diagnostic only

Split counters into supported tuple fields. Three actual 320-frame legs per arm: garment p90 5.35–5.57, pose 10.11–10.24, solid pack 3.02–3.22, total pack 5.82–6.30 ms. Identified real CPU costs.

### 492 — Draft only

Asset audit found seven external/shared atlases rather than embedded GLB textures; proposed RGB8 alpha-safe storage comparison. No runtime gain established.

### 492b — Source trial

Added proof-only cross-format guard; actual comparable native quality and speed not established in reviewed evidence.

### 493 — Test-only

Isolated asset-loading/compact scene candidate built. Lossless GLB compaction separately removed 70,034,264 bytes and retained all 11,474 primitive roles/10,610 live views; this is disk/startup scope, not steady GPU improvement.

### 493c — Rejected

Stricter source candidate compiled but controlled run stopped before scene verification on window eligibility; no compact-scene runtime result.

### 494 — Superseded

Current-pose packed geometry candidate first failed syntax check.

### 494b — Test-only

649 actual geometry verifications matched current pose; attempts to time ordinary route failed window eligibility.

### 495e — Test-only

Exact same-pose garment prefix reuse returned 3,248 verified calls, saving 43 query prefixes without cross-pose reuse. Garment p90 improved ~18–23%, whole frame remained mixed.

### 496b — Test-only

Same-pose nearest-contact memoization; 216,734 exact hits of 809,883 queries (~26.8%), garment p90 ~28–30% lower. Ordinary pose cadence differed across controls; no stable pacing improvement established.

### 497 — Test-only

No-window packed CPU proof over 224 paired actual poses, seven states; net including certification pack p90 6.17 to 4.64 ms, exact faces and indices.

### 498 — Test-only

Parallel same-frame garment work: 720 timed poses, 792 paid batches, contact fallback retained. CPU p99 13.22/10.65/12.08 ms across A/B/A.

### 499 — Test-only

Integrated paid MAIN, pack reuse and nearest memo. Eighteen native comparisons exact, real routes exercised. Directional GPU gains and improved pack/pose CPU, but no universal ordinary acceptance.

### 500 — Test-only

No-window combined full CPU simulator with 224 paired real poses; p90 17.81 to 15.43 and p99 20.02 to 18.22 ms.


## Resident avatar buffers and actual offscreen proof (501–542)

The two broader experiments were to restore a lighter non-bathroom shader path and retain static avatar data on GPU rather than repeatedly expanding all face data. The legacy shader sources in [vertex](src/desktop/game/radical501_257.vert) and [fragment](src/desktop/game/radical501_257.frag) were already used by the earlier non-bathroom experiment; this was not a clean upstream renderer replacement. For the second path, see [GPU skin](src/desktop/gpu_skin.rs), [surface skin](src/desktop/surface_skin.rs), [rig](src/desktop/rig.rs), [surface GL](src/desktop/surface_gl.rs), [domain selector](src/desktop/game/render/domain521.rs) and [domain shader](src/desktop/game/render/domain521.glsl). The avatar is absent from the later room-only validation; these records are historical, not an assertion that all avatar optimizations are enabled in 596.

### 501 — Source trial

Prepared old-257 shader for certified non-bathroom ranges, preserving original current shaders for unsupported ranges. Offline verifier linked after a verifier-only reserved-name change; not a new shader algorithm.

### 502 — Test-only

Resident geometry plan: 26,920 of 35,334 triangles, 21,782 vertices, 436 joints. 144 exact no-window pose comparisons and CPU packet/picking evidence; float upload data reduced ~67%, GPU raster unproven.

### 503 — Draft only

Invisible WGL capability path drafted, without actual native raster proof.

### 504b — Historical prototype

First combined executable compiled; selective non-bathroom aliases and resident geometry with current CPU picking/fallback. Both required actual runtime validation.

### 505 — Test-only

Expanded certified G1/G2 union to 152,287 triangles and removed 295 unreachable comparisons. Compiled offline; renderer compatibility still needed native proof.

### 506 — Test-only

Tested reconstruction of full current CPU faces before omitting unnecessary expansion; required current frame rather than stale interaction data.

### 506d — Test-only

Verified 192 paired real poses, 166 resident cases, exact 1,008 interaction hits, and 26 contact fallbacks.

### 507 — Test-only

Combined resident 502 and parallel garment 498 CPU-only: 240 frames, 230 jointly paid, exact packet/picking; p99 21.45/17.98/20.78.

### 508 — Historical playable test

Manual experimental build; actual session showed legacy aliases used by living/generic/sofa ranges, not every proposed domain. No matched ordinary FPS or native parity. See [manual telemetry](src/desktop/game/render/manual_perf508.rs).

### 509 — Reverted in 531b

Added legacy alias for existing part-zero kind-three intersection (630,276 indices), with bounded manual telemetry. Later wardrobe proof rejected its visual behavior (530b).

### 510 — Test-only

Deferred omitted CPU-face expansion until exact current-pose interaction required it. 384 poses, 358 covered, 2,016 exact queries; p99 stock/hybrid/deferred 21.99/19.01/14.64 ms.

### 511 — Historical prototype

Compiled combined 509 and 510 manual candidate, preserving same-frame materialization and fallback.

### 512 — Historical guarded prototype

Guarded CPU proof and UV fallback. Independent 384/358/2,016 repetition exact; p99 19.51/17.23/13.78. No native raster or ordinary FPS evidence.

### 513 — Rejected for promotion

Combined CPU parallel and deferred fit yielded p99 23.67/20.59/14.42/13.78 across four variants, but max worsened relative to deferred-only. First hidden native fixture failed because exact MSAA pbuffer pixel format unavailable.

### 513c — Test-only

Compiled private offscreen test binary; compilation alone created no context or window.

### 514 — Rejected

Used basic context carrier plus separate exact MSAA FBO; selected renderer did not match target hardware.

### 515 — Superseded

Added GPU preference exports to the test binary; selected actual target GPU, but known invisible driver windows failed strict topology gate.

### 516 — Superseded

Audited driver-owned invisible windows, calibrated exact native 1080p MSAA2 samples; actual postdraw blend state rejected before raster comparison.

### 517 — Rejected

Normalized readback state without altering visible blending. Candidate differed by 21 RGB sample pixels (maximum 1); depth and alpha exact, stock repeat missing.

### 518 — Diagnostic only

Completed A/B/C and teardown; stock A/C itself differed by 24 RGB sample pixels, depth exact. No tolerance introduced.

### 519 — Diagnostic only

Added real stock warm pass and exact seed restoration; stock still had minor RGB variation.

### 520 — Test-only

Diagnostic GPU timing, 24 samples/arm with same fixed scene and exact issue roster: median 29.76/24.34/29.70 ms, about 18% lower. Not a full visual or display proof.

### 521 — Superseded

Integrated exact typed domain admission into original LEQUAL path with coverage helpers; first compile not run because known QA condition required correction.

### 521b — Test-only

Two real normal issue ranges, 456,861 indices, 414 typed uniform elements verified; dirty-only updates 414 then zero. Candidate exactly matched one stock control, but stock repeats differed. Actual GPU median 29.66/24.29/29.67.

### 522 — Superseded

Manual actor-absent experimental compile; window integration omitted its flag, not launched.

### 522c — Historical prototype

Corrected manual flag; explicitly actor-absent GPU admission only. Whole actor/world acceleration not proven.

### 523 — Rejected

Installed actual avatar and resident data, but face-omission eligibility assertion failed before raster.

### 524 — Rejected

Corrected real fixture eligibility. Both world and avatar optimization paid, but candidate native D24 differed in ~26,700 samples per lane, with RGB maximum 83.

### 525 — Diagnostic only

Six-arm factorial experiment isolated the depth error to avatar GPU skin arithmetic, not world shader. CPU/GPU operation ordering was mathematically similar but not raster-float exact.

### 526c — Test-only

Used current CPU-computed sidecar positions/normals with resident immutable indexing rather than alternate GPU skin arithmetic. Expanded 24 lanes bitwise exact; native caster and main D24 exact, minor RGB differences remained.

### 527 — Test-only

Actual actor-present room-only timing: median 31.86/26.51/31.83 ms, ~17% lower. Real CPU actor included; no ordinary present proof.

### 528 — Test-only

Both resident sidecar and world shader paid on real avatar. A/B RGBA/D24 exact, caster exact; stock A/C had 14 RGB sample differences up to 1, so strict global quality gate remained unmet.

### 528t — Test-only

Actual combined native 24 samples/arm median 31.83/26.22/31.85 ms (~17.7%); no presentation measurement.

### 529 — Historical prototype

Guarded manual sidecar build compiled; CPU proof over 384/358/2,016 matched, p99 19.61 to 14.50. Native example exact to one stock but strict repeat gate unresolved.

### 530 — Rejected

Native wardrobe kind-three comparison stopped on historical shader source digest before any image comparison.

### 530b — Rejected

Correct historical source comparison rejected: 4,485/4,535 RGB pixels changed (max 28/21), depth exact. Legacy shader lacked present wardrobe cotton/twill/plaid/cuff/basket and fiber/grain treatment.

### 531 — Test-only

Direct lazy materialization into destination buffer, 358 proof cases exact. Materialization p99 7.58 to 4.11 ms; ordinary preparation p99 15.09 to 14.15.

### 531b — Historical prototype

Manual compile combining direct materialization and disabled rejected 509 alias. Preflight only.

### 532 — Test-only

Overlapped four actual fitting tasks, exact 384 poses, 358 covered, 2,016 interactions and 24 lanes; CPU prep p99 17.18 to 14.40, active-contact fallback unchanged.

### 533 — Diagnostic only

Three-camera real opaque issue census. Kitchen generic part86 range 326,535 indices p50 9.05 ms (about half sampled issue sum); bedroom slider part6 17,028 indices p50 4.95 ms (also ~49%). Identified two substantial targets, not additive frame time.

### 534 — Historical playable test

Combined CPU prototype first failed when a merge corrupted non-ASCII asset names; ordinary executable was built after correction and actually played. Actor paths paid, but world-domain guard rejected mesh layout and resident fallback remained frequent. It did not validate stable display FPS.

### 534b — Test-only

Preserved original UTF-8 names in the combined CPU proof. 384/358/2,016 exact; p99 stock/529/combined 17.95/12.92/10.01 ms; contact fallback still ~18 ms.

### 535 — Rejected

Verified physical appended depth index layout (9,710,217 + 1,607,967), real resident caster/room issue admission; seven independent RGB samples not explained by stock repeat variation.

### 536 — Rejected

Morph-expression fallback test did not reproduce actual missing 2,338 triangles; stopped without claiming fix.

### 536b — Test-only

Twelve actual expression mappings reproduced the missing spans, recovered complete 26,920 triangle plan, exact current interactions. CPU morph prep p99 20.09 to 11.89 ms; no raster result.

### 537 — Diagnostic only

Factorial native append/actor/world proof: candidate factors matched each other; one stock repeat still differed slightly. Prior 535 independent mismatch retained; no strict global quality claim.

### 538 — Draft only

Drafted native expression fixture with blink and mouth variants; no accepted run in reviewed evidence.

### 539 — Draft only

Proposed physical-layout timing after 537; deferred in favor of actual large opaque issues.

### 540 — Rejected

Current-source whole-draw assembly 86/6 specialization (not old legacy shaders). Hidden run timed out during setup before second pose; kitchen small RGB differences unresolved.

### 540c — Test-only

Single-pose harness separated cold setup from timing. Kitchen target-only p50 8.48/3.95/7.87 ms, substantial; bedroom proof RGBA/D24 exact for original 17,028-index range.

### 540d — Test-only

Target mask and pre-depth/post-depth verification: kitchen target's color, alpha, coverage and D24 exact; final full frame residual remained. Verified private candidate binary export/reload only.

### 541cache — Test-only

Bedroom-only driver binary carrier, exact source/interface cache reload; no raster claim from cache itself.

### 541c — Rejected

Actor-inclusive native part86 proof: target masks exact, whole frame RGB not exact; initial bedroom fixture fell back because rear standing matched overly broad seat guard.

### 541e — Test-only

Bedroom actor-inclusive full raster/caster/masks exact. Kitchen residual localized after transparent rendering, with stock repeats also varying. No kitchen global proof.

### 541f — Test-only

Rear standing avatar proof, actual 26,920 omitted and part6 paid; full native sample comparisons and caster exact. Prior CPU rear p99 18.29 to 10.12 ms on 176 poses, 944 exact interactions.

### 542 — Draft only

Drafted guarded bedroom-only manual integration after exact native fixture; not independently launched.


## Ordinary rear-view acceptance and baseline recovery (543–546)

See [assembly admission](src/desktop/game/render/assembly541.rs), [ordinary guard](src/desktop/game/render/ordinary478_guard.rs) and [program cache](src/desktop/game/render/program_cache335.rs). A successful hidden fixture or a linked binary is not sufficient: the ordinary renderer must actually admit the optimization and issue the paid draw during gameplay.

### 543 — Rejected ordinary test

Bedroom part6 and rear-standing manual test compiled and actually ran. A literal proof digest typo blocked bedroom alias admission. Resident actor omission occurred, but GPU p99 ~26.9 ms, without actual part6 optimization.

### 544 — Rejected ordinary test

Corrected digest and exact source pin. Two ordinary sessions admitted caches but paid zero part6 draws, so the original performance goal remained unmet. Recorded GPU p90 about 16.6–17.7 ms in pooled other-room samples, not matched author parity.

### 544glass — Diagnostic only

Native unchanged stock microwave transparency diagnostic identified 8/13 RGB sample differences up to 1; alpha/D24 exact. This does not prove every later residual originated in glass.

### 545 — Test-only

Author/current native baseline project: recovered historical compact/kind 366 path rather than assuming old legacy replacement equivalent. Native fixed sofa 1080p/MSAA2/AF4 bracket GPU p90 16.50/12.77/16.38 ms with exact A/B/C render comparison; A and B/C binaries differed by a candidate-specific verifier correction, linked control shaders matched. This later evidence informed the 551 rebase.

### 546 — Test-only

Native no-actor and shader-family proof series for actual kitchen part86 and bedroom part6. The fixture results below fed later room-only 549 admission attempts; that ordinary path still paid zero until subsequent warm-gate work.

### 546family545 — Test-only

First native family fixture stopped on duplicate GLSL version declaration before actual assembly comparison. Ordinary use was not established.

### 546family545b — Test-only

Revised family fixture completed four remaining views in one native context, avatar absent. Kitchen partial-night target opaque, alpha and depth exact, but full RGB failed; bedroom open-day, closed-day and partial-night all full A/B/C exact. Actual paid part86 once (326,535 indices), part6 three times (51,084 indices); no ordinary promotion.

### 546noactor — Test-only

Room-only fixture completed two of six requested views (kitchen open-day/closed-day): actual paid, opaque/alpha/depth exact, full RGB not exact. Night partial-view fixture rejected before adjudication; no complete suite or actor-present certification.


## Coverage and interpretation

No independent substantive records were recovered for integer identifiers **468, 471, 477 and 481**. For 433, 447, 474, 478, 495, 496, 504, 526 and 541, the available evidence concerns specifically identified suffix variants rather than an independent unsuffixed release. The review includes the substantive suffixed variants instead when recoverable. A missing identifier is not evidence that work did not occur.

In particular, do not add timings for separate shader aliases, phase samples or CPU kernels to estimate frame time; these experiments overlap. The final public tree contains guarded renderer, sample, cache, allocation and avatar implementation areas, but the private proof launchers and their receipts are not distributed. Refer to the [596 stopping point](PERFORMANCE.md#precise-stopping-point-596), [actual timing scope](TIMINGS.md) and [build instructions](README.md) before interpreting historical wins as active public functionality.
