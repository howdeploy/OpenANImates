# Timing evidence · 596

## Original Windows executable

Three archived ordinary sessions matched the executable in the desktop shortcut by SHA-256. Each capture had one swap chain after matching the application and the process from the corresponding bathroom trace. The table uses positive PresentMon msBetweenPresents from time 10 s onwards. Percentiles use sorted index floor((n−1) × q). The rate is 1000 divided by mean interval. Dropped presents, pauses and transitions were not filtered out. The third trace includes exceptionally long gaps. These are submission intervals, not displayed FPS, steady traversal benchmarks or results of the portable build.

| Session | Intervals | p50 ms | p90 ms | p99 ms | Presents/s |
|---|---:|---:|---:|---:|---:|
| A | 6707 | 15.358 | 35.694 | 42.706 | 38.53 |
| B | 6524 | 14.756 | 35.643 | 38.700 | 37.50 |
| C | 689 | 14.900 | 27.841 | 1950.584 | 10.82 |

## Independent hidden replay

The following values come from the 596 control side of the later 611b comparison. The replay executable differs from the desktop executable. Each point uses settled holds, without the full presentation path. The cost column is the renderer measurement. These results cannot establish smooth motion, application FPS or GPU headroom.

| Case | Holds | CPU-side renderer wall p50 ms | CPU-side renderer wall p90 ms |
|---|---:|---:|---:|
| r50 | 24 | 4.45115 | 5.0848 |
| r235 | 24 | 4.2124 | 4.5484 |
| r366 | 24 | 4.7989999999999995 | 5.1584 |
| r410 | 24 | 4.6302 | 5.3534 |
| r523 | 24 | 4.82405 | 5.4647 |
| r858 | 24 | 4.3239 | 4.6431 |
| r859 | 24 | 4.75145 | 5.436 |
| r922 | 24 | 4.06385 | 4.9168 |
| r929 | 24 | 6.3487 | 6.6283 |
| r941 | 24 | 6.21205 | 6.943 |
| r945 | 24 | 6.3902 | 7.1184 |
| r957 | 24 | 6.4315999999999995 | 6.8836 |
| r961 | 24 | 6.27805 | 6.8599 |
| r969 | 24 | 6.5177 | 6.8558 |
| r1381 | 24 | 4.2447 | 4.8869 |
| r1666 | 24 | 5.5999 | 6.2227 |
| r1683 | 24 | 5.43295 | 6.1151 |
| r1736 | 24 | 5.61125 | 6.6128 |

## Selected historical native A/B/A measurements

These are **not fresh test results** for the published source. The underlying controls, capture configurations and selected draw states differ between rows. A measurement marked exact means the tested native sample lanes and specified route/atlas checks matched, not every possible game state. A/B/A reports stock / candidate / stock p90. No percentages or GPU phase quantiles are summed to predict gameplay.

| Trial | Configuration and metric | Stock A | Candidate B | Stock C | Quality and outcome |
|---|---|---:|---:|---:|---|
| 552 | Corridor, native GPU p90 (ms) | 15.809 | 15.170 | 15.878 | Exact sampled RGBA/D24; isolated family |
| 554 | Open bath, AF16 native GPU p90 (ms) | 25.091 | 20.089 | 25.110 | Exact sampled RGBA/D24; bath color family |
| 555 | Night mirror, AF16 native mirror p90 (ms) | 6.68 | 3.07 | 6.73 | Exact mirror/final sample lanes; isolated reflected program |
| 557b | Sofa, native GPU p90 (ms) | 13.102 | 8.361 | 13.092 | Exact native sample lanes; diagnostic per-draw CPU overhead |
| 560b | Living, integrated native GPU p90 (ms) | 16.47 | 13.37 | 16.54 | Exact opaque/final sampled colors here; three other kitchen views had original stock-glass color variation |
| 561 scratch | Corridor, native GPU p90 (ms) | 15.22 | 36.14 | — | Fault recovery and sampled quality passed; rejected due to three-copy cost |
| 562 | Sofa, one-backup native GPU p90 (ms) | 13.02 | 8.81 | 13.04 | Exact opaque/depth, 8 fault cases / 17 recovery or following frames verified |
| 572 | Vanity dark, native GPU p90 (ms) | 43.664 | 25.107 | 43.675 | Exact native RGBA/D24; mirror cost essentially unchanged |
| 579 | Tub closed, native GPU p90 (ms) | 13.98 | 8.47 | 14.06 | Exact samples; four added depth range targets |
| 582 | Vanity dark, combined main/mirror native GPU p90 (ms) | 43.742 | 22.952 | 44.015 | Exact reflected and final RGBA/D24 lanes |
| 588 | Entry, recorded root 1723, native GPU p90 (ms) | 39.530 | 24.656 | 39.530 | Exact sampled final and atlas; 12 paid candidate frames |
| 593 | Recorded root 2146, native GPU p90 (ms) | 42.87 | 24.52 | 43.24 | Exact native sampled parity; 29 cases; not ordinary 591 comparison |
| 594 culling | Recorded root 1098, mirror GPU p90 (ms) | 6.19 | 6.04 | 6.23 | Exact; rejected as insufficient improvement |
| 595 | Recorded root 2014, native GPU p90 (ms) | 10.29 | 4.37 | 10.29 | Exact; 14,424-index wall portion |
| 597 | Recorded root 1090, native GPU p90 (ms) | 20.40 | 18.40 | 20.51 | Exact; component proof included in 596 materialization |
| 598 | Recorded root 1098, native mirror GPU p90 (ms) | 6.15 | 3.41 | 6.19 | Exact; component proof included in 596 materialization |

### A sample of native whole-room profiling

Earlier fixed AF16, MSAA2 native measurements on the compact/kind 366-family rebase (before the later bathroom/range work), warm 60 and sampled 120 frames per view. These are phase GPU query percentiles at detached viewpoints, not ordinary traversal. Shadow preparation was effectively zero at the sampled settled states, not necessarily when doors/lights move.

| View | Total GPU p90 ms | Opaque GPU p90 ms | Mirror GPU p90 ms |
|---|---:|---:|---:|
| Sofa | 13.02 | 11.55 | — |
| Kitchen | 19.37 | 17.91 | — |
| Living | 17.06 | 15.72 | — |
| Corridor | 15.55 | 14.36 | — |
| Bedroom | 12.56 | 11.63 | — |
| Bath | 25.12 | 18.41 | 6.51 |
| Flight | 17.88 | 17.83 | — |

### Earlier ordinary presentation-mode split (559; separate executable)

One archived 559 session's post-10-s Independent Flip segment had 13,611 submitted and displayed frames, no dropped presents, displayed rate 67.55 frames/s and displayed p99 41.647 ms. Its separate Composed Flip segment had 884 submits, 451 displayed, 433 dropped, displayed rate 11.28 frames/s and p99 694.391 ms. All 36 displayed gaps above 100 ms were composed; 32 of these had measured GPUActive at or below 20 ms. This association does not establish the cause of compositor or focus behavior. The segment is not a comparable A/B baseline for 596.

### Original-author reference and follow-up research (not included in 596)

The original author's 594 native comparator replayed six world-space camera states with nominal 1080p, AF16, MSAA2, shadow 2048 and matched day/door state. The expanded room has different geometry and materials, so the timings cannot establish equivalent-work improvement.

| Recorded camera | Original author GPU p90 ms |
|---|---:|
| r1566 | 4.563 |
| r2014 | 3.181 |
| r2146 | 8.398 |
| r1770 | 4.909 |
| r1766 | 5.256 |
| r1098 | 9.201 |

For later 637 seven-pose matched GPU-only hallway comparison, the A/C controls were 596 and B was 634 in separate native test carriers. All seven cases passed their recorded work matching; some controls drifted enough to classify the result as inconclusive. No consistent candidate slowdown or speedup was classified. This comparison did not observe ordinary displayed frame pacing.

| Recorded camera | 596 A p90 ms | 634 B p90 ms | 596 C p90 ms |
|---|---:|---:|---:|
| r4605 | 14.716 | 14.763 | 14.688 |
| r4661 | 15.763 | 11.932 | 11.871 |
| r523 | 17.236 | 17.276 | 17.325 |
| r5707 | 12.889 | 12.900 | 12.911 |
| r5961 | 12.636 | 10.097 | 10.211 |
| r5965 | 11.612 | 11.258 | 11.273 |
| r6353 | 11.785 | 11.837 | 11.836 |

See [history of the actual component trials](HISTORY-547-596.md) and [remaining validation work](PERFORMANCE.md). The preceding native/ordinary measurements do not change the selected 596 rollback point, and no performance of a fresh public executable is asserted.
