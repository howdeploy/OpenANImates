# Apartment development history

This is a review index for the historical apartment work through the selected 596 source snapshot. The numbered entries are **engineering identifiers, not 596 validated releases**. They describe review packages, independently built executables, source-stage revisions, native test variants, corrections, rejected experiments and unresolved evidence. The selected contribution and its build instructions are in [README](README.md). For the room walkthrough use [CHANGES](CHANGES.md); for renderer decisions, tests and remaining work use [PERFORMANCE](PERFORMANCE.md) and [TIMINGS](TIMINGS.md).

## Read by phase

| Chapter | Integer identifiers located / possible | Distinct classified records | Review focus |
|---|---:|---:|---|
| [02–73: furniture, lighting and first interactions](HISTORY-02-73.md) | 72 / 72 | 73 | Sofa, furnishings, room joins, graphics settings, curtains, weather, early kitchen and shower |
| [74–150: kitchen, interaction and digital surfaces](HISTORY-74-150.md) | 77 / 77 | 77 | Appliances, food, recipe UI, aiming, inventory, free placement, guest paths, phone and desktop capture |
| [151–267: bedroom, storage, entry and bathroom](HISTORY-151-267.md) | 114 / 117 | 114 | Wardrobe, materials, focus, access, water, glass, controls, persistence and audio |
| [268–424: renderer profiling and core experiments](HISTORY-268-424.md) | 148 / 157 | 151 | Geometry, shadow work, shader cost, CPU pose, native quality, cache and presentation |
| [425–546: shader and actor experiments](HISTORY-425-546.md) | 118 / 122 | 178 | Main pass, shader isolation, coverage, resident geometry, CPU/GPU trials and parity |
| [547–596: guarded integration and selected rollback](HISTORY-547-596.md) | 49 / 50 | 61 | Native program families, warm-up, doors, bathroom, mirror and 596 admission |
| **Total through 596** | **578 / 595** | **654** | Records include known provisional or rejected work, not just completed releases. |

The final chapter also identifies 597/598 component proofs included by the 596 materialization and separates subsequent research through 638 from the shipped snapshot. Those later records **are not counted** above. The [historical 49-point bathroom review](BATH-247.md) is translated in full; it records candidate 247 rather than current acceptance.

## Coverage and evidence ledger

| Range | Evidence and disposition accounting |
|---|---|
| 02–73 | 68 evidence-backed historical review packages/candidates; 02 audit only, 42 donor-stage investigation, 47 preview, 53 compiled candidate without ordinary acceptance. One separately recorded rejected 70 LOD trial. |
| 74–150 | 72 ordinary numbered stage/executable packages; 92, 94, 96 and 124 source/test-only; 148 separately identified diagnostic binaries rather than an ordinary release. Superseded and rejected subvariants are explained under their own stage. |
| 151–267 | 100 attributable topic/evidence records (not all verified independently), 13 with separately unproven outcomes, and 245 source-stage only. Earlier B2/B3, Final, Full/Complete and Draft variants remain named within their records. |
| 268–424 | 86 verified historical results, 35 provisional investigations and 30 rejected records, including three separately identified suffixed variants. 383 is an index label without an independently attributable change and 424 is a stopped draft. |
| 425–546 | 178 uniquely labeled records: 28 diagnostic-only, 11 draft-only, 3 source trials, 48 rejected across scope-specific classes, 1 reverted, 16 superseded, 61 test-only records including a foundation and unpromoted tests, and 10 historical playable/prototype records. See individual headings for the exact disposition rather than interpreting these as acceptance. |
| 547–596 | 49 historically supported integer records, including one executable/scope witness and six component or preparatory records without an independent completed outcome; 12 separate in-range suffix entries. 548 is explicitly unknown. |

The categories differ in scope because surviving records differ in type. A test-only record can also have a genuine measured result, and a built executable can have an unresolved defect. Counts therefore describe **documentation coverage**, not functionality, release count or a cumulative speedup. Source links point to the selected public tree or the closest surviving subsystem, rather than pretending that every historical revision remains in Git.

### Gaps and corrections

No attributable milestone was recovered for **243, 244, 246, 286, 287, 333, 341, 392, 399, 400, 401, 408, 468, 471, 477, 481 and 548** (17 integer gaps). The chapters identify the evidence examined and any relevant predecessor or replacement. These are gaps in the reviewed evidence, not proof that no work took place. Build 383 is recorded separately as a label-only investigation.

The initial history contained 392 distinct numbered bullets, including 74 generic “development build” entries. All 392 numbers are reconciled with a record in these chapters; every generic entry has a topic or an explicit evidence limitation. The expanded index locates 186 additional integer identifiers. The prior inference of a numbered build from the upstream reference-like label `Author1936f48` is invalid: it denotes the original comparison reference, not a build number. A genuine and distinct 193 stage is independently established by its own geometry, room, and build evidence. No duplicate count is assigned to the reference.

The comparison helper examined 200 available candidate snapshot pairs (72 numeric keys and 128 named variant keys). Its predecessor guesses and symbol extraction were navigation aids, not proof of sequential releases; deleted-only paths could be omitted. The [actual file comparison](FILES.md) separately covers the 388 selected files against both upstream references, with different membership despite identical category totals.

## Review and integration boundary

- The initial furniture and interaction checks belong to earlier historical packages. The current public workspace is independently buildable, not a binary drop or a complete historical archive.
- Controlled native shader, CPU, and GPU experiments must be distinguished from ordinary displayed frame time. Several candidate reductions failed color/depth parity, produced no gain, or worsened another route. Do not add isolated timing savings together.
- The selected 596 snapshot still needs cold-start, door transitions, mirror and opaque pass, cache portability, actual input/media, live avatar and cross-platform graphical acceptance. See [LINUX.md](LINUX.md) for the native Linux checks. Stable 144 FPS has not been demonstrated.
- Original private comparison artifacts are not attached. Public code, build instructions, asset credits, documented measurements and source links support review without distributing machine-specific records.

[Back to the build guide](README.md) · [Room walkthrough](CHANGES.md) · [Engine integration checklist](PERFORMANCE.md) · [File comparison](FILES.md) · [Asset provenance](CREDITS.md)
