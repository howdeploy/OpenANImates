# File and symbol review

Paths are relative to the standalone build. Each entry compares file contents to the corresponding path in the upstream game-room tree. The first comparison uses the historical branch point 1936f48. The second uses e031ede, which also contains subsequent upstream work. A difference against the second column alone is not a contribution. The parent project remains intact.

The scene entry refers to the reconstructed GLB. Generated documentation and distribution wrappers are outside this comparison. Text comparisons ignore line endings. Expand a file to inspect named functions and types that differ from the historical source. Line numbers refer to the published copy. Changed anonymous blocks, constants and other edits are covered by the file links. A missing name may indicate a rename.

The selected comparison set is frozen to the initial 596 source import (before the separate Linux launch follow-up). Links to files subsequently adjusted in the Linux and test follow-ups point at that original revision so historical symbol line numbers and hashes remain meaningful. The follow-up changes and test results are described in [LINUX.md](LINUX.md). The selected comparison set contains 388 paths. Each reference has 183 additions, 58 differences and 147 matches. The equal totals conceal a real difference in membership: [rig_cloth_acceptance.rs](src/desktop/rig_cloth_acceptance.rs) differs from 1936f48 but matches e031ede, while [surface.frag](src/desktop/surface.frag) matches 1936f48 but differs from e031ede. The counts describe a file comparison, not features or original lines of code.

### Textual code growth against the original author tree

The initial isolated source import (commit `2852def`) was compared directly with the original author's `1936f48` tree. The following counts use Git's `--ignore-cr-at-eol` so Windows/Linux line-ending conversions do not inflate the result. Only Rust source under `src/` plus `build.rs` and GLSL files (`.glsl`, `.frag`, `.vert`) are counted; vendor, documentation, models, binary artwork, other scripts and packaging files are excluded.

| Metric | Lines |
|---|---:|
| Added | 78,326 |
| Removed | 1,373 |
| Net growth | +76,953 |

This is a textual source difference, not a claim that every added line was written independently; derived, copied or specialized routines can account for part of it. GitHub's first-commit total of 191,910 added lines instead counted the entire newly nested workspace.

## Changed or added files

| Path | 1936f48 | e031ede | Bytes |
|---|---|---|---:|
| [build.rs](build.rs) | Different | Different | 1,882 |
| [Cargo.lock](Cargo.lock) | Different | Different | 121,291 |
| [Cargo.toml](Cargo.toml) | Different | Different | 4,292 |
| [gpu101.def](gpu101.def) | Added | Added | 83 |
| [src/desktop/app.rs](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs) | Different | Different | 471,124 |
| [src/desktop/frame.rs](src/desktop/frame.rs) | Different | Different | 33,044 |
| [src/desktop/game/accept_phone_anim.rs](src/desktop/game/accept_phone_anim.rs) | Added | Added | 15,236 |
| [src/desktop/game/actions.rs](src/desktop/game/actions.rs) | Different | Different | 15,684 |
| [src/desktop/game/apartment.rs](src/desktop/game/apartment.rs) | Different | Different | 23,019 |
| [src/desktop/game/appliances.rs](src/desktop/game/appliances.rs) | Added | Added | 18,016 |
| [src/desktop/game/assets/bedroom-rug.png](src/desktop/game/assets/bedroom-rug.png) | Added | Added | 2,379,381 |
| [src/desktop/game/assets/food107.png](src/desktop/game/assets/food107.png) | Added | Added | 2,776,501 |
| [src/desktop/game/assets/labels101.png](src/desktop/game/assets/labels101.png) | Added | Added | 1,516,245 |
| [src/desktop/game/assets/produce112-license.txt](src/desktop/game/assets/produce112-license.txt) | Added | Added | 711 |
| [src/desktop/game/assets/produce112.bin](src/desktop/game/assets/produce112.bin) | Added | Added | 649,440 |
| [scene parts](scene) | Different | Different | 184,332,368 |
| [src/desktop/game/atelier152.rs](src/desktop/game/atelier152.rs) | Added | Added | 4,002 |
| [src/desktop/game/audio.rs](src/desktop/game/audio.rs) | Different | Different | 51,944 |
| [src/desktop/game/bar108.rs](src/desktop/game/bar108.rs) | Added | Added | 6,807 |
| [src/desktop/game/bath.rs](src/desktop/game/bath.rs) | Different | Different | 59,342 |
| [src/desktop/game/bath_access192.rs](src/desktop/game/bath_access192.rs) | Added | Added | 16,574 |
| [src/desktop/game/bath_book204.rs](src/desktop/game/bath_book204.rs) | Added | Added | 16,937 |
| [src/desktop/game/bath_bridge203.rs](src/desktop/game/bath_bridge203.rs) | Added | Added | 12,324 |
| [src/desktop/game/bath_final49_qa.rs](src/desktop/game/bath_final49_qa.rs) | Added | Added | 3,421 |
| [src/desktop/game/bath_flow203.rs](src/desktop/game/bath_flow203.rs) | Added | Added | 12,273 |
| [src/desktop/game/bath_focus265.rs](src/desktop/game/bath_focus265.rs) | Added | Added | 3,148 |
| [src/desktop/game/bath_mixer254.rs](src/desktop/game/bath_mixer254.rs) | Added | Added | 7,498 |
| [src/desktop/game/bath_towel204.rs](src/desktop/game/bath_towel204.rs) | Added | Added | 39,345 |
| [src/desktop/game/bath_walk2.rs](src/desktop/game/bath_walk2.rs) | Added | Added | 16,596 |
| [src/desktop/game/bath_warmer222.rs](src/desktop/game/bath_warmer222.rs) | Added | Added | 6,700 |
| [src/desktop/game/bathaccess248_math.rs](src/desktop/game/bathaccess248_math.rs) | Added | Added | 1,312 |
| [src/desktop/game/bathair203.glsl](src/desktop/game/bathair203.glsl) | Added | Added | 3,354 |
| [src/desktop/game/bathair203.rs](src/desktop/game/bathair203.rs) | Added | Added | 13,347 |
| [src/desktop/game/bathcomfort2.rs](src/desktop/game/bathcomfort2.rs) | Added | Added | 1,700 |
| [src/desktop/game/bathdaily203.rs](src/desktop/game/bathdaily203.rs) | Added | Added | 14,891 |
| [src/desktop/game/bathhands258_math.rs](src/desktop/game/bathhands258_math.rs) | Added | Added | 1,811 |
| [src/desktop/game/bathhandset205.rs](src/desktop/game/bathhandset205.rs) | Added | Added | 16,973 |
| [src/desktop/game/bathimpact205.rs](src/desktop/game/bathimpact205.rs) | Added | Added | 4,004 |
| [src/desktop/game/bathimpact258_math.rs](src/desktop/game/bathimpact258_math.rs) | Added | Added | 3,192 |
| [src/desktop/game/bathkit204.rs](src/desktop/game/bathkit204.rs) | Added | Added | 20,030 |
| [src/desktop/game/bathlight192.rs](src/desktop/game/bathlight192.rs) | Added | Added | 3,843 |
| [src/desktop/game/bathliner204.rs](src/desktop/game/bathliner204.rs) | Added | Added | 8,440 |
| [src/desktop/game/bathmakeup205.rs](src/desktop/game/bathmakeup205.rs) | Added | Added | 2,298 |
| [src/desktop/game/bathprivacy203.rs](src/desktop/game/bathprivacy203.rs) | Added | Added | 7,006 |
| [src/desktop/game/bathscreen2.glsl](src/desktop/game/bathscreen2.glsl) | Added | Added | 2,952 |
| [src/desktop/game/bathscreen2.rs](src/desktop/game/bathscreen2.rs) | Added | Added | 4,067 |
| [src/desktop/game/bathservice229.rs](src/desktop/game/bathservice229.rs) | Added | Added | 2,173 |
| [src/desktop/game/bathsoap241_math.rs](src/desktop/game/bathsoap241_math.rs) | Added | Added | 1,232 |
| [src/desktop/game/bathwater203_state.rs](src/desktop/game/bathwater203_state.rs) | Added | Added | 5,122 |
| [src/desktop/game/bathwater204.rs](src/desktop/game/bathwater204.rs) | Added | Added | 1,886 |
| [src/desktop/game/bathwater_final49.rs](src/desktop/game/bathwater_final49.rs) | Added | Added | 1,508 |
| [src/desktop/game/bed152.rg](src/desktop/game/bed152.rg) | Added | Added | 2,560 |
| [src/desktop/game/bed_trace146.glsl](src/desktop/game/bed_trace146.glsl) | Added | Added | 2,618 |
| [src/desktop/game/beverages.rs](src/desktop/game/beverages.rs) | Added | Added | 105,265 |
| [src/desktop/game/capture_windows.rs](src/desktop/game/capture_windows.rs) | Different | Different | 9,583 |
| [src/desktop/game/carry.rs](src/desktop/game/carry.rs) | Different | Different | 15,546 |
| [src/desktop/game/control.rs](src/desktop/game/control.rs) | Different | Different | 10,248 |
| [src/desktop/game/cookflow91.rs](src/desktop/game/cookflow91.rs) | Added | Added | 7,510 |
| [src/desktop/game/cooking108.rs](src/desktop/game/cooking108.rs) | Added | Added | 49,995 |
| [src/desktop/game/curtain_control.rs](src/desktop/game/curtain_control.rs) | Added | Added | 1,409 |
| [src/desktop/game/curtain_motion.rs](src/desktop/game/curtain_motion.rs) | Added | Added | 4,968 |
| [src/desktop/game/decor.rs](src/desktop/game/decor.rs) | Different | Different | 50,256 |
| [src/desktop/game/dining.rs](src/desktop/game/dining.rs) | Different | Different | 9,099 |
| [src/desktop/game/dinner.rs](src/desktop/game/dinner.rs) | Added | Added | 10,569 |
| [src/desktop/game/doortrace565.rs](src/desktop/game/doortrace565.rs) | Added | Added | 6,459 |
| [src/desktop/game/drag109.rs](src/desktop/game/drag109.rs) | Added | Added | 75,100 |
| [src/desktop/game/drink.rs](src/desktop/game/drink.rs) | Different | Different | 34,516 |
| [src/desktop/game/dynamic418.rs](src/desktop/game/dynamic418.rs) | Added | Added | 28,227 |
| [src/desktop/game/entry_level.rs](src/desktop/game/entry_level.rs) | Added | Added | 1,507 |
| [src/desktop/game/flight.rs](src/desktop/game/flight.rs) | Added | Added | 3,825 |
| [src/desktop/game/foley248.rs](src/desktop/game/foley248.rs) | Added | Added | 8,707 |
| [src/desktop/game/free_placement.rs](src/desktop/game/free_placement.rs) | Added | Added | 14,522 |
| [src/desktop/game/fridge_note.rs](src/desktop/game/fridge_note.rs) | Added | Added | 1,201 |
| [src/desktop/game/fridge_stock.rs](src/desktop/game/fridge_stock.rs) | Added | Added | 39,568 |
| [src/desktop/game/furniture.rs](src/desktop/game/furniture.rs) | Different | Different | 10,204 |
| [src/desktop/game/galley.rs](src/desktop/game/galley.rs) | Added | Added | 14,324 |
| [src/desktop/game/grip164_appliances.rs](src/desktop/game/grip164_appliances.rs) | Added | Added | 3,369 |
| [src/desktop/game/grip164_aux.rs](src/desktop/game/grip164_aux.rs) | Added | Added | 3,685 |
| [src/desktop/game/grip164_kitchen.rs](src/desktop/game/grip164_kitchen.rs) | Added | Added | 3,728 |
| [src/desktop/game/grip164_wardrobe.rs](src/desktop/game/grip164_wardrobe.rs) | Added | Added | 6,632 |
| [src/desktop/game/guest.rs](src/desktop/game/guest.rs) | Added | Added | 19,744 |
| [src/desktop/game/guide119.rs](src/desktop/game/guide119.rs) | Added | Added | 8,685 |
| [src/desktop/game/held119.rs](src/desktop/game/held119.rs) | Added | Added | 7,572 |
| [src/desktop/game/home.rs](src/desktop/game/home.rs) | Different | Different | 17,496 |
| [src/desktop/game/interactions.rs](src/desktop/game/interactions.rs) | Different | Different | 15,065 |
| [src/desktop/game/interior.rs](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs) | Different | Different | 132,786 |
| [src/desktop/game/kitchen.rs](src/desktop/game/kitchen.rs) | Added | Added | 40,911 |
| [src/desktop/game/kitchen_cabinets.rs](src/desktop/game/kitchen_cabinets.rs) | Added | Added | 4,131 |
| [src/desktop/game/kitchen_cold88.rs](src/desktop/game/kitchen_cold88.rs) | Added | Added | 1,585 |
| [src/desktop/game/kitchen_fx.rs](src/desktop/game/kitchen_fx.rs) | Added | Added | 2,090 |
| [src/desktop/game/kitchen_heat88.rs](src/desktop/game/kitchen_heat88.rs) | Added | Added | 6,847 |
| [src/desktop/game/lighting.rs](src/desktop/game/lighting.rs) | Different | Different | 14,181 |
| [src/desktop/game/liquid4_127.bin](src/desktop/game/liquid4_127.bin) | Added | Added | 42,916 |
| [src/desktop/game/liquid5_127.bin](src/desktop/game/liquid5_127.bin) | Added | Added | 43,012 |
| [src/desktop/game/liquid_cap127.rs](src/desktop/game/liquid_cap127.rs) | Added | Added | 11,060 |
| [src/desktop/game/lounge.rs](src/desktop/game/lounge.rs) | Different | Different | 5,535 |
| [src/desktop/game/microwave.rs](src/desktop/game/microwave.rs) | Added | Added | 14,293 |
| [src/desktop/game/microwave164.inc.rs](src/desktop/game/microwave164.inc.rs) | Added | Added | 429 |
| [src/desktop/game/mod.rs](src/desktop/game/mod.rs) | Different | Different | 311,645 |
| [src/desktop/game/music/playback.rs](src/desktop/game/music/playback.rs) | Different | Different | 14,650 |
| [src/desktop/game/music/spatial.rs](src/desktop/game/music/spatial.rs) | Added | Added | 4,411 |
| [src/desktop/game/navigation.rs](src/desktop/game/navigation.rs) | Different | Different | 8,208 |
| [src/desktop/game/openani_os/input.rs](src/desktop/game/openani_os/input.rs) | Different | Different | 8,715 |
| [src/desktop/game/openani_os/mod.rs](src/desktop/game/openani_os/mod.rs) | Different | Different | 3,205 |
| [src/desktop/game/openani_os/panel.rs](src/desktop/game/openani_os/panel.rs) | Different | Different | 7,409 |
| [src/desktop/game/panels110.rs](src/desktop/game/panels110.rs) | Added | Added | 1,609 |
| [src/desktop/game/phone.rs](src/desktop/game/phone.rs) | Different | Different | 18,697 |
| [src/desktop/game/phone_bounce146_indirect.glsl](src/desktop/game/phone_bounce146_indirect.glsl) | Added | Added | 2,650 |
| [src/desktop/game/phone_bounce_live146.rs](src/desktop/game/phone_bounce_live146.rs) | Added | Added | 1,792 |
| [src/desktop/game/phone_hand150.bin](src/desktop/game/phone_hand150.bin) | Added | Added | 86,800 |
| [src/desktop/game/phone_hand150.rs](src/desktop/game/phone_hand150.rs) | Added | Added | 2,682 |
| [src/desktop/game/phone_off154.glsl](src/desktop/game/phone_off154.glsl) | Added | Added | 583 |
| [src/desktop/game/placement.rs](src/desktop/game/placement.rs) | Different | Different | 32,572 |
| [src/desktop/game/portal129.rs](src/desktop/game/portal129.rs) | Added | Added | 23,792 |
| [src/desktop/game/prep101.rs](src/desktop/game/prep101.rs) | Added | Added | 47,283 |
| [src/desktop/game/primary181.rs](src/desktop/game/primary181.rs) | Added | Added | 4,622 |
| [src/desktop/game/qa118_digital.rs](src/desktop/game/qa118_digital.rs) | Added | Added | 12,032 |
| [src/desktop/game/qa118_home.rs](src/desktop/game/qa118_home.rs) | Added | Added | 4,776 |
| [src/desktop/game/qa123_beverages.rs](src/desktop/game/qa123_beverages.rs) | Added | Added | 44,811 |
| [src/desktop/game/qa123_cook.rs](src/desktop/game/qa123_cook.rs) | Added | Added | 15,684 |
| [src/desktop/game/radical501_257.frag](src/desktop/game/radical501_257.frag) | Added | Added | 188,779 |
| [src/desktop/game/radical501_257.vert](src/desktop/game/radical501_257.vert) | Added | Added | 139,164 |
| [src/desktop/game/recipe84_food.png](src/desktop/game/recipe84_food.png) | Added | Added | 436,341 |
| [src/desktop/game/recipe95_food.png](src/desktop/game/recipe95_food.png) | Added | Added | 469,288 |
| [src/desktop/game/recipe_hud.rs](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs) | Added | Added | 88,173 |
| [src/desktop/game/reload.rs](src/desktop/game/reload.rs) | Different | Different | 25,715 |
| [src/desktop/game/render/assembly541.rs](src/desktop/game/render/assembly541.rs) | Added | Added | 20,892 |
| [src/desktop/game/render/atelier_contact180.glsl](src/desktop/game/render/atelier_contact180.glsl) | Added | Added | 1,699 |
| [src/desktop/game/render/atelier_zones180.glsl](src/desktop/game/render/atelier_zones180.glsl) | Added | Added | 736 |
| [src/desktop/game/render/bath577.rs](src/desktop/game/render/bath577.rs) | Added | Added | 9,582 |
| [src/desktop/game/render/bath_final49.rs](src/desktop/game/render/bath_final49.rs) | Added | Added | 7,505 |
| [src/desktop/game/render/bath_mirror.rs](src/desktop/game/render/bath_mirror.rs) | Added | Added | 49,374 |
| [src/desktop/game/render/bath_optics2.rs](src/desktop/game/render/bath_optics2.rs) | Added | Added | 3,223 |
| [src/desktop/game/render/contact158.rs](src/desktop/game/render/contact158.rs) | Added | Added | 10,115 |
| [src/desktop/game/render/cost327.rs](src/desktop/game/render/cost327.rs) | Added | Added | 4,079 |
| [src/desktop/game/render/counter_contact182.glsl](src/desktop/game/render/counter_contact182.glsl) | Added | Added | 1,593 |
| [src/desktop/game/render/coverage466.rs](src/desktop/game/render/coverage466.rs) | Added | Added | 17,531 |
| [src/desktop/game/render/coverage467.rs](src/desktop/game/render/coverage467.rs) | Added | Added | 32,961 |
| [src/desktop/game/render/domain521.glsl](src/desktop/game/render/domain521.glsl) | Added | Added | 244,101 |
| [src/desktop/game/render/domain521.rs](src/desktop/game/render/domain521.rs) | Added | Added | 12,174 |
| [src/desktop/game/render/draw306.rs](src/desktop/game/render/draw306.rs) | Added | Added | 9,763 |
| [src/desktop/game/render/drink_return181.glsl](src/desktop/game/render/drink_return181.glsl) | Added | Added | 1,301 |
| [src/desktop/game/render/floor_contact158.glsl](src/desktop/game/render/floor_contact158.glsl) | Added | Added | 3,321 |
| [src/desktop/game/render/fridge178.glsl](src/desktop/game/render/fridge178.glsl) | Added | Added | 2,772 |
| [src/desktop/game/render/fridge178.rs](src/desktop/game/render/fridge178.rs) | Added | Added | 7,539 |
| [src/desktop/game/render/fridge_spill186.glsl](src/desktop/game/render/fridge_spill186.glsl) | Added | Added | 1,848 |
| [src/desktop/game/render/geometry_weld377.rs](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs) | Added | Added | 9,025 |
| [src/desktop/game/render/hall_bounds298.rs](src/desktop/game/render/hall_bounds298.rs) | Added | Added | 7,461 |
| [src/desktop/game/render/kitchen_contacts176.glsl](src/desktop/game/render/kitchen_contacts176.glsl) | Added | Added | 3,827 |
| [src/desktop/game/render/manual_perf508.rs](src/desktop/game/render/manual_perf508.rs) | Added | Added | 7,935 |
| [src/desktop/game/render/niche_floor176.glsl](src/desktop/game/render/niche_floor176.glsl) | Added | Added | 931 |
| [src/desktop/game/render/ordinary478_guard.rs](src/desktop/game/render/ordinary478_guard.rs) | Added | Added | 149,513 |
| [src/desktop/game/render/pancake178.glsl](src/desktop/game/render/pancake178.glsl) | Added | Added | 1,702 |
| [src/desktop/game/render/perf.rs](src/desktop/game/render/perf.rs) | Added | Added | 13,578 |
| [src/desktop/game/render/phase277.rs](src/desktop/game/render/phase277.rs) | Added | Added | 12,829 |
| [src/desktop/game/render/preshader324.rs](src/desktop/game/render/preshader324.rs) | Added | Added | 5,236 |
| [src/desktop/game/render/program_cache335.rs](src/desktop/game/render/program_cache335.rs) | Added | Added | 7,397 |
| [src/desktop/game/render/renderdoc336.rs](src/desktop/game/render/renderdoc336.rs) | Added | Added | 3,016 |
| [src/desktop/game/render/replay_samples371.rs](src/desktop/game/render/replay_samples371.rs) | Added | Added | 22,476 |
| [src/desktop/game/render/scaled.rs](src/desktop/game/render/scaled.rs) | Added | Added | 21,616 |
| [src/desktop/game/render/shadow_gather272.rs](src/desktop/game/render/shadow_gather272.rs) | Added | Added | 4,589 |
| [src/desktop/game/render/shadow_rect372.rs](src/desktop/game/render/shadow_rect372.rs) | Added | Added | 25,179 |
| [src/desktop/game/render/shadows.rs](src/desktop/game/render/shadows.rs) | Different | Different | 34,569 |
| [src/desktop/game/render/tower_shadow182.glsl](src/desktop/game/render/tower_shadow182.glsl) | Added | Added | 710 |
| [src/desktop/game/render/uniform_depth367_sample.rs](src/desktop/game/render/uniform_depth367_sample.rs) | Added | Added | 96,848 |
| [src/desktop/game/render/vertex_fetch337.rs](src/desktop/game/render/vertex_fetch337.rs) | Added | Added | 3,037 |
| [src/desktop/game/render/wardrobe_contact158.glsl](src/desktop/game/render/wardrobe_contact158.glsl) | Added | Added | 3,403 |
| [src/desktop/game/render.rs](src/desktop/game/render.rs) | Different | Different | 856,967 |
| [src/desktop/game/rest.rs](src/desktop/game/rest.rs) | Different | Different | 27,600 |
| [src/desktop/game/room.frag](src/desktop/game/room.frag) | Different | Different | 198,891 |
| [src/desktop/game/room.vert](src/desktop/game/room.vert) | Different | Different | 143,544 |
| [src/desktop/game/route_perf115.rs](src/desktop/game/route_perf115.rs) | Added | Added | 17,226 |
| [src/desktop/game/screens.rs](src/desktop/game/screens.rs) | Different | Different | 21,178 |
| [src/desktop/game/snacks.rs](src/desktop/game/snacks.rs) | Added | Added | 27,945 |
| [src/desktop/game/static_diag280.rs](src/desktop/game/static_diag280.rs) | Added | Added | 6,973 |
| [src/desktop/game/tea108.rs](src/desktop/game/tea108.rs) | Added | Added | 23,432 |
| [src/desktop/game/toilet202.rs](src/desktop/game/toilet202.rs) | Added | Added | 13,503 |
| [src/desktop/game/touch.rs](src/desktop/game/touch.rs) | Different | Different | 35,985 |
| [src/desktop/game/tv/accept_phone_input.rs](src/desktop/game/tv/accept_phone_input.rs) | Added | Added | 5,983 |
| [src/desktop/game/tv/lampa.cjs](src/desktop/game/tv/lampa.cjs) | Different | Different | 16,004 |
| [src/desktop/game/tv/lampa.rs](src/desktop/game/tv/lampa.rs) | Different | Different | 16,539 |
| [src/desktop/game/tv/mod.rs](src/desktop/game/tv/mod.rs) | Different | Different | 21,700 |
| [src/desktop/game/verify164.rs](src/desktop/game/verify164.rs) | Added | Added | 10,124 |
| [src/desktop/game/verify165.rs](src/desktop/game/verify165.rs) | Added | Added | 5,178 |
| [src/desktop/game/verify167.rs](src/desktop/game/verify167.rs) | Added | Added | 16,193 |
| [src/desktop/game/walk.rs](src/desktop/game/walk.rs) | Different | Different | 43,081 |
| [src/desktop/game/wardrobe153.glsl](src/desktop/game/wardrobe153.glsl) | Added | Added | 3,269 |
| [src/desktop/game/wardrobe_controls155.rs](src/desktop/game/wardrobe_controls155.rs) | Added | Added | 7,709 |
| [src/desktop/game/wardrobe_doors.rs](src/desktop/game/wardrobe_doors.rs) | Added | Added | 2,949 |
| [src/desktop/game/wardrobe_occlusion273.rs](src/desktop/game/wardrobe_occlusion273.rs) | Added | Added | 1,932 |
| [src/desktop/game/wc254_mesh.bin](src/desktop/game/wc254_mesh.bin) | Added | Added | 23,336 |
| [src/desktop/game/wheel.rs](src/desktop/game/wheel.rs) | Different | Different | 158,875 |
| [src/desktop/game/wheel167_home.rs](src/desktop/game/wheel167_home.rs) | Added | Added | 3,775 |
| [src/desktop/game/wheel167_kitchen.rs](src/desktop/game/wheel167_kitchen.rs) | Added | Added | 8,260 |
| [src/desktop/game/wheel175_labels.rs](src/desktop/game/wheel175_labels.rs) | Added | Added | 11,167 |
| [src/desktop/garment_fit.rs](src/desktop/garment_fit.rs) | Different | Different | 165,397 |
| [src/desktop/gpu_skin.rs](src/desktop/gpu_skin.rs) | Different | Different | 11,366 |
| [src/desktop/i18n.rs](src/desktop/i18n.rs) | Different | Different | 53,063 |
| [src/desktop/icons.rs](src/desktop/icons.rs) | Different | Different | 42,349 |
| [src/desktop/leg.rs](src/desktop/leg.rs) | Different | Different | 50,353 |
| [src/desktop/main.rs](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/main.rs) | Different | Different | 15,069 |
| [src/desktop/rig.rs](src/desktop/rig.rs) | Different | Different | 640,008 |
| [src/desktop/rig_cloth_acceptance.rs](src/desktop/rig_cloth_acceptance.rs) | Different | Same | 90,686 |
| [src/desktop/scene.rs](src/desktop/scene.rs) | Different | Different | 72,857 |
| [src/desktop/speech.rs](src/desktop/speech.rs) | Different | Different | 36,523 |
| [src/desktop/surface.frag](src/desktop/surface.frag) | Same | Different | 18,622 |
| [src/desktop/surface.vert](src/desktop/surface.vert) | Different | Different | 7,812 |
| [src/desktop/surface_gl.rs](src/desktop/surface_gl.rs) | Different | Different | 193,179 |
| [src/desktop/surface_skin.rs](src/desktop/surface_skin.rs) | Different | Different | 6,206 |
| [src/desktop/windows_surfaces.rs](src/desktop/windows_surfaces.rs) | Different | Different | 14,236 |
| [src/profile.rs](src/profile.rs) | Different | Different | 50,092 |
| [vendor/eframe-present-trace361/Cargo.toml](vendor/eframe-present-trace361/Cargo.toml) | Added | Added | 12,444 |
| [vendor/eframe-present-trace361/data/icon.png](vendor/eframe-present-trace361/data/icon.png) | Added | Added | 17,166 |
| [vendor/eframe-present-trace361/README.md](vendor/eframe-present-trace361/README.md) | Added | Added | 4,397 |
| [vendor/eframe-present-trace361/src/epi.rs](vendor/eframe-present-trace361/src/epi.rs) | Added | Added | 33,494 |
| [vendor/eframe-present-trace361/src/icon_data.rs](vendor/eframe-present-trace361/src/icon_data.rs) | Added | Added | 1,738 |
| [vendor/eframe-present-trace361/src/lib.rs](vendor/eframe-present-trace361/src/lib.rs) | Added | Added | 14,697 |
| [vendor/eframe-present-trace361/src/native/app_icon.rs](vendor/eframe-present-trace361/src/native/app_icon.rs) | Added | Added | 9,795 |
| [vendor/eframe-present-trace361/src/native/doortrace565.rs](vendor/eframe-present-trace361/src/native/doortrace565.rs) | Added | Added | 5,440 |
| [vendor/eframe-present-trace361/src/native/epi_integration.rs](vendor/eframe-present-trace361/src/native/epi_integration.rs) | Added | Added | 14,107 |
| [vendor/eframe-present-trace361/src/native/event_loop_context.rs](vendor/eframe-present-trace361/src/native/event_loop_context.rs) | Added | Added | 1,793 |
| [vendor/eframe-present-trace361/src/native/file_storage.rs](vendor/eframe-present-trace361/src/native/file_storage.rs) | Added | Added | 8,766 |
| [vendor/eframe-present-trace361/src/native/glow_integration.rs](vendor/eframe-present-trace361/src/native/glow_integration.rs) | Added | Added | 109,965 |
| [vendor/eframe-present-trace361/src/native/mod.rs](vendor/eframe-present-trace361/src/native/mod.rs) | Added | Added | 313 |
| [vendor/eframe-present-trace361/src/native/run.rs](vendor/eframe-present-trace361/src/native/run.rs) | Added | Added | 14,279 |
| [vendor/eframe-present-trace361/src/native/wgpu_integration.rs](vendor/eframe-present-trace361/src/native/wgpu_integration.rs) | Added | Added | 39,179 |
| [vendor/eframe-present-trace361/src/native/winit_integration.rs](vendor/eframe-present-trace361/src/native/winit_integration.rs) | Added | Added | 5,202 |
| [vendor/eframe-present-trace361/src/stopwatch.rs](vendor/eframe-present-trace361/src/stopwatch.rs) | Added | Added | 1,117 |
| [vendor/eframe-present-trace361/src/web/app_runner.rs](vendor/eframe-present-trace361/src/web/app_runner.rs) | Added | Added | 13,315 |
| [vendor/eframe-present-trace361/src/web/backend.rs](vendor/eframe-present-trace361/src/web/backend.rs) | Added | Added | 5,193 |
| [vendor/eframe-present-trace361/src/web/events.rs](vendor/eframe-present-trace361/src/web/events.rs) | Added | Added | 40,253 |
| [vendor/eframe-present-trace361/src/web/input.rs](vendor/eframe-present-trace361/src/web/input.rs) | Added | Added | 6,273 |
| [vendor/eframe-present-trace361/src/web/mod.rs](vendor/eframe-present-trace361/src/web/mod.rs) | Added | Added | 11,939 |
| [vendor/eframe-present-trace361/src/web/panic_handler.rs](vendor/eframe-present-trace361/src/web/panic_handler.rs) | Added | Added | 2,539 |
| [vendor/eframe-present-trace361/src/web/screen_reader.rs](vendor/eframe-present-trace361/src/web/screen_reader.rs) | Added | Added | 644 |
| [vendor/eframe-present-trace361/src/web/storage.rs](vendor/eframe-present-trace361/src/web/storage.rs) | Added | Added | 1,307 |
| [vendor/eframe-present-trace361/src/web/text_agent.rs](vendor/eframe-present-trace361/src/web/text_agent.rs) | Added | Added | 7,134 |
| [vendor/eframe-present-trace361/src/web/web_logger.rs](vendor/eframe-present-trace361/src/web/web_logger.rs) | Added | Added | 4,427 |
| [vendor/eframe-present-trace361/src/web/web_painter.rs](vendor/eframe-present-trace361/src/web/web_painter.rs) | Added | Added | 1,291 |
| [vendor/eframe-present-trace361/src/web/web_painter_glow.rs](vendor/eframe-present-trace361/src/web/web_painter_glow.rs) | Added | Added | 6,299 |
| [vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs) | Added | Added | 12,125 |
| [vendor/eframe-present-trace361/src/web/web_runner.rs](vendor/eframe-present-trace361/src/web/web_runner.rs) | Added | Added | 10,740 |

## Shared files

| Path | 1936f48 | e031ede | Bytes |
|---|---|---|---:|
| [android/AndroidManifest.xml](android/AndroidManifest.xml) | Same | Same | 1,150 |
| [android/Cargo.toml](android/Cargo.toml) | Same | Same | 515 |
| [android/package.sh](android/package.sh) | Same | Same | 2,499 |
| [android/README.md](android/README.md) | Same | Same | 2,861 |
| [android/src/lib.rs](android/src/lib.rs) | Same | Same | 321 |
| [dsh/custom-dsh.patch](dsh/custom-dsh.patch) | Same | Same | 162,010 |
| [models/openani-1/benchmark.py](models/openani-1/benchmark.py) | Same | Same | 19,751 |
| [models/openani-1/gesture-clips/heart/motion.npz](models/openani-1/gesture-clips/heart/motion.npz) | Same | Same | 245,136 |
| [models/openani-1/gesture-clips/heart-cheek/motion.npz](models/openani-1/gesture-clips/heart-cheek/motion.npz) | Same | Same | 240,645 |
| [models/openani-1/gesture-clips/heart-send/motion.npz](models/openani-1/gesture-clips/heart-send/motion.npz) | Same | Same | 240,412 |
| [models/openani-1/gesture-clips/hem/motion.npz](models/openani-1/gesture-clips/hem/motion.npz) | Same | Same | 502,228 |
| [models/openani-1/gesture-clips/wave/motion.npz](models/openani-1/gesture-clips/wave/motion.npz) | Same | Same | 250,754 |
| [models/openani-1/gesture-clips/wave-both/motion.npz](models/openani-1/gesture-clips/wave-both/motion.npz) | Same | Same | 250,446 |
| [models/openani-1/gesture-clips/wave-high/motion.npz](models/openani-1/gesture-clips/wave-high/motion.npz) | Same | Same | 250,748 |
| [models/openani-1/gesture-clips/wave-left/motion.npz](models/openani-1/gesture-clips/wave-left/motion.npz) | Same | Same | 250,846 |
| [models/openani-1/LICENSE](models/openani-1/LICENSE) | Same | Same | 10,327 |
| [models/openani-1/NOTICE](models/openani-1/NOTICE) | Same | Same | 434 |
| [models/openani-1/openani/__init__.py](models/openani-1/openani/__init__.py) | Same | Same | 0 |
| [models/openani-1/openani/checkpoint.py](models/openani-1/openani/checkpoint.py) | Same | Same | 8,436 |
| [models/openani-1/openani/data.py](models/openani-1/openani/data.py) | Same | Same | 4,277 |
| [models/openani-1/openani/features.py](models/openani-1/openani/features.py) | Same | Same | 5,028 |
| [models/openani-1/openani/garment.py](models/openani-1/openani/garment.py) | Same | Same | 5,918 |
| [models/openani-1/openani/generate.py](models/openani-1/openani/generate.py) | Same | Same | 11,700 |
| [models/openani-1/openani/gestures.py](models/openani-1/openani/gestures.py) | Same | Same | 6,177 |
| [models/openani-1/openani/live.py](models/openani-1/openani/live.py) | Same | Same | 3,352 |
| [models/openani-1/openani/model.py](models/openani-1/openani/model.py) | Same | Same | 11,564 |
| [models/openani-1/openani_producer.py](models/openani-1/openani_producer.py) | Same | Same | 44,187 |
| [models/openani-1/README.md](models/openani-1/README.md) | Same | Same | 7,401 |
| [models/openani-1/rig-track.npz](models/openani-1/rig-track.npz) | Same | Same | 348,509 |
| [models/openani-1/rig.py](models/openani-1/rig.py) | Same | Same | 26,930 |
| [models/openani-1/run-openani.sh](models/openani-1/run-openani.sh) | Same | Same | 259 |
| [src/actions.rs](src/actions.rs) | Same | Same | 12,896 |
| [src/agent_task.rs](src/agent_task.rs) | Same | Same | 7,599 |
| [src/avatar.rs](src/avatar.rs) | Same | Same | 11,402 |
| [src/chat.rs](src/chat.rs) | Same | Same | 39,117 |
| [src/desktop/act.rs](src/desktop/act.rs) | Same | Same | 6,150 |
| [src/desktop/arm_stance.rs](src/desktop/arm_stance.rs) | Same | Same | 22,055 |
| [src/desktop/articulation.rs](src/desktop/articulation.rs) | Same | Same | 11,450 |
| [src/desktop/atlas.rs](src/desktop/atlas.rs) | Same | Same | 13,828 |
| [src/desktop/audio.rs](src/desktop/audio.rs) | Same | Same | 15,107 |
| [src/desktop/avatar_change.rs](src/desktop/avatar_change.rs) | Same | Same | 10,022 |
| [src/desktop/back_turn.rs](src/desktop/back_turn.rs) | Same | Same | 7,132 |
| [src/desktop/backdrop.rs](src/desktop/backdrop.rs) | Same | Same | 19,038 |
| [src/desktop/bench.rs](src/desktop/bench.rs) | Same | Same | 9,048 |
| [src/desktop/body_seat.rs](src/desktop/body_seat.rs) | Same | Same | 27,844 |
| [src/desktop/correctives.rs](src/desktop/correctives.rs) | Same | Same | 27,727 |
| [src/desktop/dance.rs](src/desktop/dance.rs) | Same | Same | 42,506 |
| [src/desktop/dance_generic.rs](src/desktop/dance_generic.rs) | Same | Same | 18,115 |
| [src/desktop/dance_unity.rs](src/desktop/dance_unity.rs) | Same | Same | 21,358 |
| [src/desktop/emotions.rs](src/desktop/emotions.rs) | Same | Same | 14,803 |
| [src/desktop/game/actions/beanbag.json](src/desktop/game/actions/beanbag.json) | Same | Same | 374 |
| [src/desktop/game/actions/bed.json](src/desktop/game/actions/bed.json) | Same | Same | 465 |
| [src/desktop/game/actions/book.json](src/desktop/game/actions/book.json) | Same | Same | 177 |
| [src/desktop/game/actions/chair.json](src/desktop/game/actions/chair.json) | Same | Same | 641 |
| [src/desktop/game/actions/closet.json](src/desktop/game/actions/closet.json) | Same | Same | 237 |
| [src/desktop/game/actions/curtain.json](src/desktop/game/actions/curtain.json) | Same | Same | 238 |
| [src/desktop/game/actions/drawer.json](src/desktop/game/actions/drawer.json) | Same | Same | 235 |
| [src/desktop/game/actions/game.json](src/desktop/game/actions/game.json) | Same | Same | 303 |
| [src/desktop/game/actions/lamp.json](src/desktop/game/actions/lamp.json) | Same | Same | 243 |
| [src/desktop/game/actions/mug.json](src/desktop/game/actions/mug.json) | Same | Same | 683 |
| [src/desktop/game/actions/window.json](src/desktop/game/actions/window.json) | Same | Same | 390 |
| [src/desktop/game/assets/editions.png](src/desktop/game/assets/editions.png) | Same | Same | 3,784,216 |
| [src/desktop/game/assets/finishes.png](src/desktop/game/assets/finishes.png) | Same | Same | 3,311,049 |
| [src/desktop/game/assets/kitchen.png](src/desktop/game/assets/kitchen.png) | Same | Same | 2,791,510 |
| [src/desktop/game/assets/studio.png](src/desktop/game/assets/studio.png) | Same | Same | 3,047,849 |
| [src/desktop/game/capture_linux.rs](src/desktop/game/capture_linux.rs) | Same | Same | 4,907 |
| [src/desktop/game/capture_macos.m](src/desktop/game/capture_macos.m) | Same | Same | 5,668 |
| [src/desktop/game/capture_macos.rs](src/desktop/game/capture_macos.rs) | Same | Same | 2,165 |
| [src/desktop/game/chess/table.rs](src/desktop/game/chess/table.rs) | Same | Same | 5,595 |
| [src/desktop/game/chess/view.rs](src/desktop/game/chess/view.rs) | Same | Same | 9,154 |
| [src/desktop/game/chess.rs](src/desktop/game/chess.rs) | Same | Same | 10,462 |
| [src/desktop/game/furniture.json](src/desktop/game/furniture.json) | Same | Same | 4 |
| [src/desktop/game/interactions/body.rs](src/desktop/game/interactions/body.rs) | Same | Same | 9,801 |
| [src/desktop/game/interactions/intent.rs](src/desktop/game/interactions/intent.rs) | Same | Same | 3,215 |
| [src/desktop/game/interactions/menu.rs](src/desktop/game/interactions/menu.rs) | Same | Same | 10,512 |
| [src/desktop/game/kit.rs](src/desktop/game/kit.rs) | Same | Same | 12,498 |
| [src/desktop/game/living.glsl](src/desktop/game/living.glsl) | Same | Same | 3,370 |
| [src/desktop/game/music/kisa.json](src/desktop/game/music/kisa.json) | Same | Same | 21,959 |
| [src/desktop/game/music/mod.rs](src/desktop/game/music/mod.rs) | Same | Same | 7,976 |
| [src/desktop/game/music/panel.rs](src/desktop/game/music/panel.rs) | Same | Same | 19,945 |
| [src/desktop/game/openani_os/bridge.rs](src/desktop/game/openani_os/bridge.rs) | Same | Same | 12,491 |
| [src/desktop/game/phone/mesh.rs](src/desktop/game/phone/mesh.rs) | Same | Same | 3,643 |
| [src/desktop/game/portal.py](src/desktop/game/portal.py) | Same | Same | 4,042 |
| [src/desktop/game/room.json](src/desktop/game/room.json) | Same | Same | 885 |
| [src/desktop/game/settings.rs](src/desktop/game/settings.rs) | Same | Same | 3,873 |
| [src/desktop/game/tv/lampac.rs](src/desktop/game/tv/lampac.rs) | Same | Same | 4,986 |
| [src/desktop/game/tv/mpv.rs](src/desktop/game/tv/mpv.rs) | Same | Same | 11,024 |
| [src/desktop/grab.rs](src/desktop/grab.rs) | Same | Same | 93,446 |
| [src/desktop/hammer.rs](src/desktop/hammer.rs) | Same | Same | 4,662 |
| [src/desktop/hands.rs](src/desktop/hands.rs) | Same | Same | 40,962 |
| [src/desktop/humanoid.rs](src/desktop/humanoid.rs) | Same | Same | 23,154 |
| [src/desktop/ik.rs](src/desktop/ik.rs) | Same | Same | 6,797 |
| [src/desktop/Info.plist](src/desktop/Info.plist) | Same | Same | 498 |
| [src/desktop/input_mask.rs](src/desktop/input_mask.rs) | Same | Same | 35,470 |
| [src/desktop/input_native.rs](src/desktop/input_native.rs) | Same | Same | 17,811 |
| [src/desktop/interaction_pose.rs](src/desktop/interaction_pose.rs) | Same | Same | 11,509 |
| [src/desktop/interactions/builtin.json](src/desktop/interactions/builtin.json) | Same | Same | 35,011 |
| [src/desktop/interactions/library.rs](src/desktop/interactions/library.rs) | Same | Same | 9,240 |
| [src/desktop/interactions/mod.rs](src/desktop/interactions/mod.rs) | Same | Same | 11,999 |
| [src/desktop/interactions/timeline.rs](src/desktop/interactions/timeline.rs) | Same | Same | 9,352 |
| [src/desktop/intro.rs](src/desktop/intro.rs) | Same | Same | 38,030 |
| [src/desktop/intro_motion.json](src/desktop/intro_motion.json) | Same | Same | 50,785 |
| [src/desktop/knock_motion.json](src/desktop/knock_motion.json) | Same | Same | 468,051 |
| [src/desktop/ledge.rs](src/desktop/ledge.rs) | Same | Same | 21,893 |
| [src/desktop/listening.rs](src/desktop/listening.rs) | Same | Same | 11,177 |
| [src/desktop/live.rs](src/desktop/live.rs) | Same | Same | 30,335 |
| [src/desktop/local_services.rs](src/desktop/local_services.rs) | Same | Same | 16,454 |
| [src/desktop/material.rs](src/desktop/material.rs) | Same | Same | 12,195 |
| [src/desktop/models.rs](src/desktop/models.rs) | Same | Same | 15,103 |
| [src/desktop/notebook.rs](src/desktop/notebook.rs) | Same | Same | 11,675 |
| [src/desktop/nylon.rs](src/desktop/nylon.rs) | Same | Same | 63,923 |
| [src/desktop/open_window.json](src/desktop/open_window.json) | Same | Same | 3,460 |
| [src/desktop/seat_motion.rs](src/desktop/seat_motion.rs) | Same | Same | 26,213 |
| [src/desktop/shoji.rs](src/desktop/shoji.rs) | Same | Same | 26,317 |
| [src/desktop/skin_normals.rs](src/desktop/skin_normals.rs) | Same | Same | 4,872 |
| [src/desktop/skirt.rs](src/desktop/skirt.rs) | Same | Same | 282,564 |
| [src/desktop/stance.rs](src/desktop/stance.rs) | Same | Same | 6,156 |
| [src/desktop/surface_post.rs](src/desktop/surface_post.rs) | Same | Same | 14,528 |
| [src/desktop/task_anim.rs](src/desktop/task_anim.rs) | Same | Same | 15,016 |
| [src/desktop/theme.rs](src/desktop/theme.rs) | Same | Same | 62,863 |
| [src/desktop/touch_pose.rs](src/desktop/touch_pose.rs) | Same | Same | 12,752 |
| [src/desktop/walk_cycle.rs](src/desktop/walk_cycle.rs) | Same | Same | 5,073 |
| [src/desktop/wardrobe.rs](src/desktop/wardrobe.rs) | Same | Same | 27,879 |
| [src/dsh/account.rs](src/dsh/account.rs) | Same | Same | 8,687 |
| [src/dsh/apartment.rs](src/dsh/apartment.rs) | Same | Same | 8,290 |
| [src/dsh/avatar.rs](src/dsh/avatar.rs) | Same | Same | 21,555 |
| [src/dsh/companion.yaml](src/dsh/companion.yaml) | Same | Same | 280 |
| [src/dsh/desktop.rs](src/dsh/desktop.rs) | Same | Same | 36,005 |
| [src/dsh/rpc.rs](src/dsh/rpc.rs) | Same | Same | 48,493 |
| [src/dsh/screen.rs](src/dsh/screen.rs) | Same | Same | 6,597 |
| [src/dsh.rs](src/dsh.rs) | Same | Same | 12,452 |
| [src/duplex.rs](src/duplex.rs) | Same | Same | 21,801 |
| [src/lib.rs](src/lib.rs) | Same | Same | 37,713 |
| [src/main.rs](src/main.rs) | Same | Same | 27,814 |
| [src/memory/files.rs](src/memory/files.rs) | Same | Same | 7,557 |
| [src/memory/mcp.rs](src/memory/mcp.rs) | Same | Same | 33,204 |
| [src/memory.rs](src/memory.rs) | Same | Same | 21,096 |
| [src/openani.rs](src/openani.rs) | Same | Same | 22,232 |
| [src/packages/bundle.rs](src/packages/bundle.rs) | Same | Same | 3,196 |
| [src/packages.rs](src/packages.rs) | Same | Same | 4,877 |
| [src/telegram/format.rs](src/telegram/format.rs) | Same | Same | 9,320 |
| [src/telegram/main.rs](src/telegram/main.rs) | Same | Same | 35,753 |
| [src/telegram/media.rs](src/telegram/media.rs) | Same | Same | 5,551 |
| [src/turn.rs](src/turn.rs) | Same | Same | 10,299 |
| [src/voice.rs](src/voice.rs) | Same | Same | 18,439 |
| [src/wardrobe.rs](src/wardrobe.rs) | Same | Same | 12,072 |

## Symbol index

<details>
<summary>build.rs</summary>

**Edited region**

- [main](build.rs#L1)

</details>

<details>
<summary>src/desktop/app.rs</summary>

**Edited region**

- [App](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L828), [SettingsPage](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L364), [chat\_ui](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L5854), [default](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L997), [launch](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7832), [load\_asset\_if](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L1614), [matches](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L518), [menu\_ui](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L2951), [on\_exit](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7617), [open\_group](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L2574)
- [raw\_input\_hook](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L6060), [restore](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L1322), [set\_window\_mode](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L2276), [settings\_ui](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L3308), [speaking\_rgb](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L99), [store\_profile](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L1965), [title](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L477), [update](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L6074)

**New name**

- [DefSubclassProc](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7761), [RemoveWindowSubclass](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7760), [Resize](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L143), [SetWindowSubclass](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7759), [arm\_passive\_window359](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7784), [native\_room\_window](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L2932), [preview\_passive359](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7739), [qa\_passive361](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7637), [regress\_full\_size276](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L127), [route\_passive360](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L7695)
- [settle\_test\_window276](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L140), [small346](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/app.rs#L122)

</details>

<details>
<summary>src/desktop/frame.rs</summary>

**New name**

- [Door380](src/desktop/frame.rs#L456), [Nested489](src/desktop/frame.rs#L656), [Record](src/desktop/frame.rs#L472), [Samples](src/desktop/frame.rs#L21), [Scope](src/desktop/frame.rs#L490), [Span](src/desktop/frame.rs#L615), [State](src/desktop/frame.rs#L477), [avatar\_metric](src/desktop/frame.rs#L19), [avatar\_probe](src/desktop/frame.rs#L15), [begin](src/desktop/frame.rs#L520)
- [diagnostic489](src/desktop/frame.rs#L487), [door\_context380](src/desktop/frame.rs#L464), [door\_on380](src/desktop/frame.rs#L460), [drop](src/desktop/frame.rs#L492), [enabled](src/desktop/frame.rs#L450), [finish](src/desktop/frame.rs#L600), [geometry489](src/desktop/frame.rs#L633), [materialize\_resident510](src/desktop/frame.rs#L201), [nested489\_span](src/desktop/frame.rs#L660), [pack491\_record](src/desktop/frame.rs#L649)
- [pack494\_record](src/desktop/frame.rs#L637), [passive](src/desktop/frame.rs#L485), [pose489](src/desktop/frame.rs#L627), [recompute489](src/desktop/frame.rs#L630), [rig491\_record](src/desktop/frame.rs#L641), [span](src/desktop/frame.rs#L621), [us](src/desktop/frame.rs#L486)

**Edited region**

- [geometry](src/desktop/frame.rs#L67), [last\_model](src/desktop/frame.rs#L198), [prepare\_nylon](src/desktop/frame.rs#L310)

</details>

<details>
<summary>src/desktop/game/accept_phone_anim.rs</summary>

**New name**

- [Geo](src/desktop/game/accept_phone_anim.rs#L118), [Out](src/desktop/game/accept_phone_anim.rs#L4), [bounds](src/desktop/game/accept_phone_anim.rs#L147), [contact](src/desktop/game/accept_phone_anim.rs#L166), [edge\_hit](src/desktop/game/accept_phone_anim.rs#L149), [geom](src/desktop/game/accept_phone_anim.rs#L121), [intersects](src/desktop/game/accept_phone_anim.rs#L155), [overlaps](src/desktop/game/accept_phone_anim.rs#L148), [p](src/desktop/game/accept_phone_anim.rs#L119), [qa\_accept\_input\_seed147](src/desktop/game/accept_phone_anim.rs#L205)
- [ss](src/desktop/game/accept_phone_anim.rs#L120), [textile](src/desktop/game/accept_phone_anim.rs#L158), [view](src/desktop/game/accept_phone_anim.rs#L5)

</details>

<details>
<summary>src/desktop/game/actions.rs</summary>

**Edited region**

- [Script](src/desktop/game/actions.rs#L74), [actions](src/desktop/game/actions.rs#L229), [choose](src/desktop/game/actions.rs#L265), [label](src/desktop/game/actions.rs#L89), [matches](src/desktop/game/actions.rs#L14), [play\_cues](src/desktop/game/actions.rs#L299)

**New name**

- [target167](src/desktop/game/actions.rs#L88)

</details>

<details>
<summary>src/desktop/game/apartment.rs</summary>

**Edited region**

- [apartment\_snapshot](src/desktop/game/apartment.rs#L181), [plan\_apartment](src/desktop/game/apartment.rs#L297)

</details>

<details>
<summary>src/desktop/game/appliances.rs</summary>

**New name**

- [Appliances](src/desktop/game/appliances.rs#L85), [BlenderPending120](src/desktop/game/appliances.rs#L78), [Slot](src/desktop/game/appliances.rs#L63), [Stage](src/desktop/game/appliances.rs#L60), [Tool](src/desktop/game/appliances.rs#L6), [appliance\_choices](src/desktop/game/appliances.rs#L118), [appliance\_duration](src/desktop/game/appliances.rs#L155), [appliance\_grip](src/desktop/game/appliances.rs#L233), [appliance\_label](src/desktop/game/appliances.rs#L134), [appliance\_pose](src/desktop/game/appliances.rs#L201)
- [consume\_blend120](src/desktop/game/appliances.rs#L91), [control](src/desktop/game/appliances.rs#L24), [cookbook\_progress](src/desktop/game/appliances.rs#L97), [do\_appliance](src/desktop/game/appliances.rs#L160), [focus](src/desktop/game/appliances.rs#L274), [from\_index](src/desktop/game/appliances.rs#L11), [lip](src/desktop/game/appliances.rs#L38), [name](src/desktop/game/appliances.rs#L14), [offset](src/desktop/game/appliances.rs#L20), [pivot](src/desktop/game/appliances.rs#L31)
- [pose](src/desktop/game/appliances.rs#L67), [preview](src/desktop/game/appliances.rs#L250), [ready](src/desktop/game/appliances.rs#L96), [reset](src/desktop/game/appliances.rs#L65), [run](src/desktop/game/appliances.rs#L280), [running](src/desktop/game/appliances.rs#L95), [seconds](src/desktop/game/appliances.rs#L13), [start](src/desktop/game/appliances.rs#L66), [step](src/desktop/game/appliances.rs#L100), [verify](src/desktop/game/appliances.rs#L270)
- [volumes](src/desktop/game/appliances.rs#L45)

</details>

<details>
<summary>src/desktop/game/atelier152.rs</summary>

**New name**

- [begin](src/desktop/game/atelier152.rs#L43), [click](src/desktop/game/atelier152.rs#L35), [frame](src/desktop/game/atelier152.rs#L30), [qa\_atelier\_persist147](src/desktop/game/atelier152.rs#L1), [qa\_atelier\_ui147](src/desktop/game/atelier152.rs#L27)

</details>

<details>
<summary>src/desktop/game/audio.rs</summary>

**Edited region**

- [Ear](src/desktop/game/audio.rs#L12), [Voice](src/desktop/game/audio.rs#L512), [ambience](src/desktop/game/audio.rs#L116), [decode](src/desktop/game/audio.rs#L532), [default](src/desktop/game/audio.rs#L34), [library](src/desktop/game/audio.rs#L229), [open](src/desktop/game/audio.rs#L61), [output](src/desktop/game/audio.rs#L718), [prepare](src/desktop/game/audio.rs#L158), [run](src/desktop/game/audio.rs#L317)
- [start](src/desktop/game/audio.rs#L97)

**New name**

- [BathTrace2](src/desktop/game/audio.rs#L665), [FoleyCache248](src/desktop/game/audio.rs#L293), [emit](src/desktop/game/audio.rs#L298), [from](src/desktop/game/audio.rs#L674), [kitchen\_foley](src/desktop/game/audio.rs#L460), [listener\_bath2](src/desktop/game/audio.rs#L112), [power](src/desktop/game/audio.rs#L680), [send](src/desktop/game/audio.rs#L684), [silent\_fixture252](src/desktop/game/audio.rs#L192)

</details>

<details>
<summary>src/desktop/game/bar108.rs</summary>

**New name**

- [Input](src/desktop/game/bar108.rs#L8), [Result108](src/desktop/game/bar108.rs#L12), [aim](src/desktop/game/bar108.rs#L62), [bar108\_commit](src/desktop/game/bar108.rs#L22), [bar108\_view](src/desktop/game/bar108.rs#L28), [finish](src/desktop/game/bar108.rs#L66), [owns](src/desktop/game/bar108.rs#L5), [play](src/desktop/game/bar108.rs#L14), [verify\_swap182](src/desktop/game/bar108.rs#L114), [verify](src/desktop/game/bar108.rs#L57)

</details>

<details>
<summary>src/desktop/game/bath.rs</summary>

**New name**

- [ClothDrop229](src/desktop/game/bath.rs#L248), [additive258](src/desktop/game/bath.rs#L358), [bath\_comfort2](src/desktop/game/bath.rs#L974), [bath\_thermometer232](src/desktop/game/bath.rs#L968), [bath\_wet\_tick204](src/desktop/game/bath.rs#L323), [can\_evening251](src/desktop/game/bath.rs#L21), [can\_stop251](src/desktop/game/bath.rs#L25), [drain\_sound223](src/desktop/game/bath.rs#L396), [fill\_caption265](src/desktop/game/bath.rs#L368), [fill\_percent251](src/desktop/game/bath.rs#L367)
- [foam\_trace258](src/desktop/game/bath.rs#L362), [hand\_water\_pose208](src/desktop/game/bath.rs#L538), [hand\_water\_probe208](src/desktop/game/bath.rs#L927), [hand\_water\_start208](src/desktop/game/bath.rs#L523), [heat\_c232](src/desktop/game/bath.rs#L349), [impact205](src/desktop/game/bath.rs#L390), [load\_bath\_comfort2](src/desktop/game/bath.rs#L953), [mix\_pose203](src/desktop/game/bath.rs#L366), [outlet\_heat232](src/desktop/game/bath.rs#L348), [outlet\_heat\_tick232](src/desktop/game/bath.rs#L352)
- [overflow227](src/desktop/game/bath.rs#L382), [plug258](src/desktop/game/bath.rs#L361), [point](src/desktop/game/bath.rs#L258), [probe251](src/desktop/game/bath.rs#L826), [rate203](src/desktop/game/bath.rs#L365), [shower\_allowed202](src/desktop/game/bath.rs#L164), [shower\_grip202](src/desktop/game/bath.rs#L18), [shower\_inside202](src/desktop/game/bath.rs#L14), [shower\_sources223](src/desktop/game/bath.rs#L383), [start\_evening251](src/desktop/game/bath.rs#L31)
- [stop\_water251](src/desktop/game/bath.rs#L41), [surface\_tick239](src/desktop/game/bath.rs#L254), [temperature203](src/desktop/game/bath.rs#L344), [tick\_shower](src/desktop/game/bath.rs#L333), [tick](src/desktop/game/bath.rs#L261), [tub\_aim254](src/desktop/game/bath.rs#L87), [tub\_dose258](src/desktop/game/bath.rs#L131), [tub\_dose\_candidate258](src/desktop/game/bath.rs#L127), [tub\_dose\_event258](src/desktop/game/bath.rs#L158), [tub\_dose\_mesh258](src/desktop/game/bath.rs#L144)
- [tub\_drain\_ready254](src/desktop/game/bath.rs#L59), [tub\_exit258](src/desktop/game/bath.rs#L119), [tub\_fill\_act254](src/desktop/game/bath.rs#L76), [tub\_fill\_choices254](src/desktop/game/bath.rs#L63), [tub\_occupied254](src/desktop/game/bath.rs#L49), [tub\_reason254](src/desktop/game/bath.rs#L52), [verify\_cloth239](src/desktop/game/bath.rs#L1032), [verify\_comfort2](src/desktop/game/bath.rs#L985), [verify\_dose258](src/desktop/game/bath.rs#L1115), [verify\_mix203](src/desktop/game/bath.rs#L894)
- [verify\_shower\_inside202](src/desktop/game/bath.rs#L170), [verify\_thermo232](src/desktop/game/bath.rs#L1016), [verify\_tub254](src/desktop/game/bath.rs#L1060), [verify\_tub258](src/desktop/game/bath.rs#L1096), [visual\_outlet49](src/desktop/game/bath.rs#L339), [visual\_wet202](src/desktop/game/bath.rs#L314), [water\_label203](src/desktop/game/bath.rs#L502)

**Edited region**

- [Water](src/desktop/game/bath.rs#L215), [duck\_hand](src/desktop/game/bath.rs#L813), [flow](src/desktop/game/bath.rs#L403), [inside](src/desktop/game/bath.rs#L305), [reachable\_ducks](src/desktop/game/bath.rs#L694), [step](src/desktop/game/bath.rs#L413), [water\_tick](src/desktop/game/bath.rs#L551)

</details>

<details>
<summary>src/desktop/game/bath_access192.rs</summary>

**New name**

- [State](src/desktop/game/bath_access192.rs#L10), [advance](src/desktop/game/bath_access192.rs#L24), [basin\_hits49](src/desktop/game/bath_access192.rs#L45), [basin\_tail49](src/desktop/game/bath_access192.rs#L44), [basin\_valve251](src/desktop/game/bath_access192.rs#L188), [bath192\_act](src/desktop/game/bath_access192.rs#L206), [bath192\_anchor](src/desktop/game/bath_access192.rs#L116), [bath192\_choices](src/desktop/game/bath_access192.rs#L129), [bath192\_drawer\_clear](src/desktop/game/bath_access192.rs#L159), [bath192\_tick](src/desktop/game/bath_access192.rs#L163)
- [bath192\_volumes](src/desktop/game/bath_access192.rs#L123), [bridge\_clearance203](src/desktop/game/bath_access192.rs#L73), [bridge\_curtain\_access258](src/desktop/game/bath_access192.rs#L195), [bridge\_retract\_curtain258](src/desktop/game/bath_access192.rs#L200), [curtain\_blocker196](src/desktop/game/bath_access192.rs#L86), [curtain\_catch196](src/desktop/game/bath_access192.rs#L76), [curtain\_position196](src/desktop/game/bath_access192.rs#L72), [curtain\_release\_idle196](src/desktop/game/bath_access192.rs#L77), [curtain\_write196](src/desktop/game/bath_access192.rs#L78), [curtain](src/desktop/game/bath_access192.rs#L39)
- [drawer\_catch197](src/desktop/game/bath_access192.rs#L62), [drawer\_clear192](src/desktop/game/bath_access192.rs#L29), [drawer\_position197](src/desktop/game/bath_access192.rs#L61), [drawer\_release\_idle197](src/desktop/game/bath_access192.rs#L63), [drawer\_write197](src/desktop/game/bath_access192.rs#L64), [grip](src/desktop/game/bath_access192.rs#L36), [member](src/desktop/game/bath_access192.rs#L112), [native\_check](src/desktop/game/bath_access192.rs#L267), [pose](src/desktop/game/bath_access192.rs#L95), [smooth](src/desktop/game/bath_access192.rs#L28)
- [tick](src/desktop/game/bath_access192.rs#L49), [verify\_basin\_wc49](src/desktop/game/bath_access192.rs#L323), [visual](src/desktop/game/bath_access192.rs#L99)

</details>

<details>
<summary>src/desktop/game/bath_book204.rs</summary>

**New name**

- [Site](src/desktop/game/bath_book204.rs#L8), [book\_bridge\_ready204](src/desktop/game/bath_book204.rs#L34), [book\_choices204](src/desktop/game/bath_book204.rs#L38), [book\_hands204](src/desktop/game/bath_book204.rs#L13), [book\_held204](src/desktop/game/bath_book204.rs#L11), [book\_input258](src/desktop/game/bath_book204.rs#L184), [book\_on\_bridge204](src/desktop/game/bath_book204.rs#L12), [book\_target204](src/desktop/game/bath_book204.rs#L19), [book\_target\_half204](src/desktop/game/bath_book204.rs#L80), [book\_transform204](src/desktop/game/bath_book204.rs#L58)
- [book\_ui258](src/desktop/game/bath_book204.rs#L205), [book\_visible258](src/desktop/game/bath_book204.rs#L180), [bridge\_book\_anchor239](src/desktop/game/bath_book204.rs#L10), [verify\_bath\_final49\_ritual](src/desktop/game/bath_book204.rs#L120), [verify\_book258](src/desktop/game/bath_book204.rs#L248), [verify](src/desktop/game/bath_book204.rs#L86)

</details>

<details>
<summary>src/desktop/game/bath_bridge203.rs</summary>

**New name**

- [bath\_mug\_carry49](src/desktop/game/bath_bridge203.rs#L60), [bridge\_act203](src/desktop/game/bath_bridge203.rs#L90), [bridge\_anchor239](src/desktop/game/bath_bridge203.rs#L15), [bridge\_block\_hint49](src/desktop/game/bath_bridge203.rs#L24), [bridge\_choices203](src/desktop/game/bath_bridge203.rs#L80), [bridge\_clear239](src/desktop/game/bath_bridge203.rs#L17), [bridge\_cup239](src/desktop/game/bath_bridge203.rs#L16), [bridge\_curtain203](src/desktop/game/bath_bridge203.rs#L106), [bridge\_deploy203](src/desktop/game/bath_bridge203.rs#L74), [bridge\_empty203](src/desktop/game/bath_bridge203.rs#L36)
- [bridge\_free\_cues265](src/desktop/game/bath_bridge203.rs#L39), [bridge\_offset239](src/desktop/game/bath_bridge203.rs#L12), [bridge\_reach203](src/desktop/game/bath_bridge203.rs#L20), [bridge\_site258](src/desktop/game/bath_bridge203.rs#L67), [bridge\_unblock258](src/desktop/game/bath_bridge203.rs#L77), [curtain\_ok](src/desktop/game/bath_bridge203.rs#L8), [native\_check](src/desktop/game/bath_bridge203.rs#L111), [verify\_screen239](src/desktop/game/bath_bridge203.rs#L165)

</details>

<details>
<summary>src/desktop/game/bath_final49_qa.rs</summary>

**New name**

- [run](src/desktop/game/bath_final49_qa.rs#L6), [verify](src/desktop/game/bath_final49_qa.rs#L24)

</details>

<details>
<summary>src/desktop/game/bath_flow203.rs</summary>

**New name**

- [Return](src/desktop/game/bath_flow203.rs#L5), [State](src/desktop/game/bath_flow203.rs#L11), [bath\_cancel\_owns\_input203](src/desktop/game/bath_flow203.rs#L66), [cancel\_bath\_action203](src/desktop/game/bath_flow203.rs#L71), [clear\_quick\_timer203](src/desktop/game/bath_flow203.rs#L47), [consume\_bath\_cancel216](src/desktop/game/bath_flow203.rs#L59), [quick\_shower203](src/desktop/game/bath_flow203.rs#L28), [quick\_shower\_outlet203](src/desktop/game/bath_flow203.rs#L17), [remember\_shower258](src/desktop/game/bath_flow203.rs#L20), [stop\_quick\_shower203](src/desktop/game/bath_flow203.rs#L40)
- [tick\_bath\_reverse203](src/desktop/game/bath_flow203.rs#L143), [tick\_quick\_shower203](src/desktop/game/bath_flow203.rs#L50), [verify203](src/desktop/game/bath_flow203.rs#L189)

</details>

<details>
<summary>src/desktop/game/bath_focus265.rs</summary>

**New name**

- [slab](src/desktop/game/bath_focus265.rs#L4), [sleeve](src/desktop/game/bath_focus265.rs#L20), [verify](src/desktop/game/bath_focus265.rs#L28)

</details>

<details>
<summary>src/desktop/game/bath_mixer254.rs</summary>

**New name**

- [aim](src/desktop/game/bath_mixer254.rs#L82), [mixer\_change\_label254](src/desktop/game/bath_mixer254.rs#L49), [mixer\_outlet254](src/desktop/game/bath_mixer254.rs#L31), [mixer\_outlet\_label254](src/desktop/game/bath_mixer254.rs#L38), [mixer\_part254](src/desktop/game/bath_mixer254.rs#L10), [mixer\_point254](src/desktop/game/bath_mixer254.rs#L28), [mixer\_primary254](src/desktop/game/bath_mixer254.rs#L21), [press](src/desktop/game/bath_mixer254.rs#L83), [verify](src/desktop/game/bath_mixer254.rs#L80)

</details>

<details>
<summary>src/desktop/game/bath_towel204.rs</summary>

**New name**

- [Phase](src/desktop/game/bath_towel204.rs#L7), [State](src/desktop/game/bath_towel204.rs#L9), [Test](src/desktop/game/bath_towel204.rs#L319), [actor\_owns](src/desktop/game/bath_towel204.rs#L22), [bath\_towel\_deposit\_after\_liner254](src/desktop/game/bath_towel204.rs#L505), [dry](src/desktop/game/bath_towel204.rs#L25), [facing225](src/desktop/game/bath_towel204.rs#L514), [flat](src/desktop/game/bath_towel204.rs#L24), [laundry\_occupies\_basket225](src/desktop/game/bath_towel204.rs#L499), [laundry\_target225](src/desktop/game/bath_towel204.rs#L492)
- [native\_laundry225](src/desktop/game/bath_towel204.rs#L584), [next](src/desktop/game/bath_towel204.rs#L20), [offer\_point204](src/desktop/game/bath_towel204.rs#L52), [player\_owns](src/desktop/game/bath_towel204.rs#L21), [probe\_routes204](src/desktop/game/bath_towel204.rs#L291), [safe\_route](src/desktop/game/bath_towel204.rs#L26), [see\_towel\_wrist204](src/desktop/game/bath_towel204.rs#L227), [shelf](src/desktop/game/bath_towel204.rs#L31), [tick\_towel204](src/desktop/game/bath_towel204.rs#L142), [towel\_action204](src/desktop/game/bath_towel204.rs#L92)
- [towel\_actor\_arm204](src/desktop/game/bath_towel204.rs#L210), [towel\_cancel204](src/desktop/game/bath_towel204.rs#L117), [towel\_cancel\_scope223](src/desktop/game/bath_towel204.rs#L33), [towel\_choice225](src/desktop/game/bath_towel204.rs#L527), [towel\_choices204](src/desktop/game/bath_towel204.rs#L77), [towel\_held\_used254](src/desktop/game/bath_towel204.rs#L502), [towel\_hook\_status258](src/desktop/game/bath_towel204.rs#L551), [towel\_laundry\_pose225](src/desktop/game/bath_towel204.rs#L561), [towel\_laundry\_spot225](src/desktop/game/bath_towel204.rs#L521), [towel\_leave226](src/desktop/game/bath_towel204.rs#L60)
- [towel\_leave\_allowed226](src/desktop/game/bath_towel204.rs#L57), [towel\_live210](src/desktop/game/bath_towel204.rs#L312), [towel\_model204](src/desktop/game/bath_towel204.rs#L242), [towel\_player\_held204](src/desktop/game/bath_towel204.rs#L237), [towel\_player\_pose204](src/desktop/game/bath_towel204.rs#L279), [towel\_points225](src/desktop/game/bath_towel204.rs#L510), [towel\_probe204](src/desktop/game/bath_towel204.rs#L68), [towel\_put225](src/desktop/game/bath_towel204.rs#L566), [towel\_request\_allowed204](src/desktop/game/bath_towel204.rs#L38), [towel\_route204](src/desktop/game/bath_towel204.rs#L44)
- [verify\_cancel223](src/desktop/game/bath_towel204.rs#L426), [x\_is\_right](src/desktop/game/bath_towel204.rs#L477)

</details>

<details>
<summary>src/desktop/game/bath_walk2.rs</summary>

**New name**

- [Probe](src/desktop/game/bath_walk2.rs#L5), [act](src/desktop/game/bath_walk2.rs#L228), [aim](src/desktop/game/bath_walk2.rs#L14), [doorpair49](src/desktop/game/bath_walk2.rs#L163), [handset](src/desktop/game/bath_walk2.rs#L117), [near](src/desktop/game/bath_walk2.rs#L207), [press](src/desktop/game/bath_walk2.rs#L17), [tick](src/desktop/game/bath_walk2.rs#L190), [travel](src/desktop/game/bath_walk2.rs#L195), [verify\_front248](src/desktop/game/bath_walk2.rs#L188)
- [view](src/desktop/game/bath_walk2.rs#L23)

</details>

<details>
<summary>src/desktop/game/bath_warmer222.rs</summary>

**New name**

- [Drying](src/desktop/game/bath_warmer222.rs#L2), [Warmer222](src/desktop/game/bath_warmer222.rs#L54), [advance](src/desktop/game/bath_warmer222.rs#L11), [member222](src/desktop/game/bath_warmer222.rs#L55), [native\_check222](src/desktop/game/bath_warmer222.rs#L97), [set](src/desktop/game/bath_warmer222.rs#L10), [uniforms](src/desktop/game/bath_warmer222.rs#L24), [use\_towel](src/desktop/game/bath_warmer222.rs#L9), [warm\_towel251](src/desktop/game/bath_warmer222.rs#L86), [warmer\_act222](src/desktop/game/bath_warmer222.rs#L81)
- [warmer\_allowed222](src/desktop/game/bath_warmer222.rs#L57), [warmer\_choices222](src/desktop/game/bath_warmer222.rs#L63), [warmer\_focus258](src/desktop/game/bath_warmer222.rs#L66), [warmer\_pose222](src/desktop/game/bath_warmer222.rs#L92), [warmer\_tick222](src/desktop/game/bath_warmer222.rs#L87), [warmer\_title222](src/desktop/game/bath_warmer222.rs#L72), [warmer\_towel\_dab222](src/desktop/game/bath_warmer222.rs#L91)

</details>

<details>
<summary>src/desktop/game/bathaccess248_math.rs</summary>

**New name**

- [follow](src/desktop/game/bathaccess248_math.rs#L11), [peak](src/desktop/game/bathaccess248_math.rs#L2)

</details>

<details>
<summary>src/desktop/game/bathair203.glsl</summary>

**New name**

- [bathWetTile203](src/desktop/game/bathair203.glsl#L54), [begin](src/desktop/game/bathair203.glsl#L41), [broad](src/desktop/game/bathair203.glsl#L67), [center](src/desktop/game/bathair203.glsl#L33), [cond](src/desktop/game/bathair203.glsl#L22), [d](src/desktop/game/bathair203.glsl#L4), [deposition](src/desktop/game/bathair203.glsl#L28), [disc](src/desktop/game/bathair203.glsl#L38), [dist](src/desktop/game/bathair203.glsl#L6), [edge49](src/desktop/game/bathair203.glsl#L26)
- [end](src/desktop/game/bathair203.glsl#L42), [film](src/desktop/game/bathair203.glsl#L63), [fingerMask258](src/desktop/game/bathair203.glsl#L3), [fogGlass203](src/desktop/game/bathair203.glsl#L14), [halfAngle](src/desktop/game/bathair203.glsl#L66), [haze](src/desktop/game/bathair203.glsl#L49), [k](src/desktop/game/bathair203.glsl#L37), [key](src/desktop/game/bathair203.glsl#L65), [life](src/desktop/game/bathair203.glsl#L18), [lit](src/desktop/game/bathair203.glsl#L50)
- [micro49](src/desktop/game/bathair203.glsl#L27), [milk](src/desktop/game/bathair203.glsl#L25), [optical](src/desktop/game/bathair203.glsl#L48), [patch](src/desktop/game/bathair203.glsl#L24), [plume](src/desktop/game/bathair203.glsl#L46), [q](src/desktop/game/bathair203.glsl#L10), [rad](src/desktop/game/bathair203.glsl#L34), [rising](src/desktop/game/bathair203.glsl#L45), [room](src/desktop/game/bathair203.glsl#L69), [span](src/desktop/game/bathair203.glsl#L40)
- [steam203](src/desktop/game/bathair203.glsl#L31), [t](src/desktop/game/bathair203.glsl#L5), [tight](src/desktop/game/bathair203.glsl#L68), [u](src/desktop/game/bathair203.glsl#L35), [vv](src/desktop/game/bathair203.glsl#L36), [wet](src/desktop/game/bathair203.glsl#L64), [wipeMask203](src/desktop/game/bathair203.glsl#L9), [wipe](src/desktop/game/bathair203.glsl#L16), [y](src/desktop/game/bathair203.glsl#L62)

</details>

<details>
<summary>src/desktop/game/bathair203.rs</summary>

**New name**

- [Air](src/desktop/game/bathair203.rs#L13), [FingerTrace258](src/desktop/game/bathair203.rs#L11), [Wipe](src/desktop/game/bathair203.rs#L9), [angle](src/desktop/game/bathair203.rs#L259), [bath\_air\_act203](src/desktop/game/bathair203.rs#L154), [bath\_air\_choices203](src/desktop/game/bathair203.rs#L116), [bath\_air\_tick203](src/desktop/game/bathair203.rs#L107), [bath\_air\_wipe\_hit203](src/desktop/game/bathair203.rs#L151), [bath\_finger\_input258](src/desktop/game/bathair203.rs#L127), [blade](src/desktop/game/bathair203.rs#L262)
- [edge](src/desktop/game/bathair203.rs#L260), [finger\_contact258](src/desktop/game/bathair203.rs#L58), [fragment](src/desktop/game/bathair203.rs#L238), [gate](src/desktop/game/bathair203.rs#L26), [glass\_hit](src/desktop/game/bathair203.rs#L96), [hub](src/desktop/game/bathair203.rs#L264), [mark](src/desktop/game/bathair203.rs#L265), [member](src/desktop/game/bathair203.rs#L105), [move\_toward](src/desktop/game/bathair203.rs#L23), [native\_check203](src/desktop/game/bathair203.rs#L170)
- [q](src/desktop/game/bathair203.rs#L257), [r](src/desktop/game/bathair203.rs#L258), [release258](src/desktop/game/bathair203.rs#L61), [ring](src/desktop/game/bathair203.rs#L261), [segment258](src/desktop/game/bathair203.rs#L47), [tick](src/desktop/game/bathair203.rs#L30), [trace\_uniform258](src/desktop/game/bathair203.rs#L51), [uniforms](src/desktop/game/bathair203.rs#L70), [visual203](src/desktop/game/bathair203.rs#L75), [wipe](src/desktop/game/bathair203.rs#L66)

</details>

<details>
<summary>src/desktop/game/bathcomfort2.rs</summary>

**New name**

- [AudioLevels](src/desktop/game/bathcomfort2.rs#L3), [heat\_memory](src/desktop/game/bathcomfort2.rs#L16), [levels](src/desktop/game/bathcomfort2.rs#L12), [step](src/desktop/game/bathcomfort2.rs#L6)

</details>

<details>
<summary>src/desktop/game/bathdaily203.rs</summary>

**New name**

- [Active](src/desktop/game/bathdaily203.rs#L13), [State](src/desktop/game/bathdaily203.rs#L15), [band](src/desktop/game/bathdaily203.rs#L17), [bath\_daily203\_can](src/desktop/game/bathdaily203.rs#L51), [bath\_daily203\_cancel](src/desktop/game/bathdaily203.rs#L64), [bath\_daily203\_do](src/desktop/game/bathdaily203.rs#L56), [bath\_daily203\_pose](src/desktop/game/bathdaily203.rs#L97), [bath\_daily203\_tick](src/desktop/game/bathdaily203.rs#L68), [bath\_daily248\_camera\_offset](src/desktop/game/bathdaily203.rs#L39), [bath\_daily248\_lean\_peak](src/desktop/game/bathdaily203.rs#L40)
- [daily203\_free](src/desktop/game/bathdaily203.rs#L46), [ergonomics229](src/desktop/game/bathdaily203.rs#L221), [is\_running204](src/desktop/game/bathdaily203.rs#L20), [native\_check](src/desktop/game/bathdaily203.rs#L170), [occupied204](src/desktop/game/bathdaily203.rs#L19), [shower\_hands251](src/desktop/game/bathdaily203.rs#L33), [smooth](src/desktop/game/bathdaily203.rs#L16), [visual](src/desktop/game/bathdaily203.rs#L21)

</details>

<details>
<summary>src/desktop/game/bathhands258_math.rs</summary>

**New name**

- [coat](src/desktop/game/bathhands258_math.rs#L11), [ease](src/desktop/game/bathhands258_math.rs#L6), [rub](src/desktop/game/bathhands258_math.rs#L8)

</details>

<details>
<summary>src/desktop/game/bathhandset205.rs</summary>

**New name**

- [Handset205](src/desktop/game/bathhandset205.rs#L14), [Stage](src/desktop/game/bathhandset205.rs#L12), [active](src/desktop/game/bathhandset205.rs#L115), [cable](src/desktop/game/bathhandset205.rs#L43), [commit](src/desktop/game/bathhandset205.rs#L125), [curve](src/desktop/game/bathhandset205.rs#L22), [default](src/desktop/game/bathhandset205.rs#L19), [guide254](src/desktop/game/bathhandset205.rs#L117), [handset\_action205](src/desktop/game/bathhandset205.rs#L184), [handset\_can205](src/desktop/game/bathhandset205.rs#L178)
- [handset\_cancel215](src/desktop/game/bathhandset205.rs#L202), [handset\_hand205](src/desktop/game/bathhandset205.rs#L285), [handset\_sight205](src/desktop/game/bathhandset205.rs#L162), [handset\_spot205](src/desktop/game/bathhandset205.rs#L172), [handset\_tick205](src/desktop/game/bathhandset205.rs#L208), [handset\_water230](src/desktop/game/bathhandset205.rs#L193), [holding](src/desktop/game/bathhandset205.rs#L116), [hose](src/desktop/game/bathhandset205.rs#L30), [length](src/desktop/game/bathhandset205.rs#L35), [position](src/desktop/game/bathhandset205.rs#L79)
- [press](src/desktop/game/bathhandset205.rs#L232), [rest](src/desktop/game/bathhandset205.rs#L26), [returning](src/desktop/game/bathhandset205.rs#L121), [rigid](src/desktop/game/bathhandset205.rs#L76), [sound\_sources223](src/desktop/game/bathhandset205.rs#L90), [start](src/desktop/game/bathhandset205.rs#L118), [step](src/desktop/game/bathhandset205.rs#L129), [verify\_native205](src/desktop/game/bathhandset205.rs#L229), [verify\_screen\_handset240](src/desktop/game/bathhandset205.rs#L306)

</details>

<details>
<summary>src/desktop/game/bathimpact205.rs</summary>

**New name**

- [Impact](src/desktop/game/bathimpact205.rs#L3), [active](src/desktop/game/bathimpact205.rs#L9), [tick](src/desktop/game/bathimpact205.rs#L10)

</details>

<details>
<summary>src/desktop/game/bathimpact258_math.rs</summary>

**New name**

- [Hit](src/desktop/game/bathimpact258_math.rs#L4), [first](src/desktop/game/bathimpact258_math.rs#L23), [inside](src/desktop/game/bathimpact258_math.rs#L11), [point](src/desktop/game/bathimpact258_math.rs#L20), [width](src/desktop/game/bathimpact258_math.rs#L5)

</details>

<details>
<summary>src/desktop/game/bathkit204.rs</summary>

**New name**

- [Run](src/desktop/game/bathkit204.rs#L15), [State](src/desktop/game/bathkit204.rs#L17), [bath\_kit204\_act](src/desktop/game/bathkit204.rs#L96), [bath\_kit204\_anchor](src/desktop/game/bathkit204.rs#L53), [bath\_kit204\_busy](src/desktop/game/bathkit204.rs#L40), [bath\_kit204\_can](src/desktop/game/bathkit204.rs#L83), [bath\_kit204\_label](src/desktop/game/bathkit204.rs#L41), [bath\_kit204\_pose](src/desktop/game/bathkit204.rs#L172), [bath\_kit204\_tick](src/desktop/game/bathkit204.rs#L115), [bath\_kit\_cancel205](src/desktop/game/bathkit204.rs#L107)
- [bath\_kit\_reserve226](src/desktop/game/bathkit204.rs#L66), [cotton\_wipe254](src/desktop/game/bathkit204.rs#L39), [duration](src/desktop/game/bathkit204.rs#L18), [kit\_hint251](src/desktop/game/bathkit204.rs#L70), [native\_check](src/desktop/game/bathkit204.rs#L283), [place](src/desktop/game/bathkit204.rs#L20), [smooth](src/desktop/game/bathkit204.rs#L19), [travel](src/desktop/game/bathkit204.rs#L21)

</details>

<details>
<summary>src/desktop/game/bathlight192.rs</summary>

**New name**

- [across](src/desktop/game/bathlight192.rs#L37), [aim](src/desktop/game/bathlight192.rs#L27), [bathAuxBounce192](src/desktop/game/bathlight192.rs#L18), [bounce](src/desktop/game/bathlight192.rs#L44), [d](src/desktop/game/bathlight192.rs#L24), [direct](src/desktop/game/bathlight192.rs#L29), [dx](src/desktop/game/bathlight192.rs#L35), [dz](src/desktop/game/bathlight192.rs#L36), [edge](src/desktop/game/bathlight192.rs#L38), [fall](src/desktop/game/bathlight192.rs#L39)
- [floor](src/desktop/game/bathlight192.rs#L40), [fragment](src/desktop/game/bathlight192.rs#L13), [glass](src/desktop/game/bathlight192.rs#L58), [levels](src/desktop/game/bathlight192.rs#L3), [localLivingLight](src/desktop/game/bathlight192.rs#L50), [lower](src/desktop/game/bathlight192.rs#L28), [nd](src/desktop/game/bathlight192.rs#L26), [opal](src/desktop/game/bathlight192.rs#L59), [r2](src/desktop/game/bathlight192.rs#L25), [result192](src/desktop/game/bathlight192.rs#L22)
- [soft](src/desktop/game/bathlight192.rs#L41)

</details>

<details>
<summary>src/desktop/game/bathliner204.rs</summary>

**New name**

- [Liner](src/desktop/game/bathliner204.rs#L8), [Move](src/desktop/game/bathliner204.rs#L6), [bath\_liner204\_anchor](src/desktop/game/bathliner204.rs#L26), [bath\_liner204\_available](src/desktop/game/bathliner204.rs#L30), [bath\_liner204\_can](src/desktop/game/bathliner204.rs#L39), [bath\_liner204\_do](src/desktop/game/bathliner204.rs#L42), [bath\_liner204\_hands](src/desktop/game/bathliner204.rs#L90), [bath\_liner204\_tick](src/desktop/game/bathliner204.rs#L69), [bath\_liner204\_words](src/desktop/game/bathliner204.rs#L57), [bath\_liner\_cancel205](src/desktop/game/bathliner204.rs#L61)
- [bath\_liner\_fixture254](src/desktop/game/bathliner204.rs#L56), [bath\_liner\_start\_towel254](src/desktop/game/bathliner204.rs#L50), [bath\_liner\_towel\_allowed254](src/desktop/game/bathliner204.rs#L47), [native\_check](src/desktop/game/bathliner204.rs#L112), [p](src/desktop/game/bathliner204.rs#L20), [path](src/desktop/game/bathliner204.rs#L10), [pose](src/desktop/game/bathliner204.rs#L21), [running](src/desktop/game/bathliner204.rs#L18), [ss](src/desktop/game/bathliner204.rs#L9), [stowed](src/desktop/game/bathliner204.rs#L19)
- [verify\_wear215](src/desktop/game/bathliner204.rs#L158), [visual\_wear215](src/desktop/game/bathliner204.rs#L135)

</details>

<details>
<summary>src/desktop/game/bathmakeup205.rs</summary>

**New name**

- [State](src/desktop/game/bathmakeup205.rs#L6), [angle](src/desktop/game/bathmakeup205.rs#L8), [makeup205\_anchor](src/desktop/game/bathmakeup205.rs#L12), [native\_check](src/desktop/game/bathmakeup205.rs#L26), [removed\_mount269](src/desktop/game/bathmakeup205.rs#L14), [step](src/desktop/game/bathmakeup205.rs#L9)

</details>

<details>
<summary>src/desktop/game/bathprivacy203.rs</summary>

**New name**

- [Privacy](src/desktop/game/bathprivacy203.rs#L3), [approach](src/desktop/game/bathprivacy203.rs#L16), [arm](src/desktop/game/bathprivacy203.rs#L29), [bath\_echo\_amount227](src/desktop/game/bathprivacy203.rs#L42), [bath\_echo](src/desktop/game/bathprivacy203.rs#L39), [expired226](src/desktop/game/bathprivacy203.rs#L31), [fade\_vent](src/desktop/game/bathprivacy203.rs#L48), [knock\_live217](src/desktop/game/bathprivacy203.rs#L79), [pending226](src/desktop/game/bathprivacy203.rs#L30), [permitted](src/desktop/game/bathprivacy203.rs#L10)
- [reply226](src/desktop/game/bathprivacy203.rs#L32), [set](src/desktop/game/bathprivacy203.rs#L13), [tick\_arm](src/desktop/game/bathprivacy203.rs#L23)

</details>

<details>
<summary>src/desktop/game/bathscreen2.glsl</summary>

**New name**

- [a](src/desktop/game/bathscreen2.glsl#L19), [aa](src/desktop/game/bathscreen2.glsl#L18), [bathScreenSurface2](src/desktop/game/bathscreen2.glsl#L3), [bead](src/desktop/game/bathscreen2.glsl#L42), [body](src/desktop/game/bathscreen2.glsl#L39), [d](src/desktop/game/bathscreen2.glsl#L40), [dropHashScreen2](src/desktop/game/bathscreen2.glsl#L2), [dx](src/desktop/game/bathscreen2.glsl#L34), [dy](src/desktop/game/bathscreen2.glsl#L33), [edgeDist](src/desktop/game/bathscreen2.glsl#L10)
- [facing](src/desktop/game/bathscreen2.glsl#L5), [fleck](src/desktop/game/bathscreen2.glsl#L46), [frost](src/desktop/game/bathscreen2.glsl#L21), [g](src/desktop/game/bathscreen2.glsl#L47), [glass](src/desktop/game/bathscreen2.glsl#L23), [h](src/desktop/game/bathscreen2.glsl#L29), [heavy49](src/desktop/game/bathscreen2.glsl#L38), [inGlass](src/desktop/game/bathscreen2.glsl#L11), [ix](src/desktop/game/bathscreen2.glsl#L28), [lane](src/desktop/game/bathscreen2.glsl#L30)
- [li](src/desktop/game/bathscreen2.glsl#L20), [n](src/desktop/game/bathscreen2.glsl#L4), [q](src/desktop/game/bathscreen2.glsl#L8), [r](src/desktop/game/bathscreen2.glsl#L7), [row](src/desktop/game/bathscreen2.glsl#L32), [run](src/desktop/game/bathscreen2.glsl#L35), [select](src/desktop/game/bathscreen2.glsl#L36), [side](src/desktop/game/bathscreen2.glsl#L45), [size49](src/desktop/game/bathscreen2.glsl#L37), [strike](src/desktop/game/bathscreen2.glsl#L14)
- [tail](src/desktop/game/bathscreen2.glsl#L43), [wet](src/desktop/game/bathscreen2.glsl#L15), [width](src/desktop/game/bathscreen2.glsl#L41), [y](src/desktop/game/bathscreen2.glsl#L31), [yrun](src/desktop/game/bathscreen2.glsl#L13), [zrun](src/desktop/game/bathscreen2.glsl#L12)

</details>

<details>
<summary>src/desktop/game/bathscreen2.rs</summary>

**New name**

- [bath\_screen\_enabled2](src/desktop/game/bathscreen2.rs#L13), [bath\_screen\_pose2](src/desktop/game/bathscreen2.rs#L24), [blocks\_hand240](src/desktop/game/bathscreen2.rs#L4), [editing](src/desktop/game/bathscreen2.rs#L74), [inject](src/desktop/game/bathscreen2.rs#L55), [native\_check](src/desktop/game/bathscreen2.rs#L40), [screen2](src/desktop/game/bathscreen2.rs#L63)

</details>

<details>
<summary>src/desktop/game/bathservice229.rs</summary>

**New name**

- [Service](src/desktop/game/bathservice229.rs#L6), [debug\_action254](src/desktop/game/bathservice229.rs#L15), [service\_act229](src/desktop/game/bathservice229.rs#L28), [service\_choices229](src/desktop/game/bathservice229.rs#L22), [tick](src/desktop/game/bathservice229.rs#L10), [value](src/desktop/game/bathservice229.rs#L8), [verify](src/desktop/game/bathservice229.rs#L36), [visual](src/desktop/game/bathservice229.rs#L9)

</details>

<details>
<summary>src/desktop/game/bathsoap241_math.rs</summary>

**New name**

- [airborne](src/desktop/game/bathsoap241_math.rs#L17), [departure](src/desktop/game/bathsoap241_math.rs#L16), [palms](src/desktop/game/bathsoap241_math.rs#L13), [pump](src/desktop/game/bathsoap241_math.rs#L10), [smooth](src/desktop/game/bathsoap241_math.rs#L9)

</details>

<details>
<summary>src/desktop/game/bathwater203_state.rs</summary>

**New name**

- [Drain203](src/desktop/game/bathwater203_state.rs#L20), [Heat203](src/desktop/game/bathwater203_state.rs#L14), [Mixer203](src/desktop/game/bathwater203_state.rs#L22), [Outlet203](src/desktop/game/bathwater203_state.rs#L2), [Strength203](src/desktop/game/bathwater203_state.rs#L8), [cycle](src/desktop/game/bathwater203_state.rs#L4), [drain\_rate](src/desktop/game/bathwater203_state.rs#L29), [id](src/desktop/game/bathwater203_state.rs#L5), [occupied254\_retains\_partial\_without\_a\_water\_feed](src/desktop/game/bathwater203_state.rs#L91), [tick](src/desktop/game/bathwater203_state.rs#L36)
- [value](src/desktop/game/bathwater203_state.rs#L11)

</details>

<details>
<summary>src/desktop/game/bathwater204.rs</summary>

**New name**

- [WaterSound](src/desktop/game/bathwater204.rs#L2), [active](src/desktop/game/bathwater204.rs#L7), [new](src/desktop/game/bathwater204.rs#L6), [tick](src/desktop/game/bathwater204.rs#L8)

</details>

<details>
<summary>src/desktop/game/bathwater_final49.rs</summary>

**New name**

- [Outlet49](src/desktop/game/bathwater_final49.rs#L3), [drain](src/desktop/game/bathwater_final49.rs#L20), [smooth](src/desktop/game/bathwater_final49.rs#L19), [step](src/desktop/game/bathwater_final49.rs#L6), [values](src/desktop/game/bathwater_final49.rs#L5)

</details>

<details>
<summary>src/desktop/game/bed_trace146.glsl</summary>

**New name**

- [a](src/desktop/game/bed_trace146.glsl#L15), [at](src/desktop/game/bed_trace146.glsl#L27), [center](src/desktop/game/bed_trace146.glsl#L23), [ch](src/desktop/game/bed_trace146.glsl#L14), [coverTop](src/desktop/game/bed_trace146.glsl#L29), [cover](src/desktop/game/bed_trace146.glsl#L22), [enter](src/desktop/game/bed_trace146.glsl#L37), [fixedTop](src/desktop/game/bed_trace146.glsl#L28), [invert](src/desktop/game/bed_trace146.glsl#L34), [kn](src/desktop/game/bed_trace146.glsl#L16)
- [lo](src/desktop/game/bed_trace146.glsl#L36), [phoneBedBlocked146](src/desktop/game/bed_trace146.glsl#L48), [phoneBedRead146](src/desktop/game/bed_trace146.glsl#L5), [phoneBedTop146](src/desktop/game/bed_trace146.glsl#L21), [phoneCaseBlocks146](src/desktop/game/bed_trace146.glsl#L33), [phoneFoldOffset146](src/desktop/game/bed_trace146.glsl#L12), [q](src/desktop/game/bed_trace146.glsl#L55), [span](src/desktop/game/bed_trace146.glsl#L50), [start](src/desktop/game/bed_trace146.glsl#L51), [t0](src/desktop/game/bed_trace146.glsl#L41)
- [unshift](src/desktop/game/bed_trace146.glsl#L24), [waves](src/desktop/game/bed_trace146.glsl#L17), [x](src/desktop/game/bed_trace146.glsl#L13)

</details>

<details>
<summary>src/desktop/game/beverages.rs</summary>

**New name**

- [BarSocket](src/desktop/game/beverages.rs#L180), [Drinks](src/desktop/game/beverages.rs#L249), [Item](src/desktop/game/beverages.rs#L238), [accessible\_surface](src/desktop/game/beverages.rs#L638), [aim](src/desktop/game/beverages.rs#L1392), [aimed\_bar\_spot](src/desktop/game/beverages.rs#L727), [animate\_beverage](src/desktop/game/beverages.rs#L850), [bar\_fill\_pose](src/desktop/game/beverages.rs#L69), [bar\_marker](src/desktop/game/beverages.rs#L742), [bar\_objective108](src/desktop/game/beverages.rs#L608)
- [bar\_reachable](src/desktop/game/beverages.rs#L42), [bar\_spot\_open](src/desktop/game/beverages.rs#L676), [beverage\_base109](src/desktop/game/beverages.rs#L644), [beverage\_choices](src/desktop/game/beverages.rs#L757), [beverage\_destination120](src/desktop/game/beverages.rs#L655), [beverage\_hint108](src/desktop/game/beverages.rs#L517), [beverage\_home\_target108](src/desktop/game/beverages.rs#L533), [beverage\_label](src/desktop/game/beverages.rs#L806), [beverage\_pose](src/desktop/game/beverages.rs#L973), [beverage\_returnable](src/desktop/game/beverages.rs#L511)
- [beverage\_spot\_choices](src/desktop/game/beverages.rs#L707), [beverage\_step](src/desktop/game/beverages.rs#L869), [beverage\_stock\_pose](src/desktop/game/beverages.rs#L956), [can\_add\_flavor](src/desktop/game/beverages.rs#L1803), [can\_mix\_from](src/desktop/game/beverages.rs#L47), [can\_offer\_drink](src/desktop/game/beverages.rs#L699), [centre](src/desktop/game/beverages.rs#L175), [check](src/desktop/game/beverages.rs#L1517), [chill\_pose](src/desktop/game/beverages.rs#L288), [cookbook\_drink\_stock](src/desktop/game/beverages.rs#L359)
- [cookbook\_mix\_status](src/desktop/game/beverages.rs#L370), [cookbook\_mix\_stock115](src/desktop/game/beverages.rs#L367), [crush\_bit](src/desktop/game/beverages.rs#L10), [default](src/desktop/game/beverages.rs#L268), [door\_drink](src/desktop/game/beverages.rs#L119), [drink\_prompt\_anchor108](src/desktop/game/beverages.rs#L584), [fillable](src/desktop/game/beverages.rs#L273), [flavor\_access](src/desktop/game/beverages.rs#L1775), [flavor\_choices](src/desktop/game/beverages.rs#L1789), [flavor\_commit](src/desktop/game/beverages.rs#L1799)
- [flavor\_destination120](src/desktop/game/beverages.rs#L1757), [flavor\_glass\_destination120](src/desktop/game/beverages.rs#L1765), [flavor\_hand\_pose](src/desktop/game/beverages.rs#L1847), [flavor\_label](src/desktop/game/beverages.rs#L1808), [flavor\_name](src/desktop/game/beverages.rs#L1747), [flavor\_origin](src/desktop/game/beverages.rs#L1754), [flavor\_pose](src/desktop/game/beverages.rs#L1814), [flavor\_rebased](src/desktop/game/beverages.rs#L1750), [flavor\_start](src/desktop/game/beverages.rs#L1794), [flavor\_targets](src/desktop/game/beverages.rs#L1781)
- [foot](src/desktop/game/beverages.rs#L243), [fresh](src/desktop/game/beverages.rs#L240), [gin101](src/desktop/game/beverages.rs#L1105), [gin\_recipe](src/desktop/game/beverages.rs#L351), [glass\_home\_clear108](src/desktop/game/beverages.rs#L559), [glass\_home\_target108](src/desktop/game/beverages.rs#L565), [gripped\_packages105](src/desktop/game/beverages.rs#L1334), [guest\_drink](src/desktop/game/beverages.rs#L319), [guest\_placed109](src/desktop/game/beverages.rs#L307), [guest\_servable109](src/desktop/game/beverages.rs#L304)
- [has\_gin](src/desktop/game/beverages.rs#L357), [held\_drink\_fallback108](src/desktop/game/beverages.rs#L580), [held\_title108](src/desktop/game/beverages.rs#L402), [held\_view119](src/desktop/game/beverages.rs#L388), [home\_at](src/desktop/game/beverages.rs#L154), [hud](src/desktop/game/beverages.rs#L422), [inspection](src/desktop/game/beverages.rs#L13), [kitchen\_direct\_action108](src/desktop/game/beverages.rs#L619), [name](src/desktop/game/beverages.rs#L117), [named\_bases](src/desktop/game/beverages.rs#L215)
- [needs\_ice112](src/desktop/game/beverages.rs#L350), [niche\_transfer](src/desktop/game/beverages.rs#L205), [opening\_grip](src/desktop/game/beverages.rs#L127), [origin\_at](src/desktop/game/beverages.rs#L335), [origin](src/desktop/game/beverages.rs#L334), [packages104](src/desktop/game/beverages.rs#L1388), [partial125](src/desktop/game/beverages.rs#L1152), [partial\_stock125](src/desktop/game/beverages.rs#L1174), [partial\_tick125](src/desktop/game/beverages.rs#L1169), [placed\_drink\_settings](src/desktop/game/beverages.rs#L462)
- [placement\_qa109](src/desktop/game/beverages.rs#L1910), [press](src/desktop/game/beverages.rs#L22), [qa\_guest\_drink](src/desktop/game/beverages.rs#L330), [qa\_hold\_guest109](src/desktop/game/beverages.rs#L314), [restock\_hidden](src/desktop/game/beverages.rs#L338), [restock\_ice\_hidden](src/desktop/game/beverages.rs#L276), [restore\_placed\_drinks](src/desktop/game/beverages.rs#L481), [restore\_shelf](src/desktop/game/beverages.rs#L378), [run](src/desktop/game/beverages.rs#L1111), [shelf\_snapshot](src/desktop/game/beverages.rs#L373)
- [shelf\_yaw](src/desktop/game/beverages.rs#L120), [shelf](src/desktop/game/beverages.rs#L174), [source\_fill\_pose](src/desktop/game/beverages.rs#L53), [spot\_label](src/desktop/game/beverages.rs#L221), [spot\_name](src/desktop/game/beverages.rs#L216), [start\_beverage\_spot](src/desktop/game/beverages.rs#L748), [start\_beverage](src/desktop/game/beverages.rs#L832), [start\_free\_drink](src/desktop/game/beverages.rs#L844), [stash](src/desktop/game/beverages.rs#L344), [step\_cold](src/desktop/game/beverages.rs#L279)
- [transfer\_yaw](src/desktop/game/beverages.rs#L123), [verify\_placed\_settings](src/desktop/game/beverages.rs#L1860), [view](src/desktop/game/beverages.rs#L1195), [volumes](src/desktop/game/beverages.rs#L296), [wheel\_can167](src/desktop/game/beverages.rs#L1935)

</details>

<details>
<summary>src/desktop/game/capture_windows.rs</summary>

**Edited region**

- [Device](src/desktop/game/capture_windows.rs#L105), [open](src/desktop/game/capture_windows.rs#L33), [read](src/desktop/game/capture_windows.rs#L183)

**New name**

- [MonitorSource](src/desktop/game/capture_windows.rs#L67), [allocate](src/desktop/game/capture_windows.rs#L154), [detail](src/desktop/game/capture_windows.rs#L38), [monitor\_source](src/desktop/game/capture_windows.rs#L74), [open\_portal](src/desktop/game/capture_windows.rs#L34), [open\_source](src/desktop/game/capture_windows.rs#L124), [same\_rect](src/desktop/game/capture_windows.rs#L103), [sources](src/desktop/game/capture_windows.rs#L97), [unavailable](src/desktop/game/capture_windows.rs#L62), [wide\_string](src/desktop/game/capture_windows.rs#L73)

</details>

<details>
<summary>src/desktop/game/carry.rs</summary>

**Edited region**

- [lift\_ready](src/desktop/game/carry.rs#L70)

</details>

<details>
<summary>src/desktop/game/control.rs</summary>

**New name**

- [desk\_adjust141](src/desktop/game/control.rs#L51), [desk\_click138](src/desktop/game/control.rs#L64), [monitor\_aim\_uv141](src/desktop/game/control.rs#L40), [remember\_desk\_view138](src/desktop/game/control.rs#L47)

**Edited region**

- [enter\_monitor](src/desktop/game/control.rs#L85), [exit\_monitor](src/desktop/game/control.rs#L115), [monitor\_hud](src/desktop/game/control.rs#L177)

</details>

<details>
<summary>src/desktop/game/cookflow91.rs</summary>

**New name**

- [Hobs](src/desktop/game/cookflow91.rs#L32), [Oven](src/desktop/game/cookflow91.rs#L14), [checks](src/desktop/game/cookflow91.rs#L112), [cook\_control\_label](src/desktop/game/cookflow91.rs#L65), [cook\_controls](src/desktop/game/cookflow91.rs#L53), [cook\_flow](src/desktop/game/cookflow91.rs#L106), [cycle](src/desktop/game/cookflow91.rs#L36), [energy](src/desktop/game/cookflow91.rs#L35), [factor](src/desktop/game/cookflow91.rs#L29), [labels](src/desktop/game/cookflow91.rs#L22)
- [next](src/desktop/game/cookflow91.rs#L21), [point](src/desktop/game/cookflow91.rs#L43), [seconds](src/desktop/game/cookflow91.rs#L20), [size](src/desktop/game/cookflow91.rs#L48), [step](src/desktop/game/cookflow91.rs#L37), [use\_cook\_control](src/desktop/game/cookflow91.rs#L78), [view](src/desktop/game/cookflow91.rs#L157)

</details>

<details>
<summary>src/desktop/game/cooking108.rs</summary>

**New name**

- [Effect](src/desktop/game/cooking108.rs#L73), [Focus](src/desktop/game/cooking108.rs#L13), [Input](src/desktop/game/cooking108.rs#L69), [add](src/desktop/game/cooking108.rs#L62), [advance\_drop](src/desktop/game/cooking108.rs#L162), [blend\_goal112](src/desktop/game/cooking108.rs#L418), [choose](src/desktop/game/cooking108.rs#L56), [contact\_site](src/desktop/game/cooking108.rs#L43), [cooking108\_commit](src/desktop/game/cooking108.rs#L249), [cooking108\_focus](src/desktop/game/cooking108.rs#L202)
- [cooking108\_galley\_pose](src/desktop/game/cooking108.rs#L233), [cooking108\_hand](src/desktop/game/cooking108.rs#L370), [cooking108\_input](src/desktop/game/cooking108.rs#L285), [cooking108\_oven\_ray](src/desktop/game/cooking108.rs#L175), [cooking108\_owns\_aim](src/desktop/game/cooking108.rs#L210), [cooking108\_spatial](src/desktop/game/cooking108.rs#L172), [cooking108\_view](src/desktop/game/cooking108.rs#L447), [feed](src/desktop/game/cooking108.rs#L101), [ingredient](src/desktop/game/cooking108.rs#L61), [owns](src/desktop/game/cooking108.rs#L8)
- [rinse\_live109](src/desktop/game/cooking108.rs#L216), [rinse\_produce\_pose109](src/desktop/game/cooking108.rs#L222), [rinse\_signal109](src/desktop/game/cooking108.rs#L96), [site](src/desktop/game/cooking108.rs#L31), [smoothie\_flow120](src/desktop/game/cooking108.rs#L557), [stir\_turn109](src/desktop/game/cooking108.rs#L77), [target](src/desktop/game/cooking108.rs#L15), [tr](src/desktop/game/cooking108.rs#L6), [tray\_point](src/desktop/game/cooking108.rs#L26), [verify](src/desktop/game/cooking108.rs#L656)

</details>

<details>
<summary>src/desktop/game/curtain_control.rs</summary>

**New name**

- [curtain\_quick\_action](src/desktop/game/curtain_control.rs#L5), [preview](src/desktop/game/curtain_control.rs#L27), [verify](src/desktop/game/curtain_control.rs#L16)

</details>

<details>
<summary>src/desktop/game/curtain_motion.rs</summary>

**New name**

- [Follow](src/desktop/game/curtain_motion.rs#L5), [advance](src/desktop/game/curtain_motion.rs#L60), [damped](src/desktop/game/curtain_motion.rs#L12), [step](src/desktop/game/curtain_motion.rs#L32), [update\_curtain\_motion](src/desktop/game/curtain_motion.rs#L44), [verify](src/desktop/game/curtain_motion.rs#L58)

</details>

<details>
<summary>src/desktop/game/decor.rs</summary>

**New name**

- [KitchenFinish](src/desktop/game/decor.rs#L562), [accents](src/desktop/game/decor.rs#L488), [apply](src/desktop/game/decor.rs#L146), [bath\_screen\_block258](src/desktop/game/decor.rs#L113), [cancel](src/desktop/game/decor.rs#L145), [curtain\_group](src/desktop/game/decor.rs#L77), [finish\_slot](src/desktop/game/decor.rs#L592), [for\_surface](src/desktop/game/decor.rs#L564), [kitchen\_preset\_slot](src/desktop/game/decor.rs#L58), [kitchen\_preview](src/desktop/game/decor.rs#L187)
- [materials115](src/desktop/game/decor.rs#L153), [preview\_appliance\_enamel](src/desktop/game/decor.rs#L540), [preview\_curtain\_fabrics](src/desktop/game/decor.rs#L526), [preview\_kitchen](src/desktop/game/decor.rs#L530), [preview](src/desktop/game/decor.rs#L550), [qa\_curtain\_materials](src/desktop/game/decor.rs#L724), [qa\_kitchen\_palettes](src/desktop/game/decor.rs#L626), [qa\_validate](src/desktop/game/decor.rs#L762), [slot](src/desktop/game/decor.rs#L576), [sync\_bath\_screen\_block258](src/desktop/game/decor.rs#L123)

**Edited region**

- [Decor](src/desktop/game/decor.rs#L82), [bounds](src/desktop/game/decor.rs#L182), [camera](src/desktop/game/decor.rs#L189), [current](src/desktop/game/decor.rs#L148), [floors](src/desktop/game/decor.rs#L168), [open](src/desktop/game/decor.rs#L137), [panel](src/desktop/game/decor.rs#L206), [papers](src/desktop/game/decor.rs#L157), [set\_decor](src/desktop/game/decor.rs#L94)

</details>

<details>
<summary>src/desktop/game/dining.rs</summary>

**New name**

- [verify\_layout184](src/desktop/game/dining.rs#L9)

**Edited region**

- [start\_dining](src/desktop/game/dining.rs#L106)

</details>

<details>
<summary>src/desktop/game/dinner.rs</summary>

**New name**

- [MealPose](src/desktop/game/dinner.rs#L45), [Meal](src/desktop/game/dinner.rs#L6), [at\_table](src/desktop/game/dinner.rs#L16), [commit\_meal\_action](src/desktop/game/dinner.rs#L126), [counter](src/desktop/game/dinner.rs#L19), [dinner\_pose](src/desktop/game/dinner.rs#L164), [foot](src/desktop/game/dinner.rs#L25), [landing\_origin](src/desktop/game/dinner.rs#L30), [loose\_pose](src/desktop/game/dinner.rs#L63), [loose\_volumes](src/desktop/game/dinner.rs#L55)
- [may\_put\_meal](src/desktop/game/dinner.rs#L82), [meal\_hands\_busy](src/desktop/game/dinner.rs#L78), [meal\_preview109](src/desktop/game/dinner.rs#L93), [origin](src/desktop/game/dinner.rs#L22), [rest](src/desktop/game/dinner.rs#L34), [snack\_placed](src/desktop/game/dinner.rs#L54), [start\_free\_meal](src/desktop/game/dinner.rs#L71), [take\_meal\_at](src/desktop/game/dinner.rs#L102), [valid\_meal\_action](src/desktop/game/dinner.rs#L118)

</details>

<details>
<summary>src/desktop/game/doortrace565.rs</summary>

**New name**

- [Sample](src/desktop/game/doortrace565.rs#L11), [Scope](src/desktop/game/doortrace565.rs#L74), [Trace](src/desktop/game/doortrace565.rs#L12), [bath577\_running](src/desktop/game/doortrace565.rs#L19), [bath577\_start](src/desktop/game/doortrace565.rs#L16), [event](src/desktop/game/doortrace565.rs#L49), [frequency](src/desktop/game/doortrace565.rs#L10), [init](src/desktop/game/doortrace565.rs#L22), [opt](src/desktop/game/doortrace565.rs#L56), [outcome](src/desktop/game/doortrace565.rs#L81)
- [pose](src/desktop/game/doortrace565.rs#L58), [qpc](src/desktop/game/doortrace565.rs#L8), [scope](src/desktop/game/doortrace565.rs#L76), [shader\_scope](src/desktop/game/doortrace565.rs#L77), [tri](src/desktop/game/doortrace565.rs#L55)

</details>

<details>
<summary>src/desktop/game/drag109.rs</summary>

**New name**

- [AwaitGrip165](src/desktop/game/drag109.rs#L50), [Drag](src/desktop/game/drag109.rs#L52), [Fixture](src/desktop/game/drag109.rs#L1140), [Grab](src/desktop/game/drag109.rs#L37), [appliance164](src/desktop/game/drag109.rs#L16), [aux164](src/desktop/game/drag109.rs#L17), [bath\_curtain196](src/desktop/game/drag109.rs#L18), [bathroom\_catch197](src/desktop/game/drag109.rs#L556), [bathroom\_grab49](src/desktop/game/drag109.rs#L295), [bathroom\_manual197](src/desktop/game/drag109.rs#L20)
- [camera118](src/desktop/game/drag109.rs#L1137), [drag109\_allowed](src/desktop/game/drag109.rs#L100), [drag109\_anchor](src/desktop/game/drag109.rs#L103), [drag109\_camera](src/desktop/game/drag109.rs#L610), [drag109\_candidate](src/desktop/game/drag109.rs#L149), [drag109\_door](src/desktop/game/drag109.rs#L290), [drag109\_finish](src/desktop/game/drag109.rs#L314), [drag109\_hand](src/desktop/game/drag109.rs#L604), [drag109\_has\_pose](src/desktop/game/drag109.rs#L603), [drag109\_held](src/desktop/game/drag109.rs#L298)
- [drag109\_input](src/desktop/game/drag109.rs#L379), [drag109\_moving](src/desktop/game/drag109.rs#L299), [drag109\_preview](src/desktop/game/drag109.rs#L1217), [drag109\_probe118](src/desktop/game/drag109.rs#L227), [drag109\_reset](src/desktop/game/drag109.rs#L572), [drag109\_update](src/desktop/game/drag109.rs#L477), [drag109\_value](src/desktop/game/drag109.rs#L126), [drag\_can\_step163](src/desktop/game/drag109.rs#L190), [drag\_cue110](src/desktop/game/drag109.rs#L301), [drag\_hint118](src/desktop/game/drag109.rs#L169)
- [drag\_hint155](src/desktop/game/drag109.rs#L172), [drag\_input181](src/desktop/game/drag109.rs#L383), [egui\_primary181](src/desktop/game/drag109.rs#L54), [event](src/desktop/game/drag109.rs#L943), [expanded164](src/desktop/game/drag109.rs#L21), [fixture\_grip163](src/desktop/game/drag109.rs#L31), [fixture](src/desktop/game/drag109.rs#L627), [fridge\_axis155](src/desktop/game/drag109.rs#L215), [fridge\_clear155](src/desktop/game/drag109.rs#L185), [gesture\_modifier](src/desktop/game/drag109.rs#L76)
- [goal](src/desktop/game/drag109.rs#L81), [grip\_closing163](src/desktop/game/drag109.rs#L284), [grip\_context163](src/desktop/game/drag109.rs#L89), [grip\_input\_ready154](src/desktop/game/drag109.rs#L144), [kitchen164](src/desktop/game/drag109.rs#L14), [look](src/desktop/game/drag109.rs#L783), [manual\_station164](src/desktop/game/drag109.rs#L285), [physical\_primary181](src/desktop/game/drag109.rs#L60), [pre\_press\_look165](src/desktop/game/drag109.rs#L345), [press\_target165](src/desktop/game/drag109.rs#L338)
- [qa\_pose118](src/desktop/game/drag109.rs#L906), [qa\_seed118](src/desktop/game/drag109.rs#L893), [room\_primary181](src/desktop/game/drag109.rs#L363), [snap\_cancel\_and\_partial\_curtains](src/desktop/game/drag109.rs#L632), [turn](src/desktop/game/drag109.rs#L946), [vanity\_drawer197](src/desktop/game/drag109.rs#L19), [verify109](src/desktop/game/drag109.rs#L647), [verify118](src/desktop/game/drag109.rs#L941), [verify181](src/desktop/game/drag109.rs#L697), [verify\_bath\_final49](src/desktop/game/drag109.rs#L1225)
- [verify\_bath\_repeat196](src/desktop/game/drag109.rs#L781), [verify\_kitchen\_corridor264](src/desktop/game/drag109.rs#L1250), [wardrobe164](src/desktop/game/drag109.rs#L15), [write164](src/desktop/game/drag109.rs#L561)

</details>

<details>
<summary>src/desktop/game/drink.rs</summary>

**Edited region**

- [Mug](src/desktop/game/drink.rs#L8), [cancel\_service](src/desktop/game/drink.rs#L550), [cup\_actions](src/desktop/game/drink.rs#L284), [cup\_pose](src/desktop/game/drink.rs#L384), [cup\_step](src/desktop/game/drink.rs#L432), [default](src/desktop/game/drink.rs#L28), [depth\_at\_rim](src/desktop/game/drink.rs#L70), [liquid](src/desktop/game/drink.rs#L483), [mug\_hand](src/desktop/game/drink.rs#L335), [mug\_state](src/desktop/game/drink.rs#L513)
- [mug\_title](src/desktop/game/drink.rs#L315), [order\_allowed](src/desktop/game/drink.rs#L494), [pot\_pose](src/desktop/game/drink.rs#L594), [pour\_aligned](src/desktop/game/drink.rs#L588), [request\_drink](src/desktop/game/drink.rs#L525), [serving\_arm](src/desktop/game/drink.rs#L564), [sip\_angle](src/desktop/game/drink.rs#L371), [tip](src/desktop/game/drink.rs#L49)

**New name**

- [MugSource120](src/desktop/game/drink.rs#L60), [Probe](src/desktop/game/drink.rs#L615), [ask\_broth](src/desktop/game/drink.rs#L536), [can\_transfer\_tea115](src/desktop/game/drink.rs#L88), [finish\_mug\_transfer120](src/desktop/game/drink.rs#L159), [ink](src/desktop/game/drink.rs#L62), [level](src/desktop/game/drink.rs#L63), [live\_broth127](src/desktop/game/drink.rs#L606), [mug\_direct\_action108](src/desktop/game/drink.rs#L308), [mug\_source120](src/desktop/game/drink.rs#L114)
- [mug\_transfer\_pose120](src/desktop/game/drink.rs#L145), [mug\_transfer\_preview120](src/desktop/game/drink.rs#L193), [mug\_transfer\_progress120](src/desktop/game/drink.rs#L134), [mug\_transfer\_target120](src/desktop/game/drink.rs#L111), [pour\_target](src/desktop/game/drink.rs#L547), [qa\_mug\_transfer120](src/desktop/game/drink.rs#L221), [qa\_tea\_mug115](src/desktop/game/drink.rs#L176), [serving\_poured](src/desktop/game/drink.rs#L556), [transfer\_tea115](src/desktop/game/drink.rs#L100)

</details>

<details>
<summary>src/desktop/game/dynamic418.rs</summary>

**New name**

- [S](src/desktop/game/dynamic418.rs#L27), [Script484](src/desktop/game/dynamic418.rs#L128), [Timing486](src/desktop/game/dynamic418.rs#L259), [enabled](src/desktop/game/dynamic418.rs#L13), [fail](src/desktop/game/dynamic418.rs#L29), [leg](src/desktop/game/dynamic418.rs#L5), [pack494\_proof\_leg](src/desktop/game/dynamic418.rs#L124), [painted](src/desktop/game/dynamic418.rs#L26), [probe](src/desktop/game/dynamic418.rs#L48), [scripted484\_fail](src/desktop/game/dynamic418.rs#L132)
- [scripted484\_probe](src/desktop/game/dynamic418.rs#L137), [scripted484\_ready](src/desktop/game/dynamic418.rs#L125), [setup\_action](src/desktop/game/dynamic418.rs#L39), [target\_leg](src/desktop/game/dynamic418.rs#L6), [timing486\_fail](src/desktop/game/dynamic418.rs#L264), [timing486\_painted](src/desktop/game/dynamic418.rs#L244), [timing486\_probe](src/desktop/game/dynamic418.rs#L269), [timing488\_request](src/desktop/game/dynamic418.rs#L238), [view](src/desktop/game/dynamic418.rs#L38)

</details>

<details>
<summary>src/desktop/game/entry_level.rs</summary>

**New name**

- [eye\_offset](src/desktop/game/entry_level.rs#L14), [inside](src/desktop/game/entry_level.rs#L5), [on\_mat](src/desktop/game/entry_level.rs#L11), [surface](src/desktop/game/entry_level.rs#L8)

</details>

<details>
<summary>src/desktop/game/flight.rs</summary>

**New name**

- [Flight](src/desktop/game/flight.rs#L10), [advance](src/desktop/game/flight.rs#L27), [diagonal\_stall\_and\_flight\_bound](src/desktop/game/flight.rs#L76), [forward\_follows\_camera\_and\_lift\_is\_world\_vertical](src/desktop/game/flight.rs#L62), [ground\_eye](src/desktop/game/flight.rs#L7), [landing\_valid\_position\_and\_reject\_wall\_or\_roof](src/desktop/game/flight.rs#L85), [landing](src/desktop/game/flight.rs#L35), [look](src/desktop/game/flight.rs#L21), [new](src/desktop/game/flight.rs#L18), [rotation](src/desktop/game/flight.rs#L19)

</details>

<details>
<summary>src/desktop/game/foley248.rs</summary>

**New name**

- [Cue248](src/desktop/game/foley248.rs#L6), [Noise](src/desktop/game/foley248.rs#L30), [bump](src/desktop/game/foley248.rs#L42), [choose](src/desktop/game/foley248.rs#L9), [enabled](src/desktop/game/foley248.rs#L140), [hit](src/desktop/game/foley248.rs#L39), [legacy](src/desktop/game/foley248.rs#L21), [mixed](src/desktop/game/foley248.rs#L143), [queued](src/desktop/game/foley248.rs#L141), [received](src/desktop/game/foley248.rs#L142)
- [start](src/desktop/game/foley248.rs#L144), [synth](src/desktop/game/foley248.rs#L46), [tick](src/desktop/game/foley248.rs#L32)

</details>

<details>
<summary>src/desktop/game/free_placement.rs</summary>

**New name**

- [Foot](src/desktop/game/free_placement.rs#L10), [Held](src/desktop/game/free_placement.rs#L8), [Landing](src/desktop/game/free_placement.rs#L6), [Surface](src/desktop/game/free_placement.rs#L20), [aim](src/desktop/game/free_placement.rs#L171), [do\_it](src/desktop/game/free_placement.rs#L174), [fits](src/desktop/game/free_placement.rs#L30), [foot](src/desktop/game/free_placement.rs#L12), [free\_aim](src/desktop/game/free_placement.rs#L64), [free\_choices](src/desktop/game/free_placement.rs#L151)
- [free\_clear](src/desktop/game/free_placement.rs#L125), [free\_click](src/desktop/game/free_placement.rs#L59), [free\_destinations120](src/desktop/game/free_placement.rs#L100), [free\_hand](src/desktop/game/free_placement.rs#L55), [free\_marker](src/desktop/game/free_placement.rs#L158), [overlap](src/desktop/game/free_placement.rs#L48), [saved\_coords](src/desktop/game/free_placement.rs#L42), [saved\_landing](src/desktop/game/free_placement.rs#L35), [verify](src/desktop/game/free_placement.rs#L169)

</details>

<details>
<summary>src/desktop/game/fridge_note.rs</summary>

**New name**

- [hit](src/desktop/game/fridge_note.rs#L23), [name](src/desktop/game/fridge_note.rs#L9), [normal](src/desktop/game/fridge_note.rs#L19), [point](src/desktop/game/fridge_note.rs#L16)

</details>

<details>
<summary>src/desktop/game/fridge_stock.rs</summary>

**New name**

- [Draw](src/desktop/game/fridge_stock.rs#L154), [Parcel](src/desktop/game/fridge_stock.rs#L18), [Parked](src/desktop/game/fridge_stock.rs#L11), [StockPrep](src/desktop/game/fridge_stock.rs#L9), [Stock](src/desktop/game/fridge_stock.rs#L41), [aim](src/desktop/game/fridge_stock.rs#L485), [at](src/desktop/game/fridge_stock.rs#L60), [board\_busy](src/desktop/game/fridge_stock.rs#L50), [cancel\_blender115](src/desktop/game/fridge_stock.rs#L93), [centre](src/desktop/game/fridge_stock.rs#L38)
- [detached\_y](src/desktop/game/fridge_stock.rs#L13), [drawer\_box](src/desktop/game/fridge_stock.rs#L80), [e](src/desktop/game/fridge_stock.rs#L676), [free\_slot](src/desktop/game/fridge_stock.rs#L51), [fruit\_prompt145](src/desktop/game/fridge_stock.rs#L103), [grip](src/desktop/game/fridge_stock.rs#L64), [held\_package\_goal123](src/desktop/game/fridge_stock.rs#L242), [lid\_motion](src/desktop/game/fridge_stock.rs#L463), [load\_blender](src/desktop/game/fridge_stock.rs#L88), [look](src/desktop/game/fridge_stock.rs#L655)
- [lower\_clear](src/desktop/game/fridge_stock.rs#L52), [name](src/desktop/game/fridge_stock.rs#L36), [parked\_point](src/desktop/game/fridge_stock.rs#L12), [physical](src/desktop/game/fridge_stock.rs#L662), [qa\_camera](src/desktop/game/fridge_stock.rs#L620), [qa\_cycle](src/desktop/game/fridge_stock.rs#L475), [qa\_trays263](src/desktop/game/fridge_stock.rs#L651), [qa\_view](src/desktop/game/fridge_stock.rs#L569), [reaches\_drawer](src/desktop/game/fridge_stock.rs#L147), [ready](src/desktop/game/fridge_stock.rs#L111)
- [resealable144](src/desktop/game/fridge_stock.rs#L34), [reset\_hold](src/desktop/game/fridge_stock.rs#L49), [restock\_needed](src/desktop/game/fridge_stock.rs#L94), [run](src/desktop/game/fridge_stock.rs#L478), [settle](src/desktop/game/fridge_stock.rs#L683), [smoothie\_fruit112](src/desktop/game/fridge_stock.rs#L97), [smoothie\_visible\_fruit144](src/desktop/game/fridge_stock.rs#L164), [step](src/desktop/game/fridge_stock.rs#L53), [stock\_begin](src/desktop/game/fridge_stock.rs#L193), [stock\_board\_clear109](src/desktop/game/fridge_stock.rs#L204)
- [stock\_board\_preview109](src/desktop/game/fridge_stock.rs#L219), [stock\_carried\_hint108](src/desktop/game/fridge_stock.rs#L264), [stock\_choices](src/desktop/game/fridge_stock.rs#L168), [stock\_commit](src/desktop/game/fridge_stock.rs#L293), [stock\_dimensions124](src/desktop/game/fridge_stock.rs#L213), [stock\_draw](src/desktop/game/fridge_stock.rs#L359), [stock\_label](src/desktop/game/fridge_stock.rs#L269), [stock\_landing\_title108](src/desktop/game/fridge_stock.rs#L234), [stock\_prompt\_anchor108](src/desktop/game/fridge_stock.rs#L225), [stock\_wheel\_icon167](src/desktop/game/fridge_stock.rs#L632)
- [targets](src/desktop/game/fridge_stock.rs#L116), [tray\_grab\_anchor171](src/desktop/game/fridge_stock.rs#L72), [verify\_reseal144](src/desktop/game/fridge_stock.rs#L334)

</details>

<details>
<summary>src/desktop/game/furniture.rs</summary>

**Edited region**

- [Skins](src/desktop/game/furniture.rs#L99), [Slot](src/desktop/game/furniture.rs#L6), [binding](src/desktop/game/furniture.rs#L188), [choices](src/desktop/game/furniture.rs#L85), [floor\_bit](src/desktop/game/furniture.rs#L83), [furniture\_bit](src/desktop/game/furniture.rs#L82), [load](src/desktop/game/furniture.rs#L102), [volume](src/desktop/game/furniture.rs#L63)

**New name**

- [common\_bit](src/desktop/game/furniture.rs#L80)

</details>

<details>
<summary>src/desktop/game/galley.rs</summary>

**New name**

- [Galley](src/desktop/game/galley.rs#L22), [SinkJob](src/desktop/game/galley.rs#L16), [coffee\_seconds](src/desktop/game/galley.rs#L113), [latte\_art\_label](src/desktop/game/galley.rs#L261), [point](src/desktop/game/galley.rs#L84), [pose](src/desktop/game/galley.rs#L147), [rack\_count](src/desktop/game/galley.rs#L42), [rack\_grip](src/desktop/game/galley.rs#L43), [slosh](src/desktop/game/galley.rs#L67), [station\_actions](src/desktop/game/galley.rs#L155)
- [station\_label](src/desktop/game/galley.rs#L177), [station\_use](src/desktop/game/galley.rs#L213), [step\_sink](src/desktop/game/galley.rs#L55), [step](src/desktop/game/galley.rs#L115), [volumes](src/desktop/game/galley.rs#L97), [wash\_arc](src/desktop/game/galley.rs#L18), [wash\_plate\_grip](src/desktop/game/galley.rs#L46)

</details>

<details>
<summary>src/desktop/game/grip164_appliances.rs</summary>

**New name**

- [appliance\_allow164](src/desktop/game/grip164_appliances.rs#L30), [appliance\_axis164](src/desktop/game/grip164_appliances.rs#L16), [appliance\_grip164](src/desktop/game/grip164_appliances.rs#L8), [appliance\_value164](src/desktop/game/grip164_appliances.rs#L12), [appliance\_write164](src/desktop/game/grip164_appliances.rs#L55), [fixture\_appliance164](src/desktop/game/grip164_appliances.rs#L4), [manual\_oven164\_active](src/desktop/game/grip164_appliances.rs#L67)

</details>

<details>
<summary>src/desktop/game/grip164_aux.rs</summary>

**New name**

- [aux\_allow164](src/desktop/game/grip164_aux.rs#L16), [aux\_anchor164](src/desktop/game/grip164_aux.rs#L25), [aux\_hover164](src/desktop/game/grip164_aux.rs#L71), [aux\_object164](src/desktop/game/grip164_aux.rs#L7), [aux\_probe164](src/desktop/game/grip164_aux.rs#L42), [aux\_sign164](src/desktop/game/grip164_aux.rs#L10), [aux\_value164](src/desktop/game/grip164_aux.rs#L13), [aux\_write164](src/desktop/game/grip164_aux.rs#L21)

</details>

<details>
<summary>src/desktop/game/grip164_kitchen.rs</summary>

**New name**

- [kitchen\_allow164](src/desktop/game/grip164_kitchen.rs#L39), [kitchen\_axis164](src/desktop/game/grip164_kitchen.rs#L20), [kitchen\_grip164](src/desktop/game/grip164_kitchen.rs#L6), [kitchen\_value164](src/desktop/game/grip164_kitchen.rs#L13), [kitchen\_write164](src/desktop/game/grip164_kitchen.rs#L65)

</details>

<details>
<summary>src/desktop/game/grip164_wardrobe.rs</summary>

**New name**

- [axis](src/desktop/game/grip164_wardrobe.rs#L15), [clear\_actor](src/desktop/game/grip164_wardrobe.rs#L35), [envelope](src/desktop/game/grip164_wardrobe.rs#L19), [jamb](src/desktop/game/grip164_wardrobe.rs#L7), [opposite\_track\_and\_drawers\_keep\_their\_prerequisites](src/desktop/game/grip164_wardrobe.rs#L132), [overlap\_depth](src/desktop/game/grip164_wardrobe.rs#L30), [ready](src/desktop/game/grip164_wardrobe.rs#L45), [swept\_volume\_detects\_body\_between\_endpoints\_and\_allows\_safe\_aisle](src/desktop/game/grip164_wardrobe.rs#L144), [wardrobe\_allow164](src/desktop/game/grip164_wardrobe.rs#L94), [wardrobe\_axis164](src/desktop/game/grip164_wardrobe.rs#L81)
- [wardrobe\_grip164](src/desktop/game/grip164_wardrobe.rs#L63), [wardrobe\_is\_jamb164](src/desktop/game/grip164_wardrobe.rs#L59), [wardrobe\_value164](src/desktop/game/grip164_wardrobe.rs#L72), [wardrobe\_write164](src/desktop/game/grip164_wardrobe.rs#L115)

</details>

<details>
<summary>src/desktop/game/guest.rs</summary>

**New name**

- [Guest](src/desktop/game/guest.rs#L10), [OfferKind](src/desktop/game/guest.rs#L6), [Offer](src/desktop/game/guest.rs#L8), [centre](src/desktop/game/guest.rs#L28), [clear\_guest](src/desktop/game/guest.rs#L96), [dining\_guest\_action](src/desktop/game/guest.rs#L115), [dispatch\_guest\_context109](src/desktop/game/guest.rs#L225), [ease](src/desktop/game/guest.rs#L19), [end\_guest](src/desktop/game/guest.rs#L87), [flat\_delta109](src/desktop/game/guest.rs#L137)
- [floor\_seat](src/desktop/game/guest.rs#L20), [foot\_time](src/desktop/game/guest.rs#L31), [gesture109](src/desktop/game/guest.rs#L147), [guest\_candidate](src/desktop/game/guest.rs#L42), [guest\_chair](src/desktop/game/guest.rs#L39), [guest\_choices](src/desktop/game/guest.rs#L49), [guest\_context\_action109](src/desktop/game/guest.rs#L200), [guest\_for\_target109](src/desktop/game/guest.rs#L184), [guest\_invite\_table109](src/desktop/game/guest.rs#L189), [guest\_landed109](src/desktop/game/guest.rs#L256)
- [guest\_landing109](src/desktop/game/guest.rs#L172), [guest\_mug\_clear109](src/desktop/game/guest.rs#L252), [guest\_mug\_landing109](src/desktop/game/guest.rs#L141), [guest\_offer\_exists109](src/desktop/game/guest.rs#L263), [guest\_reach109](src/desktop/game/guest.rs#L164), [guest\_seated](src/desktop/game/guest.rs#L40), [guest\_table\_landing109](src/desktop/game/guest.rs#L138), [keep\_guest\_if\_rigged](src/desktop/game/guest.rs#L36), [move\_frames](src/desktop/game/guest.rs#L288), [offer\_to\_guest](src/desktop/game/guest.rs#L103)
- [pulled](src/desktop/game/guest.rs#L25), [qa109](src/desktop/game/guest.rs#L277), [screenshot109](src/desktop/game/guest.rs#L340), [seated](src/desktop/game/guest.rs#L32), [slide](src/desktop/game/guest.rs#L26), [start\_guest](src/desktop/game/guest.rs#L64), [vacant](src/desktop/game/guest.rs#L279), [weight](src/desktop/game/guest.rs#L27)

</details>

<details>
<summary>src/desktop/game/guide119.rs</summary>

**New name**

- [Locator119](src/desktop/game/guide119.rs#L5), [ingredient\_alternative144](src/desktop/game/guide119.rs#L23), [ingredient\_locator119](src/desktop/game/guide119.rs#L36), [placement119](src/desktop/game/guide119.rs#L7), [verify119](src/desktop/game/guide119.rs#L131)

</details>

<details>
<summary>src/desktop/game/held119.rs</summary>

**New name**

- [Key119](src/desktop/game/held119.rs#L5), [card119](src/desktop/game/held119.rs#L7), [held\_card119](src/desktop/game/held119.rs#L72), [held\_drink\_primary119](src/desktop/game/held119.rs#L63), [verify119](src/desktop/game/held119.rs#L107)

</details>

<details>
<summary>src/desktop/game/home.rs</summary>

**Edited region**

- [Home](src/desktop/game/home.rs#L17), [cover](src/desktop/game/home.rs#L334), [door](src/desktop/game/home.rs#L58), [set\_door](src/desktop/game/home.rs#L289), [tick\_doors](src/desktop/game/home.rs#L176), [volumes](src/desktop/game/home.rs#L155), [wait\_for\_door](src/desktop/game/home.rs#L309)

**New name**

- [bath\_door\_reply226](src/desktop/game/home.rs#L276), [bath\_latch203](src/desktop/game/home.rs#L266), [can\_bath\_reply226](src/desktop/game/home.rs#L271), [clear\_curtain\_motion](src/desktop/game/home.rs#L73), [doorway\_clear109](src/desktop/game/home.rs#L239), [guard\_bathdoor200](src/desktop/game/home.rs#L247), [set\_bath\_latch203](src/desktop/game/home.rs#L282), [tick\_curtain\_follow](src/desktop/game/home.rs#L68), [verify\_bathdoor200](src/desktop/game/home.rs#L346)

</details>

<details>
<summary>src/desktop/game/interactions.rs</summary>

**Edited region**

- [eligible](src/desktop/game/interactions.rs#L113)

</details>

<details>
<summary>src/desktop/game/interior.rs</summary>

**Edited region**

- [Pose](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L1285), [Scene](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L23), [Section](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L40), [action\_hand](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L1206), [curtain\_grip](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L1178), [fallback\_avatar](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L1123), [load](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L367), [new](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L127), [reach](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L1388)

**New name**

- [AssemblyMainQa](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L239), [assembly](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L264), [bath\_depth\_qa285](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L220), [bedroom152](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L2102), [borrow357\_scene\_cpu\_bench](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L306), [bounds](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L315), [combined](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L241), [expected](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L278), [kind](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L267), [kitchen\_fixed\_tag](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L89)
- [monster\_bucket](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L881), [raw](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L275), [requested](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L248), [spans](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L274), [static\_slices269](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L97), [triangles](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L270), [v3](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L314), [wall\_qa283](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/interior.rs#L229)

</details>

<details>
<summary>src/desktop/game/kitchen.rs</summary>

**New name**

- [Fry](src/desktop/game/kitchen.rs#L23), [Kitchen](src/desktop/game/kitchen.rs#L44), [Phase](src/desktop/game/kitchen.rs#L41), [carrying](src/desktop/game/kitchen.rs#L100), [choices](src/desktop/game/kitchen.rs#L141), [chop](src/desktop/game/kitchen.rs#L162), [clear\_swing](src/desktop/game/kitchen.rs#L131), [control\_action](src/desktop/game/kitchen.rs#L312), [do\_kitchen\_action](src/desktop/game/kitchen.rs#L518), [done](src/desktop/game/kitchen.rs#L32)
- [freeze\_pan\_contact116](src/desktop/game/kitchen.rs#L228), [fry\_pose115](src/desktop/game/kitchen.rs#L234), [grip](src/desktop/game/kitchen.rs#L102), [kitchen\_block\_hint118](src/desktop/game/kitchen.rs#L404), [kitchen\_hands\_ready](src/desktop/game/kitchen.rs#L514), [kitchen\_label](src/desktop/game/kitchen.rs#L424), [kitchen\_settings](src/desktop/game/kitchen.rs#L489), [mix115](src/desktop/game/kitchen.rs#L38), [moved](src/desktop/game/kitchen.rs#L86), [pose](src/desktop/game/kitchen.rs#L33)
- [prep\_pose115](src/desktop/game/kitchen.rs#L222), [prep](src/desktop/game/kitchen.rs#L167), [qa\_settings](src/desktop/game/kitchen.rs#L541), [recipe\_soup\_elapsed](src/desktop/game/kitchen.rs#L101), [set\_kitchen\_settings](src/desktop/game/kitchen.rs#L503), [start\_tea\_heat](src/desktop/game/kitchen.rs#L239), [step](src/desktop/game/kitchen.rs#L242), [stir\_soup115](src/desktop/game/kitchen.rs#L180), [tea\_point](src/desktop/game/kitchen.rs#L92), [turn](src/desktop/game/kitchen.rs#L31)
- [utensil\_motion115](src/desktop/game/kitchen.rs#L186), [verify\_layout86](src/desktop/game/kitchen.rs#L613), [volumes](src/desktop/game/kitchen.rs#L105)

</details>

<details>
<summary>src/desktop/game/kitchen_cabinets.rs</summary>

**New name**

- [Cabinets](src/desktop/game/kitchen_cabinets.rs#L22), [advance\_cabinet](src/desktop/game/kitchen_cabinets.rs#L91), [begin](src/desktop/game/kitchen_cabinets.rs#L51), [cabinet\_can\_move](src/desktop/game/kitchen_cabinets.rs#L87), [choice](src/desktop/game/kitchen_cabinets.rs#L52), [clear\_arc](src/desktop/game/kitchen_cabinets.rs#L70), [grip](src/desktop/game/kitchen_cabinets.rs#L46), [moved](src/desktop/game/kitchen_cabinets.rs#L27), [name](src/desktop/game/kitchen_cabinets.rs#L34), [normal](src/desktop/game/kitchen_cabinets.rs#L47)
- [planned](src/desktop/game/kitchen_cabinets.rs#L53), [pose](src/desktop/game/kitchen_cabinets.rs#L45), [volumes](src/desktop/game/kitchen_cabinets.rs#L56)

</details>

<details>
<summary>src/desktop/game/kitchen_cold88.rs</summary>

**New name**

- [Fog](src/desktop/game/kitchen_cold88.rs#L2), [check](src/desktop/game/kitchen_cold88.rs#L32), [default](src/desktop/game/kitchen_cold88.rs#L9), [pose](src/desktop/game/kitchen_cold88.rs#L23), [preview](src/desktop/game/kitchen_cold88.rs#L29), [step](src/desktop/game/kitchen_cold88.rs#L12)

</details>

<details>
<summary>src/desktop/game/kitchen_fx.rs</summary>

**New name**

- [Visuals](src/desktop/game/kitchen_fx.rs#L2), [new](src/desktop/game/kitchen_fx.rs#L12), [verify](src/desktop/game/kitchen_fx.rs#L32)

</details>

<details>
<summary>src/desktop/game/kitchen_heat88.rs</summary>

**New name**

- [Heat](src/desktop/game/kitchen_heat88.rs#L6), [Inputs](src/desktop/game/kitchen_heat88.rs#L19), [check](src/desktop/game/kitchen_heat88.rs#L100), [cool](src/desktop/game/kitchen_heat88.rs#L31), [emitters](src/desktop/game/kitchen_heat88.rs#L73), [plume](src/desktop/game/kitchen_heat88.rs#L59), [pot\_vapour](src/desktop/game/kitchen_heat88.rs#L56), [reach](src/desktop/game/kitchen_heat88.rs#L62), [screenshot](src/desktop/game/kitchen_heat88.rs#L138), [smooth](src/desktop/game/kitchen_heat88.rs#L29)
- [step](src/desktop/game/kitchen_heat88.rs#L33), [toward](src/desktop/game/kitchen_heat88.rs#L30)

</details>

<details>
<summary>src/desktop/game/lighting.rs</summary>

**Edited region**

- [TaskLamp](src/desktop/game/lighting.rs#L8), [adjust](src/desktop/game/lighting.rs#L35), [default](src/desktop/game/lighting.rs#L19), [remote\_step](src/desktop/game/lighting.rs#L288)

**New name**

- [grip163](src/desktop/game/lighting.rs#L42), [preview\_remote110](src/desktop/game/lighting.rs#L306)

</details>

<details>
<summary>src/desktop/game/liquid_cap127.rs</summary>

**New name**

- [Cavity](src/desktop/game/liquid_cap127.rs#L17), [Cut127](src/desktop/game/liquid_cap127.rs#L82), [CutCache127](src/desktop/game/liquid_cap127.rs#L91), [authored\_pour\_has\_bounded\_closed\_caps](src/desktop/game/liquid_cap127.rs#L240), [cavity](src/desktop/game/liquid_cap127.rs#L68), [cut\_mesh](src/desktop/game/liquid_cap127.rs#L121), [decode](src/desktop/game/liquid_cap127.rs#L24), [ears](src/desktop/game/liquid_cap127.rs#L211), [height](src/desktop/game/liquid_cap127.rs#L54), [inside](src/desktop/game/liquid_cap127.rs#L199)
- [key](src/desktop/game/liquid_cap127.rs#L78), [turn](src/desktop/game/liquid_cap127.rs#L208), [update](src/desktop/game/liquid_cap127.rs#L97), [vtx](src/desktop/game/liquid_cap127.rs#L79)

</details>

<details>
<summary>src/desktop/game/lounge.rs</summary>

**Edited region**

- [book\_pose](src/desktop/game/lounge.rs#L68)

**New name**

- [drag\_sash109](src/desktop/game/lounge.rs#L99)

</details>

<details>
<summary>src/desktop/game/microwave.rs</summary>

**New name**

- [Microwave](src/desktop/game/microwave.rs#L20), [action](src/desktop/game/microwave.rs#L230), [aim](src/desktop/game/microwave.rs#L238), [clear\_swing](src/desktop/game/microwave.rs#L78), [dish\_rotation](src/desktop/game/microwave.rs#L43), [display](src/desktop/game/microwave.rs#L44), [door\_at](src/desktop/game/microwave.rs#L72), [grip](src/desktop/game/microwave.rs#L67), [loaded](src/desktop/game/microwave.rs#L33), [microwave\_action](src/desktop/game/microwave.rs#L196)
- [microwave\_choices](src/desktop/game/microwave.rs#L152), [microwave\_hint](src/desktop/game/microwave.rs#L115), [microwave\_label](src/desktop/game/microwave.rs#L130), [name](src/desktop/game/microwave.rs#L107), [normal](src/desktop/game/microwave.rs#L75), [open](src/desktop/game/microwave.rs#L40), [pose](src/desktop/game/microwave.rs#L47), [powered](src/desktop/game/microwave.rs#L42), [preview](src/desktop/game/microwave.rs#L293), [shut](src/desktop/game/microwave.rs#L41)
- [start\_microwave](src/desktop/game/microwave.rs#L178), [stash](src/desktop/game/microwave.rs#L51), [status144](src/desktop/game/microwave.rs#L34), [step](src/desktop/game/microwave.rs#L52), [verify](src/desktop/game/microwave.rs#L229), [volumes](src/desktop/game/microwave.rs#L89), [warm](src/desktop/game/microwave.rs#L50)

</details>

<details>
<summary>src/desktop/game/microwave164.inc.rs</summary>

**New name**

- [grip\_clear164](src/desktop/game/microwave164.inc.rs#L2), [grip\_write164](src/desktop/game/microwave164.inc.rs#L5)

</details>

<details>
<summary>src/desktop/game/mod.rs</summary>

**New name**

- [Run](src/desktop/game/mod.rs#L3587), [S](src/desktop/game/mod.rs#L3314), [accept\_route147](src/desktop/game/mod.rs#L5329), [aim\_along](src/desktop/game/mod.rs#L836), [aimed\_toilet\_pad202](src/desktop/game/mod.rs#L1346), [aiming\_toilet\_flush192](src/desktop/game/mod.rs#L1345), [at\_wardrobe](src/desktop/game/mod.rs#L2024), [bed\_update](src/desktop/game/mod.rs#L603), [benchmark\_start](src/desktop/game/mod.rs#L520), [benchmark\_status](src/desktop/game/mod.rs#L521)
- [blocked\_fridge\_notice116](src/desktop/game/mod.rs#L3253), [desk\_brightness140](src/desktop/game/mod.rs#L748), [desk\_display\_settings140](src/desktop/game/mod.rs#L766), [desk\_lamp\_drag\_available117](src/desktop/game/mod.rs#L2482), [desk\_lamp\_input117](src/desktop/game/mod.rs#L2495), [desk\_lamp\_input181](src/desktop/game/mod.rs#L2498), [desk\_lamp\_release117](src/desktop/game/mod.rs#L2487), [desk\_matrix141](src/desktop/game/mod.rs#L740), [desk\_rig141](src/desktop/game/mod.rs#L733), [diagnostic489\_mode](src/desktop/game/mod.rs#L74)
- [door\_freeze380](src/desktop/game/mod.rs#L3454), [effective\_hour](src/desktop/game/mod.rs#L522), [flight\_probe385](src/desktop/game/mod.rs#L3355), [flow152](src/desktop/game/mod.rs#L5351), [lamp\_targets](src/desktop/game/mod.rs#L541), [monitor\_choices169](src/desktop/game/mod.rs#L1325), [no\_phantom\_resident\_before\_avatar\_import](src/desktop/game/mod.rs#L5290), [overview\_probe390](src/desktop/game/mod.rs#L3312), [pack494\_mode](src/desktop/game/mod.rs#L76), [pack494\_proof\_leg](src/desktop/game/mod.rs#L78)
- [postwarm\_door382](src/desktop/game/mod.rs#L3445), [preview\_door380](src/desktop/game/mod.rs#L3429), [preview\_flight385](src/desktop/game/mod.rs#L3337), [resting\_solo](src/desktop/game/mod.rs#L598), [room\_only547\_allowed](src/desktop/game/mod.rs#L71), [run](src/desktop/game/mod.rs#L3983), [seed\_status\_notice116](src/desktop/game/mod.rs#L3258), [set\_desk\_brightness140](src/desktop/game/mod.rs#L749), [set\_desk\_rig141](src/desktop/game/mod.rs#L734), [small\_qa\_render\_ready352](src/desktop/game/mod.rs#L80)
- [target\_from\_aim](src/desktop/game/mod.rs#L1124), [target\_override](src/desktop/game/mod.rs#L1108), [tick\_visual\_lighting](src/desktop/game/mod.rs#L548), [toggle\_evening152](src/desktop/game/mod.rs#L752), [toggle\_flight385](src/desktop/game/mod.rs#L2620), [toilet\_flush\_access192](src/desktop/game/mod.rs#L1340), [visual\_hour](src/desktop/game/mod.rs#L530), [visual\_light\_levels](src/desktop/game/mod.rs#L544), [visual\_rain](src/desktop/game/mod.rs#L547), [walk\_axis376\_actual\_room\_old\_new\_bit\_exact](src/desktop/game/mod.rs#L5266)
- [walk\_axis376\_unchanged\_bits\_and\_query\_elision](src/desktop/game/mod.rs#L5243), [walk\_axis376](src/desktop/game/mod.rs#L512), [walk\_qa\_path](src/desktop/game/mod.rs#L5207), [walk\_qa](src/desktop/game/mod.rs#L3536), [wardrobe\_grip](src/desktop/game/mod.rs#L724), [wardrobe\_object](src/desktop/game/mod.rs#L719), [wardrobe\_part](src/desktop/game/mod.rs#L713)

**Edited region**

- [Action](src/desktop/game/mod.rs#L141), [Object](src/desktop/game/mod.rs#L128), [RoomView](src/desktop/game/mod.rs#L296), [Room](src/desktop/game/mod.rs#L311), [act](src/desktop/game/mod.rs#L1532), [aim](src/desktop/game/mod.rs#L818), [available](src/desktop/game/mod.rs#L1354), [bed\_eye](src/desktop/game/mod.rs#L641), [busy\_hand](src/desktop/game/mod.rs#L1270), [clamp\_seated\_view](src/desktop/game/mod.rs#L1280)
- [dance\_on\_floor](src/desktop/game/mod.rs#L2518), [default](src/desktop/game/mod.rs#L458), [hands\_full](src/desktop/game/mod.rs#L1275), [label](src/desktop/game/mod.rs#L200), [leave](src/desktop/game/mod.rs#L2409), [notice](src/desktop/game/mod.rs#L2478), [portrait\_camera](src/desktop/game/mod.rs#L2534), [prepare\_view](src/desktop/game/mod.rs#L2641), [pressed](src/desktop/game/mod.rs#L3305), [russian](src/desktop/game/mod.rs#L294)
- [show](src/desktop/game/mod.rs#L3085), [stand\_for\_dance](src/desktop/game/mod.rs#L2524), [target](src/desktop/game/mod.rs#L1116), [tick](src/desktop/game/mod.rs#L2032), [volumes](src/desktop/game/mod.rs#L680), [walkable](src/desktop/game/mod.rs#L1290)

</details>

<details>
<summary>src/desktop/game/music/playback.rs</summary>

**Edited region**

- [Queue](src/desktop/game/music/playback.rs#L138), [mix](src/desktop/game/music/playback.rs#L324), [start](src/desktop/game/music/playback.rs#L188)

</details>

<details>
<summary>src/desktop/game/music/spatial.rs</summary>

**New name**

- [Filter](src/desktop/game/music/spatial.rs#L44), [Route](src/desktop/game/music/spatial.rs#L3), [distance](src/desktop/game/music/spatial.rs#L13), [ease](src/desktop/game/music/spatial.rs#L9), [lerp](src/desktop/game/music/spatial.rs#L16), [route](src/desktop/game/music/spatial.rs#L20), [sample](src/desktop/game/music/spatial.rs#L49), [smoothing](src/desktop/game/music/spatial.rs#L39), [tone](src/desktop/game/music/spatial.rs#L90)

</details>

<details>
<summary>src/desktop/game/navigation.rs</summary>

**Edited region**

- [new](src/desktop/game/navigation.rs#L37), [obstacle](src/desktop/game/navigation.rs#L12)

**New name**

- [excluding\_dining\_chair](src/desktop/game/navigation.rs#L38), [excluding](src/desktop/game/navigation.rs#L39)

</details>

<details>
<summary>src/desktop/game/openani_os/input.rs</summary>

**Edited region**

- [system\_input](src/desktop/game/openani_os/input.rs#L31)

</details>

<details>
<summary>src/desktop/game/openani_os/mod.rs</summary>

**Edited region**

- [camera](src/desktop/game/openani_os/mod.rs#L17)

**New name**

- [swap\_monitors](src/desktop/game/openani_os/mod.rs#L41)

</details>

<details>
<summary>src/desktop/game/openani_os/panel.rs</summary>

**Edited region**

- [phone\_home](src/desktop/game/openani_os/panel.rs#L15)

</details>

<details>
<summary>src/desktop/game/panels110.rs</summary>

**New name**

- [dock](src/desktop/game/panels110.rs#L10), [shell](src/desktop/game/panels110.rs#L18), [verify](src/desktop/game/panels110.rs#L25)

</details>

<details>
<summary>src/desktop/game/phone.rs</summary>

**Edited region**

- [Phone](src/desktop/game/phone.rs#L71), [fov](src/desktop/game/phone.rs#L128), [phone\_hud](src/desktop/game/phone.rs#L168), [phone\_pose](src/desktop/game/phone.rs#L282), [phone\_step](src/desktop/game/phone.rs#L263), [tick](src/desktop/game/phone.rs#L102)

**New name**

- [bed\_phone147](src/desktop/game/phone.rs#L145), [phone\_panel147](src/desktop/game/phone.rs#L151), [verify\_charge152](src/desktop/game/phone.rs#L86)

</details>

<details>
<summary>src/desktop/game/phone_bounce146_indirect.glsl</summary>

**New name**

- [angular](src/desktop/game/phone_bounce146_indirect.glsl#L18), [aspect](src/desktop/game/phone_bounce146_indirect.glsl#L52), [at](src/desktop/game/phone_bounce146_indirect.glsl#L47), [center](src/desktop/game/phone_bounce146_indirect.glsl#L4), [coverage](src/desktop/game/phone_bounce146_indirect.glsl#L53), [diffuse](src/desktop/game/phone_bounce146_indirect.glsl#L36), [dim](src/desktop/game/phone_bounce146_indirect.glsl#L51), [encoded](src/desktop/game/phone_bounce146_indirect.glsl#L48), [fall](src/desktop/game/phone_bounce146_indirect.glsl#L35), [front](src/desktop/game/phone_bounce146_indirect.glsl#L11)
- [gain](src/desktop/game/phone_bounce146_indirect.glsl#L15), [invLen](src/desktop/game/phone_bounce146_indirect.glsl#L17), [light](src/desktop/game/phone_bounce146_indirect.glsl#L45), [ndl](src/desktop/game/phone_bounce146_indirect.glsl#L14), [offset](src/desktop/game/phone_bounce146_indirect.glsl#L9), [p](src/desktop/game/phone_bounce146_indirect.glsl#L5), [phoneBounce146](src/desktop/game/phone_bounce146_indirect.glsl#L2), [q](src/desktop/game/phone_bounce146_indirect.glsl#L30), [range](src/desktop/game/phone_bounce146_indirect.glsl#L19), [reach](src/desktop/game/phone_bounce146_indirect.glsl#L13)
- [rr](src/desktop/game/phone_bounce146_indirect.glsl#L12), [scatter](src/desktop/game/phone_bounce146_indirect.glsl#L28), [secondary](src/desktop/game/phone_bounce146_indirect.glsl#L37), [sq](src/desktop/game/phone_bounce146_indirect.glsl#L31), [toGlass](src/desktop/game/phone_bounce146_indirect.glsl#L10), [topFacing](src/desktop/game/phone_bounce146_indirect.glsl#L32), [u](src/desktop/game/phone_bounce146_indirect.glsl#L3)

</details>

<details>
<summary>src/desktop/game/phone_bounce_live146.rs</summary>

**New name**

- [bounce](src/desktop/game/phone_bounce_live146.rs#L22), [controls](src/desktop/game/phone_bounce_live146.rs#L6), [fingers](src/desktop/game/phone_bounce_live146.rs#L18), [inject](src/desktop/game/phone_bounce_live146.rs#L11), [qa\_case](src/desktop/game/phone_bounce_live146.rs#L3), [quilt](src/desktop/game/phone_bounce_live146.rs#L19), [set\_case](src/desktop/game/phone_bounce_live146.rs#L5)

</details>

<details>
<summary>src/desktop/game/phone_hand150.rs</summary>

**New name**

- [append](src/desktop/game/phone_hand150.rs#L10), [enabled](src/desktop/game/phone_hand150.rs#L4), [fragment](src/desktop/game/phone_hand150.rs#L47), [inject](src/desktop/game/phone_hand150.rs#L28)

</details>

<details>
<summary>src/desktop/game/phone_off154.glsl</summary>

**New name**

- [edge](src/desktop/game/phone_off154.glsl#L6), [glass](src/desktop/game/phone_off154.glsl#L7), [pane](src/desktop/game/phone_off154.glsl#L5)

</details>

<details>
<summary>src/desktop/game/placement.rs</summary>

**Edited region**

- [Surface](src/desktop/game/placement.rs#L6), [aimed\_marker](src/desktop/game/placement.rs#L201), [can\_place](src/desktop/game/placement.rs#L195), [clear\_grip](src/desktop/game/placement.rs#L223), [cup](src/desktop/game/placement.rs#L140), [facing](src/desktop/game/placement.rs#L152), [from\_object](src/desktop/game/placement.rs#L112), [landings](src/desktop/game/placement.rs#L329), [name](src/desktop/game/placement.rs#L124), [object](src/desktop/game/placement.rs#L158)
- [placement\_hud](src/desktop/game/placement.rs#L487), [placements](src/desktop/game/placement.rs#L190), [remote](src/desktop/game/placement.rs#L129), [sockets](src/desktop/game/placement.rs#L175)

**New name**

- [Footprints124](src/desktop/game/placement.rs#L13), [Preview109](src/desktop/game/placement.rs#L166), [carried\_markers111](src/desktop/game/placement.rs#L361), [default](src/desktop/game/placement.rs#L18), [destination\_visible120](src/desktop/game/placement.rs#L353), [footprints124](src/desktop/game/placement.rs#L432), [loose\_blocks\_placement109](src/desktop/game/placement.rs#L247), [placement\_highlights\_enabled111](src/desktop/game/placement.rs#L319), [placement\_preview109](src/desktop/game/placement.rs#L284), [placement\_preview\_mode111](src/desktop/game/placement.rs#L521)
- [pointed\_socket\_action109](src/desktop/game/placement.rs#L280), [socket\_clear109](src/desktop/game/placement.rs#L270), [socket\_commit109](src/desktop/game/placement.rs#L274), [socket\_foot109](src/desktop/game/placement.rs#L261), [socket\_marker\_opacity111](src/desktop/game/placement.rs#L343), [surface\_cup239](src/desktop/game/placement.rs#L172), [verify\_markers111](src/desktop/game/placement.rs#L546)

</details>

<details>
<summary>src/desktop/game/portal129.rs</summary>

**New name**

- [Portal](src/desktop/game/portal129.rs#L108), [Shortcut](src/desktop/game/portal129.rs#L48), [Transitions](src/desktop/game/portal129.rs#L12), [Travel](src/desktop/game/portal129.rs#L122), [arrival\_glance](src/desktop/game/portal129.rs#L190), [camera](src/desktop/game/portal129.rs#L135), [cinema\_zoom](src/desktop/game/portal129.rs#L224), [client\_rect](src/desktop/game/portal129.rs#L29), [close\_monitor](src/desktop/game/portal129.rs#L195), [desk\_pose](src/desktop/game/portal129.rs#L227)
- [desktop\_camera\_endpoints](src/desktop/game/portal129.rs#L472), [desktop\_key\_error](src/desktop/game/portal129.rs#L204), [desktop\_sources138](src/desktop/game/portal129.rs#L172), [desktop\_tick](src/desktop/game/portal129.rs#L267), [drop](src/desktop/game/portal129.rs#L23), [duration](src/desktop/game/portal129.rs#L130), [new](src/desktop/game/portal129.rs#L62), [portal\_camera](src/desktop/game/portal129.rs#L205), [portal\_fixture](src/desktop/game/portal129.rs#L249), [portal\_matches\_physical\_desktop](src/desktop/game/portal129.rs#L455)
- [ramp](src/desktop/game/portal129.rs#L131), [restore\_cursor](src/desktop/game/portal129.rs#L175), [seat\_at\_desk](src/desktop/game/portal129.rs#L257), [suppress](src/desktop/game/portal129.rs#L14), [swap\_portal\_side140](src/desktop/game/portal129.rs#L168), [tracing](src/desktop/game/portal129.rs#L7), [transition\_shade](src/desktop/game/portal129.rs#L199), [viewport\_match](src/desktop/game/portal129.rs#L41)

</details>

<details>
<summary>src/desktop/game/prep101.rs</summary>

**New name**

- [Session](src/desktop/game/prep101.rs#L24), [Task](src/desktop/game/prep101.rs#L6), [TeaStage](src/desktop/game/prep101.rs#L17), [Tea](src/desktop/game/prep101.rs#L21), [add](src/desktop/game/prep101.rs#L75), [bar\_tilt\_preview108](src/desktop/game/prep101.rs#L102), [blend\_added112](src/desktop/game/prep101.rs#L61), [blend\_first112](src/desktop/game/prep101.rs#L373), [blend\_pour112](src/desktop/game/prep101.rs#L58), [blend\_vessel112](src/desktop/game/prep101.rs#L62)
- [blender\_contact\_pending120](src/desktop/game/prep101.rs#L378), [can\_start\_held\_blend123](src/desktop/game/prep101.rs#L366), [cancel\_preparation115](src/desktop/game/prep101.rs#L382), [clicks](src/desktop/game/prep101.rs#L53), [cooking\_cursor\_modal181](src/desktop/game/prep101.rs#L831), [drag](src/desktop/game/prep101.rs#L105), [finish\_tea](src/desktop/game/prep101.rs#L336), [flipping115](src/desktop/game/prep101.rs#L57), [kitchen\_choice](src/desktop/game/prep101.rs#L285), [manual\_blend112](src/desktop/game/prep101.rs#L282)
- [new](src/desktop/game/prep101.rs#L72), [prep\_input](src/desktop/game/prep101.rs#L391), [prep\_keys118](src/desktop/game/prep101.rs#L125), [prep\_preview](src/desktop/game/prep101.rs#L132), [prep\_view](src/desktop/game/prep101.rs#L437), [reserve\_hot\_water](src/desktop/game/prep101.rs#L90), [rotary](src/desktop/game/prep101.rs#L52), [stirring115](src/desktop/game/prep101.rs#L56), [tea\_focus](src/desktop/game/prep101.rs#L348), [tea](src/desktop/game/prep101.rs#L85)
- [tick\_tea](src/desktop/game/prep101.rs#L93), [title](src/desktop/game/prep101.rs#L31), [verify\_cooking\_cursor181](src/desktop/game/prep101.rs#L838), [verify\_flow125](src/desktop/game/prep101.rs#L801), [verify\_food178](src/desktop/game/prep101.rs#L808), [verify\_guest126](src/desktop/game/prep101.rs#L796), [verify\_swap182](src/desktop/game/prep101.rs#L10), [verify](src/desktop/game/prep101.rs#L600), [world\_cooking\_capture181](src/desktop/game/prep101.rs#L827)

</details>

<details>
<summary>src/desktop/game/primary181.rs</summary>

**New name**

- [NativePrimary](src/desktop/game/primary181.rs#L18), [Primary](src/desktop/game/primary181.rs#L3), [cannot\_reuse\_old\_grip\_when\_only\_up\_was\_received](src/desktop/game/primary181.rs#L99), [events](src/desktop/game/primary181.rs#L12), [focus\_and\_real\_menu\_cancel\_without\_inheriting\_held\_button](src/desktop/game/primary181.rs#L76), [idle](src/desktop/game/primary181.rs#L62), [lost\_press\_and\_release\_recover\_while\_position\_missing](src/desktop/game/primary181.rs#L64), [ordinary\_egui\_clicks\_keep\_order\_and\_short\_press](src/desktop/game/primary181.rs#L87), [reconcile](src/desktop/game/primary181.rs#L24)

</details>

<details>
<summary>src/desktop/game/qa118_digital.rs</summary>

**New name**

- [aim](src/desktop/game/qa118_digital.rs#L20), [assert\_motion](src/desktop/game/qa118_digital.rs#L56), [key](src/desktop/game/qa118_digital.rs#L10), [look](src/desktop/game/qa118_digital.rs#L13), [point](src/desktop/game/qa118_digital.rs#L34), [raw](src/desktop/game/qa118_digital.rs#L7), [remote\_event](src/desktop/game/qa118_digital.rs#L52), [screen](src/desktop/game/qa118_digital.rs#L6), [sector](src/desktop/game/qa118_digital.rs#L42), [tap\_e](src/desktop/game/qa118_digital.rs#L37)
- [ticks](src/desktop/game/qa118_digital.rs#L51), [verify\_media179](src/desktop/game/qa118_digital.rs#L221), [verify](src/desktop/game/qa118_digital.rs#L60)

</details>

<details>
<summary>src/desktop/game/qa118_home.rs</summary>

**New name**

- [activate](src/desktop/game/qa118_home.rs#L53), [aim](src/desktop/game/qa118_home.rs#L20), [look](src/desktop/game/qa118_home.rs#L16), [tap](src/desktop/game/qa118_home.rs#L5), [verify](src/desktop/game/qa118_home.rs#L64)

</details>

<details>
<summary>src/desktop/game/qa123_beverages.rs</summary>

**New name**

- [Driver](src/desktop/game/qa123_beverages.rs#L6), [action](src/desktop/game/qa123_beverages.rs#L67), [aim\_prep](src/desktop/game/qa123_beverages.rs#L123), [alternate\_smoothie125](src/desktop/game/qa123_beverages.rs#L498), [coffee\_matrix](src/desktop/game/qa123_beverages.rs#L239), [counter\_ray](src/desktop/game/qa123_beverages.rs#L107), [default](src/desktop/game/qa123_beverages.rs#L12), [find\_guest\_ray](src/desktop/game/qa123_beverages.rs#L753), [finish\_wash146](src/desktop/game/qa123_beverages.rs#L163), [frame](src/desktop/game/qa123_beverages.rs#L17)
- [gin\_matrix](src/desktop/game/qa123_beverages.rs#L292), [guest126](src/desktop/game/qa123_beverages.rs#L658), [guest\_ray](src/desktop/game/qa123_beverages.rs#L786), [invite\_route](src/desktop/game/qa123_beverages.rs#L743), [key](src/desktop/game/qa123_beverages.rs#L44), [look](src/desktop/game/qa123_beverages.rs#L100), [mixer125](src/desktop/game/qa123_beverages.rs#L411), [mouse](src/desktop/game/qa123_beverages.rs#L51), [settle](src/desktop/game/qa123_beverages.rs#L59), [tea\_at](src/desktop/game/qa123_beverages.rs#L127)
- [tea\_hold](src/desktop/game/qa123_beverages.rs#L143), [tea\_matrix](src/desktop/game/qa123_beverages.rs#L174), [tea\_press](src/desktop/game/qa123_beverages.rs#L136), [tea\_stage](src/desktop/game/qa123_beverages.rs#L119), [toaster125](src/desktop/game/qa123_beverages.rs#L561), [verify125](src/desktop/game/qa123_beverages.rs#L646), [verify126](src/desktop/game/qa123_beverages.rs#L920), [verify](src/desktop/game/qa123_beverages.rs#L401), [wait](src/desktop/game/qa123_beverages.rs#L56)

</details>

<details>
<summary>src/desktop/game/qa123_cook.rs</summary>

**New name**

- [Inputs](src/desktop/game/qa123_cook.rs#L8), [breakfast](src/desktop/game/qa123_cook.rs#L87), [circle](src/desktop/game/qa123_cook.rs#L79), [drag](src/desktop/game/qa123_cook.rs#L61), [e](src/desktop/game/qa123_cook.rs#L33), [esc](src/desktop/game/qa123_cook.rs#L34), [frame](src/desktop/game/qa123_cook.rs#L15), [key](src/desktop/game/qa123_cook.rs#L28), [new](src/desktop/game/qa123_cook.rs#L14), [pizza](src/desktop/game/qa123_cook.rs#L133)
- [raw\_mouse](src/desktop/game/qa123_cook.rs#L52), [ray](src/desktop/game/qa123_cook.rs#L69), [rinse](src/desktop/game/qa123_cook.rs#L78), [settle](src/desktop/game/qa123_cook.rs#L68), [sink](src/desktop/game/qa123_cook.rs#L77), [soup\_and\_microwave](src/desktop/game/qa123_cook.rs#L187), [station](src/desktop/game/qa123_cook.rs#L73), [table](src/desktop/game/qa123_cook.rs#L76), [ticks](src/desktop/game/qa123_cook.rs#L67), [verify](src/desktop/game/qa123_cook.rs#L299)
- [wheel](src/desktop/game/qa123_cook.rs#L35)

</details>

<details>
<summary>src/desktop/game/radical501_257.frag</summary>

**New name**

- [A](src/desktop/game/radical501_257.frag#L2220), [L](src/desktop/game/radical501_257.frag#L3369), [a](src/desktop/game/radical501_257.frag#L86), [aaFade](src/desktop/game/radical501_257.frag#L1240), [aa](src/desktop/game/radical501_257.frag#L76), [aaf](src/desktop/game/radical501_257.frag#L1218), [ab](src/desktop/game/radical501_257.frag#L1051), [access](src/desktop/game/radical501_257.frag#L2794), [across](src/desktop/game/radical501_257.frag#L2615), [activeGlare](src/desktop/game/radical501_257.frag#L1628)
- [activity101](src/desktop/game/radical501_257.frag#L3138), [actorShadow](src/desktop/game/radical501_257.frag#L443), [actorUsesSun](src/desktop/game/radical501_257.frag#L2648), [adapt](src/desktop/game/radical501_257.frag#L758), [adaptation](src/desktop/game/radical501_257.frag#L1491), [age](src/desktop/game/radical501_257.frag#L1294), [agitation](src/desktop/game/radical501_257.frag#L1328), [alongAA](src/desktop/game/radical501_257.frag#L561), [along](src/desktop/game/radical501_257.frag#L573), [alpha](src/desktop/game/radical501_257.frag#L903)
- [amber](src/desktop/game/radical501_257.frag#L2753), [ambient](src/desktop/game/radical501_257.frag#L719), [amount](src/desktop/game/radical501_257.frag#L777), [ang](src/desktop/game/radical501_257.frag#L3439), [ao](src/desktop/game/radical501_257.frag#L2849), [aperture](src/desktop/game/radical501_257.frag#L1319), [appColor](src/desktop/game/radical501_257.frag#L16), [area](src/desktop/game/radical501_257.frag#L3016), [artArea](src/desktop/game/radical501_257.frag#L2535), [at](src/desktop/game/radical501_257.frag#L70)
- [audio](src/desktop/game/radical501_257.frag#L2011), [average](src/desktop/game/radical501_257.frag#L547), [b](src/desktop/game/radical501_257.frag#L101), [backHit](src/desktop/game/radical501_257.frag#L1579), [back](src/desktop/game/radical501_257.frag#L1581), [bag](src/desktop/game/radical501_257.frag#L2807), [band](src/desktop/game/radical501_257.frag#L730), [bands](src/desktop/game/radical501_257.frag#L2606), [bars](src/desktop/game/radical501_257.frag#L1557), [base](src/desktop/game/radical501_257.frag#L557)
- [basinWhite209](src/desktop/game/radical501_257.frag#L2424), [basket](src/desktop/game/radical501_257.frag#L2817), [batch](src/desktop/game/radical501_257.frag#L2242), [bathCeil](src/desktop/game/radical501_257.frag#L2487), [bathEnergy](src/desktop/game/radical501_257.frag#L791), [bathFixture](src/desktop/game/radical501_257.frag#L2038), [bathInterior](src/desktop/game/radical501_257.frag#L2485), [bathSurface](src/desktop/game/radical501_257.frag#L851), [bathTileHead](src/desktop/game/radical501_257.frag#L2534), [bathZone](src/desktop/game/radical501_257.frag#L2874)
- [bath](src/desktop/game/radical501_257.frag#L715), [batter](src/desktop/game/radical501_257.frag#L3134), [bay](src/desktop/game/radical501_257.frag#L2787), [bead](src/desktop/game/radical501_257.frag#L1242), [beads](src/desktop/game/radical501_257.frag#L1389), [beam](src/desktop/game/radical501_257.frag#L2618), [beat](src/desktop/game/radical501_257.frag#L1924), [bedding](src/desktop/game/radical501_257.frag#L2941), [bedroomCeiling172](src/desktop/game/radical501_257.frag#L2504), [bedroomEdge172](src/desktop/game/radical501_257.frag#L2506)
- [bedroomRug](src/desktop/game/radical501_257.frag#L506), [bedroomToneZone172](src/desktop/game/radical501_257.frag#L3479), [below](src/desktop/game/radical501_257.frag#L2577), [bevel](src/desktop/game/radical501_257.frag#L2246), [bindingAA](src/desktop/game/radical501_257.frag#L2152), [binding](src/desktop/game/radical501_257.frag#L2153), [blanket](src/desktop/game/radical501_257.frag#L2041), [bleed](src/desktop/game/radical501_257.frag#L996), [blend](src/desktop/game/radical501_257.frag#L1162), [blenderJug](src/desktop/game/radical501_257.frag#L1873)
- [blob](src/desktop/game/radical501_257.frag#L99), [blocked](src/desktop/game/radical501_257.frag#L358), [blockerCount](src/desktop/game/radical501_257.frag#L397), [blur](src/desktop/game/radical501_257.frag#L1555), [boardHalf](src/desktop/game/radical501_257.frag#L3245), [boardTone](src/desktop/game/radical501_257.frag#L565), [board](src/desktop/game/radical501_257.frag#L562), [body](src/desktop/game/radical501_257.frag#L1760), [border](src/desktop/game/radical501_257.frag#L2122), [bottleLocalDirection106](src/desktop/game/radical501_257.frag#L136)
- [bottlePower](src/desktop/game/radical501_257.frag#L1743), [bottleSky](src/desktop/game/radical501_257.frag#L1744), [bottom](src/desktop/game/radical501_257.frag#L1430), [bounceLight](src/desktop/game/radical501_257.frag#L3049), [bounce](src/desktop/game/radical501_257.frag#L740), [bounced](src/desktop/game/radical501_257.frag#L2908), [boundary](src/desktop/game/radical501_257.frag#L549), [boundsX](src/desktop/game/radical501_257.frag#L2523), [boundsZ](src/desktop/game/radical501_257.frag#L2889), [boxes](src/desktop/game/radical501_257.frag#L2808)
- [breakup](src/desktop/game/radical501_257.frag#L1388), [brightMetal](src/desktop/game/radical501_257.frag#L3459), [broad](src/desktop/game/radical501_257.frag#L3428), [bubble](src/desktop/game/radical501_257.frag#L1930), [c](src/desktop/game/radical501_257.frag#L95), [cameraAcross](src/desktop/game/radical501_257.frag#L1753), [cameraClose98](src/desktop/game/radical501_257.frag#L1205), [can103](src/desktop/game/radical501_257.frag#L1429), [can](src/desktop/game/radical501_257.frag#L1426), [canopy](src/desktop/game/radical501_257.frag#L739)
- [cap](src/desktop/game/radical501_257.frag#L2810), [captured](src/desktop/game/radical501_257.frag#L2984), [caramel](src/desktop/game/radical501_257.frag#L1158), [cavityDark105](src/desktop/game/radical501_257.frag#L1339), [cavityFill](src/desktop/game/radical501_257.frag#L3376), [cavity](src/desktop/game/radical501_257.frag#L2995), [cell](src/desktop/game/radical501_257.frag#L71), [center](src/desktop/game/radical501_257.frag#L1216), [centre](src/desktop/game/radical501_257.frag#L1040), [chair](src/desktop/game/radical501_257.frag#L657)
- [chilled](src/desktop/game/radical501_257.frag#L1741), [chord](src/desktop/game/radical501_257.frag#L1790), [chosen](src/desktop/game/radical501_257.frag#L1352), [clearEdge](src/desktop/game/radical501_257.frag#L1846), [clear](src/desktop/game/radical501_257.frag#L950), [clipY](src/desktop/game/radical501_257.frag#L1677), [clip](src/desktop/game/radical501_257.frag#L157), [clipped](src/desktop/game/radical501_257.frag#L1676), [clock](src/desktop/game/radical501_257.frag#L1600), [closeView](src/desktop/game/radical501_257.frag#L3248)
- [close](src/desktop/game/radical501_257.frag#L3017), [closetStrip](src/desktop/game/radical501_257.frag#L909), [clothHit](src/desktop/game/radical501_257.frag#L1554), [cloth](src/desktop/game/radical501_257.frag#L844), [cloud](src/desktop/game/radical501_257.frag#L1284), [coXz](src/desktop/game/radical501_257.frag#L387), [coYz](src/desktop/game/radical501_257.frag#L388), [coating](src/desktop/game/radical501_257.frag#L2449), [col](src/desktop/game/radical501_257.frag#L1098), [coldDrops](src/desktop/game/radical501_257.frag#L1229)
- [color](src/desktop/game/radical501_257.frag#L597), [compactCeil](src/desktop/game/radical501_257.frag#L2497), [compactContact](src/desktop/game/radical501_257.frag#L2896), [cone](src/desktop/game/radical501_257.frag#L2744), [contact101](src/desktop/game/radical501_257.frag#L1970), [contactD](src/desktop/game/radical501_257.frag#L2516), [contactShade](src/desktop/game/radical501_257.frag#L2927), [contactWater](src/desktop/game/radical501_257.frag#L894), [contact](src/desktop/game/radical501_257.frag#L3027), [cookBubble98](src/desktop/game/radical501_257.frag#L1211)
- [cool](src/desktop/game/radical501_257.frag#L1306), [core](src/desktop/game/radical501_257.frag#L1224), [cornerBlend](src/desktop/game/radical501_257.frag#L2532), [cornerCavity](src/desktop/game/radical501_257.frag#L2533), [cornerDistance](src/desktop/game/radical501_257.frag#L2520), [corner](src/desktop/game/radical501_257.frag#L2804), [cosTerm](src/desktop/game/radical501_257.frag#L916), [count](src/desktop/game/radical501_257.frag#L3201), [counter](src/desktop/game/radical501_257.frag#L2957), [cov](src/desktop/game/radical501_257.frag#L1373)
- [cover](src/desktop/game/radical501_257.frag#L847), [craftBasinTap204](src/desktop/game/radical501_257.frag#L2396), [craftBrass204](src/desktop/game/radical501_257.frag#L2404), [craftGlaze204](src/desktop/game/radical501_257.frag#L2401), [craftMetal204](src/desktop/game/radical501_257.frag#L2400), [craftNickel204](src/desktop/game/radical501_257.frag#L2405), [craftPoint209](src/desktop/game/radical501_257.frag#L2392), [craftShower204](src/desktop/game/radical501_257.frag#L2393), [craftWaste204](src/desktop/game/radical501_257.frag#L2397), [craftWear204](src/desktop/game/radical501_257.frag#L2406)
- [crest](src/desktop/game/radical501_257.frag#L868), [crown](src/desktop/game/radical501_257.frag#L1891), [curl](src/desktop/game/radical501_257.frag#L2004), [curtainFabric](src/desktop/game/radical501_257.frag#L1350), [curtainFacing](src/desktop/game/radical501_257.frag#L1347), [curve](src/desktop/game/radical501_257.frag#L541), [cx](src/desktop/game/radical501_257.frag#L3095), [cycles](src/desktop/game/radical501_257.frag#L1386), [d2](src/desktop/game/radical501_257.frag#L987), [d49](src/desktop/game/radical501_257.frag#L873)
- [d](src/desktop/game/radical501_257.frag#L96), [darkLine](src/desktop/game/radical501_257.frag#L1830), [dark](src/desktop/game/radical501_257.frag#L1591), [day](src/desktop/game/radical501_257.frag#L1314), [daylightBeam](src/desktop/game/radical501_257.frag#L2602), [daylightTint](src/desktop/game/radical501_257.frag#L327), [dd](src/desktop/game/radical501_257.frag#L2213), [decalInk](src/desktop/game/radical501_257.frag#L3214), [deep](src/desktop/game/radical501_257.frag#L151), [deltaScreen](src/desktop/game/radical501_257.frag#L2986)
- [delta](src/desktop/game/radical501_257.frag#L273), [denom](src/desktop/game/radical501_257.frag#L82), [dense](src/desktop/game/radical501_257.frag#L1675), [depth](src/desktop/game/radical501_257.frag#L363), [deriv](src/desktop/game/radical501_257.frag#L1713), [design](src/desktop/game/radical501_257.frag#L1161), [desk](src/desktop/game/radical501_257.frag#L1535), [desktop](src/desktop/game/radical501_257.frag#L1613), [detail](src/desktop/game/radical501_257.frag#L484), [determinant](src/desktop/game/radical501_257.frag#L389)
- [diffusePortals](src/desktop/game/radical501_257.frag#L799), [diffuse](src/desktop/game/radical501_257.frag#L1685), [diffuser](src/desktop/game/radical501_257.frag#L2838), [digits](src/desktop/game/radical501_257.frag#L1090), [dims](src/desktop/game/radical501_257.frag#L3225), [dir](src/desktop/game/radical501_257.frag#L915), [directSun](src/desktop/game/radical501_257.frag#L755), [direct](src/desktop/game/radical501_257.frag#L724), [displayLum](src/desktop/game/radical501_257.frag#L3488), [displayRgb](src/desktop/game/radical501_257.frag#L3489)
- [dist](src/desktop/game/radical501_257.frag#L84), [distanceToGlass](src/desktop/game/radical501_257.frag#L2363), [diverter](src/desktop/game/radical501_257.frag#L2408), [done](src/desktop/game/radical501_257.frag#L1081), [doorBeverage](src/desktop/game/radical501_257.frag#L3366), [doorLed105](src/desktop/game/radical501_257.frag#L1340), [doorSpill105](src/desktop/game/radical501_257.frag#L173), [doorZ](src/desktop/game/radical501_257.frag#L2672), [door](src/desktop/game/radical501_257.frag#L270), [dose](src/desktop/game/radical501_257.frag#L2800)
- [dotD](src/desktop/game/radical501_257.frag#L3332), [dotMask](src/desktop/game/radical501_257.frag#L3265), [dots](src/desktop/game/radical501_257.frag#L1609), [down](src/desktop/game/radical501_257.frag#L988), [drawerTowel2](src/desktop/game/radical501_257.frag#L3079), [drink](src/desktop/game/radical501_257.frag#L1680), [drop](src/desktop/game/radical501_257.frag#L1382), [dryFoot](src/desktop/game/radical501_257.frag#L1794), [dryVisibility](src/desktop/game/radical501_257.frag#L2085), [dusk](src/desktop/game/radical501_257.frag#L1490)
- [dw](src/desktop/game/radical501_257.frag#L955), [dxContinuous](src/desktop/game/radical501_257.frag#L569), [dxOriginal](src/desktop/game/radical501_257.frag#L570), [dx](src/desktop/game/radical501_257.frag#L104), [dye2](src/desktop/game/radical501_257.frag#L3083), [dye](src/desktop/game/radical501_257.frag#L493), [e](src/desktop/game/radical501_257.frag#L1001), [ed](src/desktop/game/radical501_257.frag#L2212), [edge145](src/desktop/game/radical501_257.frag#L3236), [edgeLight](src/desktop/game/radical501_257.frag#L1667)
- [edge](src/desktop/game/radical501_257.frag#L23), [editing](src/desktop/game/radical501_257.frag#L1269), [egg](src/desktop/game/radical501_257.frag#L3133), [ellipse](src/desktop/game/radical501_257.frag#L612), [emboss](src/desktop/game/radical501_257.frag#L3442), [emit](src/desktop/game/radical501_257.frag#L2985), [endSpan](src/desktop/game/radical501_257.frag#L2553), [endWall](src/desktop/game/radical501_257.frag#L2233), [end](src/desktop/game/radical501_257.frag#L2890), [ends](src/desktop/game/radical501_257.frag#L913)
- [energy](src/desktop/game/radical501_257.frag#L1745), [entryEnergy](src/desktop/game/radical501_257.frag#L788), [entryInterior](src/desktop/game/radical501_257.frag#L2486), [entryLevel](src/desktop/game/radical501_257.frag#L2894), [env](src/desktop/game/radical501_257.frag#L3175), [eveningWarmth](src/desktop/game/radical501_257.frag#L323), [evening](src/desktop/game/radical501_257.frag#L2705), [exact](src/desktop/game/radical501_257.frag#L1776), [excess](src/desktop/game/radical501_257.frag#L3469), [exposed](src/desktop/game/radical501_257.frag#L2711)
- [extent](src/desktop/game/radical501_257.frag#L630), [exteriorPane](src/desktop/game/radical501_257.frag#L1905), [eye49](src/desktop/game/radical501_257.frag#L877), [eyeNormal](src/desktop/game/radical501_257.frag#L1879), [fLocal](src/desktop/game/radical501_257.frag#L1413), [fPixel](src/desktop/game/radical501_257.frag#L1414), [fTile](src/desktop/game/radical501_257.frag#L1411), [f](src/desktop/game/radical501_257.frag#L72), [fabricLift](src/desktop/game/radical501_257.frag#L2803), [fabric](src/desktop/game/radical501_257.frag#L1564)
- [face](src/desktop/game/radical501_257.frag#L1739), [facingWet49](src/desktop/game/radical501_257.frag#L2442), [facing](src/desktop/game/radical501_257.frag#L448), [fade](src/desktop/game/radical501_257.frag#L413), [fall49](src/desktop/game/radical501_257.frag#L2171), [fall](src/desktop/game/radical501_257.frag#L1383), [fallback](src/desktop/game/radical501_257.frag#L2580), [falloff](src/desktop/game/radical501_257.frag#L2005), [farBank](src/desktop/game/radical501_257.frag#L491), [farP](src/desktop/game/radical501_257.frag#L88)
- [feather](src/desktop/game/radical501_257.frag#L767), [feet](src/desktop/game/radical501_257.frag#L2816), [field](src/desktop/game/radical501_257.frag#L1336), [fill](src/desktop/game/radical501_257.frag#L2385), [film49](src/desktop/game/radical501_257.frag#L2445), [film](src/desktop/game/radical501_257.frag#L2183), [filter](src/desktop/game/radical501_257.frag#L1387), [fine](src/desktop/game/radical501_257.frag#L3447), [finishTile](src/desktop/game/radical501_257.frag#L303), [finish](src/desktop/game/radical501_257.frag#L2254)
- [first](src/desktop/game/radical501_257.frag#L419), [fit](src/desktop/game/radical501_257.frag#L19), [fixedLocalUp](src/desktop/game/radical501_257.frag#L1777), [fixedRight](src/desktop/game/radical501_257.frag#L775), [fixtureGlint](src/desktop/game/radical501_257.frag#L692), [flash](src/desktop/game/radical501_257.frag#L1954), [flatBottle](src/desktop/game/radical501_257.frag#L1427), [flax](src/desktop/game/radical501_257.frag#L494), [fleck](src/desktop/game/radical501_257.frag#L1480), [floorFinish](src/desktop/game/radical501_257.frag#L556)
- [floorMat](src/desktop/game/radical501_257.frag#L2039), [floorSurface](src/desktop/game/radical501_257.frag#L2478), [floorTone](src/desktop/game/radical501_257.frag#L3191), [floorWeight](src/desktop/game/radical501_257.frag#L989), [flow](src/desktop/game/radical501_257.frag#L1299), [foamEdge](src/desktop/game/radical501_257.frag#L871), [foam](src/desktop/game/radical501_257.frag#L1920), [fold](src/desktop/game/radical501_257.frag#L1282), [folded2](src/desktop/game/radical501_257.frag#L3078), [foldedLinen](src/desktop/game/radical501_257.frag#L2332)
- [folds](src/desktop/game/radical501_257.frag#L857), [foodContact107](src/desktop/game/radical501_257.frag#L200), [foodFoot107](src/desktop/game/radical501_257.frag#L196), [foodSoft107](src/desktop/game/radical501_257.frag#L192), [footprint2](src/desktop/game/radical501_257.frag#L2313), [footprintPx](src/desktop/game/radical501_257.frag#L2013), [footprint](src/desktop/game/radical501_257.frag#L520), [fraction](src/desktop/game/radical501_257.frag#L1771), [frameSurface](src/desktop/game/radical501_257.frag#L2668), [frame](src/desktop/game/radical501_257.frag#L18)
- [frames](src/desktop/game/radical501_257.frag#L1012), [fresnel](src/desktop/game/radical501_257.frag#L860), [fridgeContact101](src/desktop/game/radical501_257.frag#L258), [fridgeInnerDoor](src/desktop/game/radical501_257.frag#L3365), [fridgeInside](src/desktop/game/radical501_257.frag#L3364), [fridgeLevel](src/desktop/game/radical501_257.frag#L3361), [fridgeOpen](src/desktop/game/radical501_257.frag#L3362), [frontGate](src/desktop/game/radical501_257.frag#L3372), [frontPrint](src/desktop/game/radical501_257.frag#L1434), [froth](src/desktop/game/radical501_257.frag#L1938)
- [furnitureContact](src/desktop/game/radical501_257.frag#L634), [g2](src/desktop/game/radical501_257.frag#L1543), [g](src/desktop/game/radical501_257.frag#L418), [galleyWeight](src/desktop/game/radical501_257.frag#L963), [galley](src/desktop/game/radical501_257.frag#L2037), [gamut](src/desktop/game/radical501_257.frag#L3492), [gap](src/desktop/game/radical501_257.frag#L364), [gate](src/desktop/game/radical501_257.frag#L2786), [gauge](src/desktop/game/radical501_257.frag#L1367), [ghost](src/desktop/game/radical501_257.frag#L3212)
- [glassAlpha](src/desktop/game/radical501_257.frag#L1721), [glassColor](src/desktop/game/radical501_257.frag#L1707), [glassSky](src/desktop/game/radical501_257.frag#L1562), [glass](src/desktop/game/radical501_257.frag#L1496), [glaze](src/desktop/game/radical501_257.frag#L582), [gleam](src/desktop/game/radical501_257.frag#L1949), [glintSide](src/desktop/game/radical501_257.frag#L707), [glint](src/desktop/game/radical501_257.frag#L685), [glints](src/desktop/game/radical501_257.frag#L1332), [gloss](src/desktop/game/radical501_257.frag#L1125)
- [glyph](src/desktop/game/radical501_257.frag#L1103), [grainF](src/desktop/game/radical501_257.frag#L3440), [grainST](src/desktop/game/radical501_257.frag#L568), [grainUV](src/desktop/game/radical501_257.frag#L566), [grain](src/desktop/game/radical501_257.frag#L571), [grate](src/desktop/game/radical501_257.frag#L1725), [grazing](src/desktop/game/radical501_257.frag#L1489), [gridAlpha](src/desktop/game/radical501_257.frag#L1720), [grid](src/desktop/game/radical501_257.frag#L1212), [grille](src/desktop/game/radical501_257.frag#L2026)
- [grip209](src/desktop/game/radical501_257.frag#L2412), [grip](src/desktop/game/radical501_257.frag#L3445), [grout](src/desktop/game/radical501_257.frag#L2215), [gx](src/desktop/game/radical501_257.frag#L353), [h](src/desktop/game/radical501_257.frag#L73), [halfLine](src/desktop/game/radical501_257.frag#L1379), [halfSize](src/desktop/game/radical501_257.frag#L1250), [halfVector](src/desktop/game/radical501_257.frag#L688), [hallEnergy](src/desktop/game/radical501_257.frag#L784), [hallFront](src/desktop/game/radical501_257.frag#L2480)
- [hallLintel](src/desktop/game/radical501_257.frag#L2481), [hallRoofEdge](src/desktop/game/radical501_257.frag#L2483), [hallSunTile](src/desktop/game/radical501_257.frag#L373), [hall](src/desktop/game/radical501_257.frag#L1315), [hand49](src/desktop/game/radical501_257.frag#L1366), [hash](src/desktop/game/radical501_257.frag#L94), [haze](src/desktop/game/radical501_257.frag#L2368), [head](src/desktop/game/radical501_257.frag#L2659), [heat](src/desktop/game/radical501_257.frag#L1292), [heel](src/desktop/game/radical501_257.frag#L1751)
- [height](src/desktop/game/radical501_257.frag#L769), [held](src/desktop/game/radical501_257.frag#L137), [hem49](src/desktop/game/radical501_257.frag#L2443), [hemWeight](src/desktop/game/radical501_257.frag#L2063), [hem](src/desktop/game/radical501_257.frag#L500), [hi](src/desktop/game/radical501_257.frag#L156), [highballShell](src/desktop/game/radical501_257.frag#L1874), [highlight](src/desktop/game/radical501_257.frag#L1704), [hinge](src/desktop/game/radical501_257.frag#L178), [hitDoor](src/desktop/game/radical501_257.frag#L1039)
- [hit](src/desktop/game/radical501_257.frag#L472), [hole](src/desktop/game/radical501_257.frag#L2017), [hood](src/desktop/game/radical501_257.frag#L917), [horizon](src/desktop/game/radical501_257.frag#L2279), [hotBand](src/desktop/game/radical501_257.frag#L3288), [hung2](src/desktop/game/radical501_257.frag#L3076), [i](src/desktop/game/radical501_257.frag#L2120), [id](src/desktop/game/radical501_257.frag#L93), [illum](src/desktop/game/radical501_257.frag#L900), [index](src/desktop/game/radical501_257.frag#L3331)
- [influence](src/desktop/game/radical501_257.frag#L3315), [ink](src/desktop/game/radical501_257.frag#L3097), [inner](src/desktop/game/radical501_257.frag#L1735), [insideStock](src/desktop/game/radical501_257.frag#L3363), [inside](src/desktop/game/radical501_257.frag#L1681), [interference](src/desktop/game/radical501_257.frag#L1331), [interior](src/desktop/game/radical501_257.frag#L1882), [inv](src/desktop/game/radical501_257.frag#L141), [ior](src/desktop/game/radical501_257.frag#L1787), [item](src/desktop/game/radical501_257.frag#L1424)
- [ivory](src/desktop/game/radical501_257.frag#L1160), [jambDist](src/desktop/game/radical501_257.frag#L3013), [jamb](src/desktop/game/radical501_257.frag#L2658), [jn](src/desktop/game/radical501_257.frag#L1922), [join](src/desktop/game/radical501_257.frag#L2155), [junction](src/desktop/game/radical501_257.frag#L3385), [k](src/desktop/game/radical501_257.frag#L102), [key145](src/desktop/game/radical501_257.frag#L3241), [key](src/desktop/game/radical501_257.frag#L721), [kitchenTile](src/desktop/game/radical501_257.frag#L307)
- [l](src/desktop/game/radical501_257.frag#L2675), [lace](src/desktop/game/radical501_257.frag#L1940), [lake](src/desktop/game/radical501_257.frag#L604), [lampBase](src/desktop/game/radical501_257.frag#L2949), [lampIndex](src/desktop/game/radical501_257.frag#L3292), [lamp](src/desktop/game/radical501_257.frag#L864), [lane49](src/desktop/game/radical501_257.frag#L2444), [lane](src/desktop/game/radical501_257.frag#L1291), [largeRoom](src/desktop/game/radical501_257.frag#L2499), [lateral](src/desktop/game/radical501_257.frag#L154)
- [latteFoam](src/desktop/game/radical501_257.frag#L1151), [latteHeart](src/desktop/game/radical501_257.frag#L1144), [latteInk](src/desktop/game/radical501_257.frag#L1140), [latteOval](src/desktop/game/radical501_257.frag#L1141), [leaf](src/desktop/game/radical501_257.frag#L2879), [ledPos](src/desktop/game/radical501_257.frag#L3293), [led](src/desktop/game/radical501_257.frag#L1101), [left](src/desktop/game/radical501_257.frag#L776), [legacy](src/desktop/game/radical501_257.frag#L3007), [legs](src/desktop/game/radical501_257.frag#L640)
- [lens](src/desktop/game/radical501_257.frag#L1127), [level](src/desktop/game/radical501_257.frag#L2982), [lever](src/desktop/game/radical501_257.frag#L2411), [life](src/desktop/game/radical501_257.frag#L1220), [light98](src/desktop/game/radical501_257.frag#L3116), [lightAt](src/desktop/game/radical501_257.frag#L3368), [lightLine](src/desktop/game/radical501_257.frag#L1831), [light](src/desktop/game/radical501_257.frag#L974), [limit](src/desktop/game/radical501_257.frag#L376), [lineIntegral](src/desktop/game/radical501_257.frag#L914)
- [line](src/desktop/game/radical501_257.frag#L482), [linenGrad](src/desktop/game/radical501_257.frag#L315), [linen](src/desktop/game/radical501_257.frag#L312), [linger](src/desktop/game/radical501_257.frag#L1226), [lint](src/desktop/game/radical501_257.frag#L1724), [lipDark](src/desktop/game/radical501_257.frag#L1832), [lip](src/desktop/game/radical501_257.frag#L1467), [liquidBase](src/desktop/game/radical501_257.frag#L1802), [liquidMeniscus](src/desktop/game/radical501_257.frag#L1693), [liquidPlane106](src/desktop/game/radical501_257.frag#L146)
- [liquidTone](src/desktop/game/radical501_257.frag#L1809), [liquid](src/desktop/game/radical501_257.frag#L1687), [lit](src/desktop/game/radical501_257.frag#L1225), [liveDisplay](src/desktop/game/radical501_257.frag#L2981), [live](src/desktop/game/radical501_257.frag#L1939), [lo](src/desktop/game/radical501_257.frag#L155), [lobe](src/desktop/game/radical501_257.frag#L975), [localBounce](src/desktop/game/radical501_257.frag#L2719), [localDisplay](src/desktop/game/radical501_257.frag#L2980), [localFalloff](src/desktop/game/radical501_257.frag#L3371)
- [localLight](src/desktop/game/radical501_257.frag#L3152), [localLivingLight](src/desktop/game/radical501_257.frag#L713), [local](src/desktop/game/radical501_257.frag#L2963), [lockScreen](src/desktop/game/radical501_257.frag#L1532), [longitudinal](src/desktop/game/radical501_257.frag#L3339), [loungeRug](src/desktop/game/radical501_257.frag#L488), [lowLight](src/desktop/game/radical501_257.frag#L1845), [low](src/desktop/game/radical501_257.frag#L2590), [lower](src/desktop/game/radical501_257.frag#L204), [lum](src/desktop/game/radical501_257.frag#L3060)
- [luma](src/desktop/game/radical501_257.frag#L512), [luminance](src/desktop/game/radical501_257.frag#L2372), [ly](src/desktop/game/radical501_257.frag#L105), [m](src/desktop/game/radical501_257.frag#L432), [mainWindowShaft](src/desktop/game/radical501_257.frag#L835), [main](src/desktop/game/radical501_257.frag#L1247), [mapped](src/desktop/game/radical501_257.frag#L20), [mark](src/desktop/game/radical501_257.frag#L1129), [matContact](src/desktop/game/radical501_257.frag#L3053), [matEdge](src/desktop/game/radical501_257.frag#L3052)
- [milk](src/desktop/game/radical501_257.frag#L1167), [mineral](src/desktop/game/radical501_257.frag#L585), [minuteOfDay](src/desktop/game/radical501_257.frag#L1602), [modeAt](src/desktop/game/radical501_257.frag#L1121), [modePilot](src/desktop/game/radical501_257.frag#L1122), [monster102](src/desktop/game/radical501_257.frag#L1428), [monster](src/desktop/game/radical501_257.frag#L3422), [morningWarmth](src/desktop/game/radical501_257.frag#L319), [mottling](src/desktop/game/radical501_257.frag#L2304), [movingBathMetal209](src/desktop/game/radical501_257.frag#L2391)
- [n](src/desktop/game/radical501_257.frag#L1321), [nap](src/desktop/game/radical501_257.frag#L3164), [narrow](src/desktop/game/radical501_257.frag#L3039), [nd](src/desktop/game/radical501_257.frag#L726), [ndc](src/desktop/game/radical501_257.frag#L335), [nearBank](src/desktop/game/radical501_257.frag#L492), [nearFade](src/desktop/game/radical501_257.frag#L3153), [nearP](src/desktop/game/radical501_257.frag#L87), [nearPane](src/desktop/game/radical501_257.frag#L750), [nearX](src/desktop/game/radical501_257.frag#L2527)
- [nearZ](src/desktop/game/radical501_257.frag#L2528), [near](src/desktop/game/radical501_257.frag#L984), [neckReflection](src/desktop/game/radical501_257.frag#L1848), [neck](src/desktop/game/radical501_257.frag#L1844), [night](src/desktop/game/radical501_257.frag#L2282), [nn](src/desktop/game/radical501_257.frag#L2315), [norm](src/desktop/game/radical501_257.frag#L437), [oat](src/desktop/game/radical501_257.frag#L2121), [occ](src/desktop/game/radical501_257.frag#L2946), [offset](src/desktop/game/radical501_257.frag#L402)
- [oil](src/desktop/game/radical501_257.frag#L3131), [oldPost](src/desktop/game/radical501_257.frag#L3006), [opacity](src/desktop/game/radical501_257.frag#L1258), [opalY](src/desktop/game/radical501_257.frag#L2837), [opal](src/desktop/game/radical501_257.frag#L1510), [open](src/desktop/game/radical501_257.frag#L1005), [opened](src/desktop/game/radical501_257.frag#L174), [opening](src/desktop/game/radical501_257.frag#L714), [opticalAbsorb](src/desktop/game/radical501_257.frag#L1807), [osWallpaper](src/desktop/game/radical501_257.frag#L589)
- [outline](src/desktop/game/radical501_257.frag#L3211), [outsideRain](src/desktop/game/radical501_257.frag#L80), [outside](src/desktop/game/radical501_257.frag#L2365), [outward](src/desktop/game/radical501_257.frag#L1893), [oven79Bar](src/desktop/game/radical501_257.frag#L1050), [oven79Digit](src/desktop/game/radical501_257.frag#L1067), [oven79Mask](src/desktop/game/radical501_257.frag#L1055), [oven79Screen](src/desktop/game/radical501_257.frag#L1079), [over](src/desktop/game/radical501_257.frag#L2364), [overheadBlock](src/desktop/game/radical501_257.frag#L2578)
- [overheadReceiver](src/desktop/game/radical501_257.frag#L2717), [p](src/desktop/game/radical501_257.frag#L338), [pad](src/desktop/game/radical501_257.frag#L2964), [painted](src/desktop/game/radical501_257.frag#L3109), [panScan](src/desktop/game/radical501_257.frag#L3129), [paneGloss](src/desktop/game/radical501_257.frag#L2636), [paneHit](src/desktop/game/radical501_257.frag#L1553), [paneRain](src/desktop/game/radical501_257.frag#L91), [pane](src/desktop/game/radical501_257.frag#L475), [panel](src/desktop/game/radical501_257.frag#L1757)
- [paper](src/desktop/game/radical501_257.frag#L2253), [partitionEdge101](src/desktop/game/radical501_257.frag#L2886), [passage](src/desktop/game/radical501_257.frag#L2790), [pathWet](src/desktop/game/radical501_257.frag#L1792), [path](src/desktop/game/radical501_257.frag#L1793), [paused](src/desktop/game/radical501_257.frag#L1082), [peak](src/desktop/game/radical501_257.frag#L3491), [penumbra](src/desktop/game/radical501_257.frag#L841), [perimeterShade](src/desktop/game/radical501_257.frag#L2895), [phase](src/desktop/game/radical501_257.frag#L380)
- [phoneSlot](src/desktop/game/radical501_257.frag#L3207), [pictureOn](src/desktop/game/radical501_257.frag#L1614), [picture](src/desktop/game/radical501_257.frag#L1589), [pile222](src/desktop/game/radical501_257.frag#L2434), [pile](src/desktop/game/radical501_257.frag#L2345), [pitch](src/desktop/game/radical501_257.frag#L2236), [pixel](src/desktop/game/radical501_257.frag#L27), [plane](src/desktop/game/radical501_257.frag#L152), [planted](src/desktop/game/radical501_257.frag#L2935), [plaster](src/desktop/game/radical501_257.frag#L2256)
- [pleat](src/desktop/game/radical501_257.frag#L3278), [pocketWindow](src/desktop/game/radical501_257.frag#L772), [pointLight](src/desktop/game/radical501_257.frag#L1750), [polished](src/desktop/game/radical501_257.frag#L2477), [pool](src/desktop/game/radical501_257.frag#L718), [portalSurface](src/desktop/game/radical501_257.frag#L780), [portalWindow](src/desktop/game/radical501_257.frag#L764), [pos](src/desktop/game/radical501_257.frag#L378), [post](src/desktop/game/radical501_257.frag#L652), [pot](src/desktop/game/radical501_257.frag#L3283)
- [power](src/desktop/game/radical501_257.frag#L717), [printed](src/desktop/game/radical501_257.frag#L3425), [probe](src/desktop/game/radical501_257.frag#L1029), [programSeconds](src/desktop/game/radical501_257.frag#L1084), [projectedSun](src/desktop/game/radical501_257.frag#L2593), [projected](src/desktop/game/radical501_257.frag#L333), [pulse](src/desktop/game/radical501_257.frag#L3213), [px](src/desktop/game/radical501_257.frag#L1989), [q](src/desktop/game/radical501_257.frag#L179), [quartzWhite209](src/desktop/game/radical501_257.frag#L2427)
- [r2](src/desktop/game/radical501_257.frag#L693), [r49](src/desktop/game/radical501_257.frag#L874), [r](src/desktop/game/radical501_257.frag#L704), [rack](src/desktop/game/radical501_257.frag#L265), [radius](src/desktop/game/radical501_257.frag#L98), [rail](src/desktop/game/radical501_257.frag#L3380), [rainHash](src/desktop/game/radical501_257.frag#L68), [rainLayer](src/desktop/game/radical501_257.frag#L69), [rainy](src/desktop/game/radical501_257.frag#L2373), [rand](src/desktop/game/radical501_257.frag#L702)
- [rate](src/desktop/game/radical501_257.frag#L2417), [ratioStep](src/desktop/game/radical501_257.frag#L422), [ratio](src/desktop/game/radical501_257.frag#L421), [rawPeak](src/desktop/game/radical501_257.frag#L3466), [rayUp](src/desktop/game/radical501_257.frag#L1791), [ray](src/desktop/game/radical501_257.frag#L81), [rd](src/desktop/game/radical501_257.frag#L1020), [reach](src/desktop/game/radical501_257.frag#L837), [readable](src/desktop/game/radical501_257.frag#L1629), [rearFlat](src/desktop/game/radical501_257.frag#L1433)
- [receiver](src/desktop/game/radical501_257.frag#L2662), [reference](src/desktop/game/radical501_257.frag#L3061), [reflectedMix](src/desktop/game/radical501_257.frag#L1814), [reflectedSun](src/desktop/game/radical501_257.frag#L2647), [reflected](src/desktop/game/radical501_257.frag#L1488), [reflection](src/desktop/game/radical501_257.frag#L605), [remain](src/desktop/game/radical501_257.frag#L1085), [rest](src/desktop/game/radical501_257.frag#L2822), [result](src/desktop/game/radical501_257.frag#L800), [returnLight](src/desktop/game/radical501_257.frag#L1546)
- [revealPlaster](src/desktop/game/radical501_257.frag#L2670), [rgb](src/desktop/game/radical501_257.frag#L1765), [rib](src/desktop/game/radical501_257.frag#L2303), [ribbon](src/desktop/game/radical501_257.frag#L2167), [ridge](src/desktop/game/radical501_257.frag#L599), [ridges](src/desktop/game/radical501_257.frag#L3446), [right](src/desktop/game/radical501_257.frag#L1087), [rim](src/desktop/game/radical501_257.frag#L1478), [ring](src/desktop/game/radical501_257.frag#L706), [ripple](src/desktop/game/radical501_257.frag#L1264)
- [roofInset](src/desktop/game/radical501_257.frag#L2500), [roomID](src/desktop/game/radical501_257.frag#L2204), [rough](src/desktop/game/radical501_257.frag#L3180), [rowA](src/desktop/game/radical501_257.frag#L532), [rowB](src/desktop/game/radical501_257.frag#L535), [rowC](src/desktop/game/radical501_257.frag#L538), [rowSum](src/desktop/game/radical501_257.frag#L433), [rowWeight](src/desktop/game/radical501_257.frag#L434), [rowX](src/desktop/game/radical501_257.frag#L384), [rowY](src/desktop/game/radical501_257.frag#L385)
- [rows](src/desktop/game/radical501_257.frag#L446), [rr](src/desktop/game/radical501_257.frag#L1154), [rstrip](src/desktop/game/radical501_257.frag#L3434), [rtc](src/desktop/game/radical501_257.frag#L1083), [rugContact](src/desktop/game/radical501_257.frag#L2547), [run](src/desktop/game/radical501_257.frag#L1080), [rw](src/desktop/game/radical501_257.frag#L352), [rx](src/desktop/game/radical501_257.frag#L349), [ry](src/desktop/game/radical501_257.frag#L350), [rz](src/desktop/game/radical501_257.frag#L351)
- [s](src/desktop/game/radical501_257.frag#L207), [sampleAt](src/desktop/game/radical501_257.frag#L2681), [sampleTone](src/desktop/game/radical501_257.frag#L3058), [sampledUV](src/desktop/game/radical501_257.frag#L567), [sashFrame](src/desktop/game/radical501_257.frag#L462), [sashOpening](src/desktop/game/radical501_257.frag#L466), [satinPull](src/desktop/game/radical501_257.frag#L2452), [scale](src/desktop/game/radical501_257.frag#L2146), [scan](src/desktop/game/radical501_257.frag#L3114), [screenBrightness](src/desktop/game/radical501_257.frag#L1599)
- [sd](src/desktop/game/radical501_257.frag#L3298), [sdf](src/desktop/game/radical501_257.frag#L621), [seam](src/desktop/game/radical501_257.frag#L575), [seatHit](src/desktop/game/radical501_257.frag#L1578), [seat](src/desktop/game/radical501_257.frag#L679), [seed](src/desktop/game/radical501_257.frag#L1384), [selected](src/desktop/game/radical501_257.frag#L936), [sensor](src/desktop/game/radical501_257.frag#L2777), [sewn](src/desktop/game/radical501_257.frag#L2118), [shadeFeet](src/desktop/game/radical501_257.frag#L2818)
- [shade](src/desktop/game/radical501_257.frag#L635), [shadowTile](src/desktop/game/radical501_257.frag#L331), [shadow](src/desktop/game/radical501_257.frag#L268), [shaft](src/desktop/game/radical501_257.frag#L2644), [shape](src/desktop/game/radical501_257.frag#L1285), [sheen](src/desktop/game/radical501_257.frag#L100), [sheets](src/desktop/game/radical501_257.frag#L2299), [shelfY](src/desktop/game/radical501_257.frag#L2815), [shelf](src/desktop/game/radical501_257.frag#L262), [shimmer](src/desktop/game/radical501_257.frag#L1390)
- [shine](src/desktop/game/radical501_257.frag#L689), [shoeZ](src/desktop/game/radical501_257.frag#L2824), [shoe](src/desktop/game/radical501_257.frag#L2928), [shoes](src/desktop/game/radical501_257.frag#L2934), [shortPath](src/desktop/game/radical501_257.frag#L1803), [shoulder](src/desktop/game/radical501_257.frag#L1752), [side222](src/desktop/game/radical501_257.frag#L2438), [sideBand](src/desktop/game/radical501_257.frag#L2558), [sideContact](src/desktop/game/radical501_257.frag#L2559), [sideGlare](src/desktop/game/radical501_257.frag#L1626)
- [sideNormal](src/desktop/game/radical501_257.frag#L1754), [sideSpan](src/desktop/game/radical501_257.frag#L2557), [sideThrough](src/desktop/game/radical501_257.frag#L1808), [side](src/desktop/game/radical501_257.frag#L180), [sideseam](src/desktop/game/radical501_257.frag#L2062), [sigma](src/desktop/game/radical501_257.frag#L416), [silhouette](src/desktop/game/radical501_257.frag#L2920), [silk](src/desktop/game/radical501_257.frag#L2418), [site](src/desktop/game/radical501_257.frag#L271), [size](src/desktop/game/radical501_257.frag#L17)
- [skyLevel](src/desktop/game/radical501_257.frag#L330), [sky](src/desktop/game/radical501_257.frag#L594), [slope](src/desktop/game/radical501_257.frag#L355), [slot](src/desktop/game/radical501_257.frag#L3203), [smoked](src/desktop/game/radical501_257.frag#L1723), [soapFilm](src/desktop/game/radical501_257.frag#L698), [sofa](src/desktop/game/radical501_257.frag#L1582), [soft](src/desktop/game/radical501_257.frag#L276), [soleShadow](src/desktop/game/radical501_257.frag#L624), [soles](src/desktop/game/radical501_257.frag#L2825)
- [span](src/desktop/game/radical501_257.frag#L181), [sparkle](src/desktop/game/radical501_257.frag#L1950), [spec](src/desktop/game/radical501_257.frag#L1759), [spillThrough](src/desktop/game/radical501_257.frag#L2725), [spill](src/desktop/game/radical501_257.frag#L2682), [spin49](src/desktop/game/radical501_257.frag#L876), [spiral49](src/desktop/game/radical501_257.frag#L875), [spoke](src/desktop/game/radical501_257.frag#L661), [spot](src/desktop/game/radical501_257.frag#L2751), [spots](src/desktop/game/radical501_257.frag#L3104)
- [spray](src/desktop/game/radical501_257.frag#L1363), [spread](src/desktop/game/radical501_257.frag#L450), [sq](src/desktop/game/radical501_257.frag#L3311), [square](src/desktop/game/radical501_257.frag#L3413), [st](src/desktop/game/radical501_257.frag#L300), [stable](src/desktop/game/radical501_257.frag#L1219), [stand](src/desktop/game/radical501_257.frag#L2948), [stepLight](src/desktop/game/radical501_257.frag#L3334), [stillTowel2](src/desktop/game/radical501_257.frag#L3081), [stitch](src/desktop/game/radical501_257.frag#L1991)
- [stitches](src/desktop/game/radical501_257.frag#L2156), [stone](src/desktop/game/radical501_257.frag#L1471), [streak](src/desktop/game/radical501_257.frag#L77), [strength](src/desktop/game/radical501_257.frag#L1365), [strip](src/desktop/game/radical501_257.frag#L1749), [stripe](src/desktop/game/radical501_257.frag#L1466), [structureCavity](src/desktop/game/radical501_257.frag#L2517), [structure](src/desktop/game/radical501_257.frag#L2514), [studioEnergy](src/desktop/game/radical501_257.frag#L794), [studio](src/desktop/game/radical501_257.frag#L2714)
- [sumDistance](src/desktop/game/radical501_257.frag#L396), [sun](src/desktop/game/radical501_257.frag#L490), [support](src/desktop/game/radical501_257.frag#L3384), [surface](src/desktop/game/radical501_257.frag#L901), [swish](src/desktop/game/radical501_257.frag#L1404), [t0](src/desktop/game/radical501_257.frag#L85), [t](src/desktop/game/radical501_257.frag#L524), [table](src/desktop/game/radical501_257.frag#L639), [tag](src/desktop/game/radical501_257.frag#L3404), [tail](src/desktop/game/radical501_257.frag#L2225)
- [taper](src/desktop/game/radical501_257.frag#L1393), [tc](src/desktop/game/radical501_257.frag#L1552), [temp](src/desktop/game/radical501_257.frag#L2409), [texelSpan](src/desktop/game/radical501_257.frag#L2159), [thick](src/desktop/game/radical501_257.frag#L1861), [thin](src/desktop/game/radical501_257.frag#L1201), [thread](src/desktop/game/radical501_257.frag#L2068), [threads](src/desktop/game/radical501_257.frag#L2119), [throat](src/desktop/game/radical501_257.frag#L2876), [throughColor](src/desktop/game/radical501_257.frag#L1821)
- [through](src/desktop/game/radical501_257.frag#L918), [tide](src/desktop/game/radical501_257.frag#L1329), [tileSize](src/desktop/game/radical501_257.frag#L374), [tile](src/desktop/game/radical501_257.frag#L298), [tintWater](src/desktop/game/radical501_257.frag#L869), [toCeiling](src/desktop/game/radical501_257.frag#L2583), [toPane](src/desktop/game/radical501_257.frag#L2584), [toiletWhite209](src/desktop/game/radical501_257.frag#L2425), [toneZone172](src/desktop/game/radical501_257.frag#L3481), [topTape](src/desktop/game/radical501_257.frag#L2061)
- [top](src/desktop/game/radical501_257.frag#L1431), [tower](src/desktop/game/radical501_257.frag#L2597), [tp](src/desktop/game/radical501_257.frag#L1551), [track](src/desktop/game/radical501_257.frag#L1132), [trail](src/desktop/game/radical501_257.frag#L106), [transmissionBeer](src/desktop/game/radical501_257.frag#L1806), [transmission](src/desktop/game/radical501_257.frag#L1761), [transmitted](src/desktop/game/radical501_257.frag#L1691), [transportBounceLite](src/desktop/game/radical501_257.frag#L970), [transportBounce](src/desktop/game/radical501_257.frag#L978)
- [transportBounds](src/desktop/game/radical501_257.frag#L929), [transportFloor](src/desktop/game/radical501_257.frag#L935), [transportHallPane](src/desktop/game/radical501_257.frag#L1004), [transportIncident](src/desktop/game/radical501_257.frag#L953), [transportProbe](src/desktop/game/radical501_257.frag#L1015), [transportRect](src/desktop/game/radical501_257.frag#L1000), [transportRoom](src/desktop/game/radical501_257.frag#L2734), [transportSky](src/desktop/game/radical501_257.frag#L949), [transportWall](src/desktop/game/radical501_257.frag#L942), [transportZone](src/desktop/game/radical501_257.frag#L926)
- [travel](src/desktop/game/radical501_257.frag#L1021), [trayY](src/desktop/game/radical501_257.frag#L2823), [trim](src/desktop/game/radical501_257.frag#L1241), [tubWhite209](src/desktop/game/radical501_257.frag#L2423), [tvColor](src/desktop/game/radical501_257.frag#L26), [twill](src/desktop/game/radical501_257.frag#L1983), [u](src/desktop/game/radical501_257.frag#L1172), [up](src/desktop/game/radical501_257.frag#L1775), [upperRoof](src/desktop/game/radical501_257.frag#L2507), [upperWall](src/desktop/game/radical501_257.frag#L2510)
- [upper](src/desktop/game/radical501_257.frag#L729), [upright](src/desktop/game/radical501_257.frag#L1530), [uvArt](src/desktop/game/radical501_257.frag#L518), [uvCold](src/desktop/game/radical501_257.frag#L1233), [ux](src/desktop/game/radical501_257.frag#L1442), [v](src/desktop/game/radical501_257.frag#L845), [valley](src/desktop/game/radical501_257.frag#L2107), [valueOf](src/desktop/game/radical501_257.frag#L311), [vein](src/desktop/game/radical501_257.frag#L2302), [verticalPlaster](src/desktop/game/radical501_257.frag#L2521)
- [vertical](src/desktop/game/radical501_257.frag#L182), [viewSpec](src/desktop/game/radical501_257.frag#L3460), [view](src/desktop/game/radical501_257.frag#L1322), [visibleLine](src/desktop/game/radical501_257.frag#L1829), [visibleNeck](src/desktop/game/radical501_257.frag#L1847), [w0](src/desktop/game/radical501_257.frag#L420), [w12](src/desktop/game/radical501_257.frag#L530), [w1](src/desktop/game/radical501_257.frag#L423), [w2](src/desktop/game/radical501_257.frag#L424), [w3](src/desktop/game/radical501_257.frag#L425)
- [w](src/desktop/game/radical501_257.frag#L1175), [wallDist](src/desktop/game/radical501_257.frag#L727), [wallDistance](src/desktop/game/radical501_257.frag#L3379), [wallEdge](src/desktop/game/radical501_257.frag#L2872), [wallMask](src/desktop/game/radical501_257.frag#L1795), [wallPlane](src/desktop/game/radical501_257.frag#L2509), [wallTone](src/desktop/game/radical501_257.frag#L3192), [wallTrimMask](src/desktop/game/radical501_257.frag#L2656), [wallWeight](src/desktop/game/radical501_257.frag#L993), [wallY](src/desktop/game/radical501_257.frag#L2192)
- [wall](src/desktop/game/radical501_257.frag#L856), [wardrobeLocalZ](src/desktop/game/radical501_257.frag#L2778), [wardrobeRightBay](src/desktop/game/radical501_257.frag#L2775), [warmSet2](src/desktop/game/radical501_257.frag#L3075), [warm](src/desktop/game/radical501_257.frag#L716), [warp](src/desktop/game/radical501_257.frag#L2182), [wash](src/desktop/game/radical501_257.frag#L2906), [water](src/desktop/game/radical501_257.frag#L603), [wave](src/desktop/game/radical501_257.frag#L887), [waves49](src/desktop/game/radical501_257.frag#L2172)
- [weave](src/desktop/game/radical501_257.frag#L1982), [weight](src/desktop/game/radical501_257.frag#L2959), [weights](src/desktop/game/radical501_257.frag#L2316), [westBedroomPlaster172](src/desktop/game/radical501_257.frag#L3476), [wetAlpha](src/desktop/game/radical501_257.frag#L1813), [wetRayFraction106](src/desktop/game/radical501_257.frag#L164), [wetRgb](src/desktop/game/radical501_257.frag#L1815), [wet](src/desktop/game/radical501_257.frag#L1783), [wetted](src/desktop/game/radical501_257.frag#L1798), [width](src/desktop/game/radical501_257.frag#L631)
- [windowBlock](src/desktop/game/radical501_257.frag#L2579), [windowGlare](src/desktop/game/radical501_257.frag#L1627), [windowImage](src/desktop/game/radical501_257.frag#L470), [windowLight](src/desktop/game/radical501_257.frag#L1320), [wisps](src/desktop/game/radical501_257.frag#L2003), [wood](src/desktop/game/radical501_257.frag#L2040), [woven](src/desktop/game/radical501_257.frag#L2025), [wrapScale](src/desktop/game/radical501_257.frag#L1444), [wrap](src/desktop/game/radical501_257.frag#L2747), [wrinkles](src/desktop/game/radical501_257.frag#L1156)
- [writeEdge](src/desktop/game/radical501_257.frag#L1198), [wtail](src/desktop/game/radical501_257.frag#L426), [wx](src/desktop/game/radical501_257.frag#L343), [wy](src/desktop/game/radical501_257.frag#L344), [x2](src/desktop/game/radical501_257.frag#L1146), [x](src/desktop/game/radical501_257.frag#L74), [xy](src/desktop/game/radical501_257.frag#L1236), [y](src/desktop/game/radical501_257.frag#L149), [yarn](src/desktop/game/radical501_257.frag#L2329), [yface](src/desktop/game/radical501_257.frag#L1024)
- [yy](src/desktop/game/radical501_257.frag#L75), [z0](src/desktop/game/radical501_257.frag#L2780), [zScale](src/desktop/game/radical501_257.frag#L386), [z](src/desktop/game/radical501_257.frag#L345), [zenith](src/desktop/game/radical501_257.frag#L2280)

</details>

<details>
<summary>src/desktop/game/radical501_257.vert</summary>

**New name**

- [a](src/desktop/game/radical501_257.vert#L202), [aa](src/desktop/game/radical501_257.vert#L592), [across](src/desktop/game/radical501_257.vert#L101), [activeZone](src/desktop/game/radical501_257.vert#L2479), [actualReach](src/desktop/game/radical501_257.vert#L854), [age](src/desktop/game/radical501_257.vert#L846), [agent](src/desktop/game/radical501_257.vert#L2264), [agitation](src/desktop/game/radical501_257.vert#L2523), [aim](src/desktop/game/radical501_257.vert#L2229), [air](src/desktop/game/radical501_257.vert#L501)
- [along](src/desktop/game/radical501_257.vert#L2243), [amount](src/desktop/game/radical501_257.vert#L801), [amplitude](src/desktop/game/radical501_257.vert#L442), [angle](src/desktop/game/radical501_257.vert#L134), [aperture](src/desktop/game/radical501_257.vert#L495), [arc](src/desktop/game/radical501_257.vert#L208), [arch](src/desktop/game/radical501_257.vert#L2442), [artFront](src/desktop/game/radical501_257.vert#L1309), [artTag](src/desktop/game/radical501_257.vert#L1308), [artTop](src/desktop/game/radical501_257.vert#L1310)
- [assisting](src/desktop/game/radical501_257.vert#L2148), [at](src/desktop/game/radical501_257.vert#L1101), [author](src/desktop/game/radical501_257.vert#L1333), [b](src/desktop/game/radical501_257.vert#L253), [back](src/desktop/game/radical501_257.vert#L2268), [bag](src/desktop/game/radical501_257.vert#L2659), [baseV](src/desktop/game/radical501_257.vert#L1329), [baseWorldY](src/desktop/game/radical501_257.vert#L1651), [base](src/desktop/game/radical501_257.vert#L512), [bathFixture192Widths](src/desktop/game/radical501_257.vert#L269)
- [bathHandSpot49](src/desktop/game/radical501_257.vert#L281), [bathRing49](src/desktop/game/radical501_257.vert#L287), [bathShower202Dry](src/desktop/game/radical501_257.vert#L346), [bathShower202Footprint](src/desktop/game/radical501_257.vert#L280), [bathShower202Landing](src/desktop/game/radical501_257.vert#L362), [bath](src/desktop/game/radical501_257.vert#L2478), [beam](src/desktop/game/radical501_257.vert#L731), [bedroomCurtainBreeze](src/desktop/game/radical501_257.vert#L490), [bedroomCurtainPanel](src/desktop/game/radical501_257.vert#L511), [bedroomCurtainTangent](src/desktop/game/radical501_257.vert#L526)
- [bendArm](src/desktop/game/radical501_257.vert#L2677), [bend](src/desktop/game/radical501_257.vert#L120), [binding](src/desktop/game/radical501_257.vert#L140), [blade](src/desktop/game/radical501_257.vert#L757), [blend](src/desktop/game/radical501_257.vert#L1796), [board](src/desktop/game/radical501_257.vert#L1737), [bodyDepth](src/desktop/game/radical501_257.vert#L395), [bottom](src/desktop/game/radical501_257.vert#L382), [bounce](src/desktop/game/radical501_257.vert#L1405), [boundary](src/desktop/game/radical501_257.vert#L2446)
- [bow](src/desktop/game/radical501_257.vert#L203), [brace](src/desktop/game/radical501_257.vert#L2622), [branch](src/desktop/game/radical501_257.vert#L1206), [breeze](src/desktop/game/radical501_257.vert#L520), [brew](src/desktop/game/radical501_257.vert#L2047), [budget](src/desktop/game/radical501_257.vert#L515), [buoyant](src/desktop/game/radical501_257.vert#L1356), [c](src/desktop/game/radical501_257.vert#L121), [canScale](src/desktop/game/radical501_257.vert#L1690), [can](src/desktop/game/radical501_257.vert#L1506)
- [canonical](src/desktop/game/radical501_257.vert#L1627), [cap](src/desktop/game/radical501_257.vert#L1606), [carried](src/desktop/game/radical501_257.vert#L1259), [carryingBreakfast](src/desktop/game/radical501_257.vert#L1740), [carryingSoup](src/desktop/game/radical501_257.vert#L1739), [carrying](src/desktop/game/radical501_257.vert#L2093), [catchWater](src/desktop/game/radical501_257.vert#L1184), [center](src/desktop/game/radical501_257.vert#L709), [centre](src/desktop/game/radical501_257.vert#L754), [chestFold](src/desktop/game/radical501_257.vert#L176)
- [chest](src/desktop/game/radical501_257.vert#L102), [clock](src/desktop/game/radical501_257.vert#L845), [close](src/desktop/game/radical501_257.vert#L1616), [closeup](src/desktop/game/radical501_257.vert#L2210), [closure](src/desktop/game/radical501_257.vert#L952), [clothNormal](src/desktop/game/radical501_257.vert#L2430), [clothWave222](src/desktop/game/radical501_257.vert#L1137), [cloth](src/desktop/game/radical501_257.vert#L2427), [contact](src/desktop/game/radical501_257.vert#L2082), [corner](src/desktop/game/radical501_257.vert#L857)
- [crease](src/desktop/game/radical501_257.vert#L206), [crest](src/desktop/game/radical501_257.vert#L1330), [crown](src/desktop/game/radical501_257.vert#L441), [crushSlot](src/desktop/game/radical501_257.vert#L1622), [crush](src/desktop/game/radical501_257.vert#L1624), [crushed](src/desktop/game/radical501_257.vert#L1623), [cup](src/desktop/game/radical501_257.vert#L1808), [curl](src/desktop/game/radical501_257.vert#L2188), [current](src/desktop/game/radical501_257.vert#L430), [curtainHem85](src/desktop/game/radical501_257.vert#L458)
- [curtainLegacyPanel](src/desktop/game/radical501_257.vert#L375), [curtainLegacyTangent](src/desktop/game/radical501_257.vert#L419), [curtainPanel](src/desktop/game/radical501_257.vert#L391), [curtainRailFollow](src/desktop/game/radical501_257.vert#L475), [curtainSpan](src/desktop/game/radical501_257.vert#L371), [curtainTangent](src/desktop/game/radical501_257.vert#L424), [curve](src/desktop/game/radical501_257.vert#L1041), [cutoff](src/desktop/game/radical501_257.vert#L1655), [cuts](src/desktop/game/radical501_257.vert#L2083), [cx](src/desktop/game/radical501_257.vert#L1121)
- [cy](src/desktop/game/radical501_257.vert#L784), [d](src/desktop/game/radical501_257.vert#L232), [deep](src/desktop/game/radical501_257.vert#L1639), [delay](src/desktop/game/radical501_257.vert#L2582), [delta](src/desktop/game/radical501_257.vert#L710), [depth](src/desktop/game/radical501_257.vert#L322), [dest](src/desktop/game/radical501_257.vert#L1799), [diff](src/desktop/game/radical501_257.vert#L1249), [digit](src/desktop/game/radical501_257.vert#L1374), [dir](src/desktop/game/radical501_257.vert#L1646)
- [distance](src/desktop/game/radical501_257.vert#L494), [doneness](src/desktop/game/radical501_257.vert#L2030), [down](src/desktop/game/radical501_257.vert#L2325), [drapedPoint](src/desktop/game/radical501_257.vert#L264), [draped](src/desktop/game/radical501_257.vert#L2423), [draw](src/desktop/game/radical501_257.vert#L1354), [drawer](src/desktop/game/radical501_257.vert#L793), [drift](src/desktop/game/radical501_257.vert#L1362), [drop](src/desktop/game/radical501_257.vert#L1016), [dropping](src/desktop/game/radical501_257.vert#L1438)
- [dry](src/desktop/game/radical501_257.vert#L363), [du](src/desktop/game/radical501_257.vert#L2425), [dv](src/desktop/game/radical501_257.vert#L2426), [dx](src/desktop/game/radical501_257.vert#L906), [e](src/desktop/game/radical501_257.vert#L289), [edge222](src/desktop/game/radical501_257.vert#L1136), [edgeDepth](src/desktop/game/radical501_257.vert#L398), [edge](src/desktop/game/radical501_257.vert#L446), [effort](src/desktop/game/radical501_257.vert#L2577), [emission](src/desktop/game/radical501_257.vert#L1348)
- [envelope](src/desktop/game/radical501_257.vert#L883), [exposed49](src/desktop/game/radical501_257.vert#L1244), [extent](src/desktop/game/radical501_257.vert#L1334), [f](src/desktop/game/radical501_257.vert#L255), [fabricLayer](src/desktop/game/radical501_257.vert#L892), [face](src/desktop/game/radical501_257.vert#L460), [facing](src/desktop/game/radical501_257.vert#L412), [fade](src/desktop/game/radical501_257.vert#L314), [fallTo](src/desktop/game/radical501_257.vert#L867), [fall](src/desktop/game/radical501_257.vert#L257)
- [farEdge](src/desktop/game/radical501_257.vert#L2021), [fill](src/desktop/game/radical501_257.vert#L1544), [filled](src/desktop/game/radical501_257.vert#L1396), [fingertips](src/desktop/game/radical501_257.vert#L2161), [first](src/desktop/game/radical501_257.vert#L1816), [flags](src/desktop/game/radical501_257.vert#L1835), [flatHand](src/desktop/game/radical501_257.vert#L2625), [flip](src/desktop/game/radical501_257.vert#L2014), [floorY](src/desktop/game/radical501_257.vert#L851), [flow203](src/desktop/game/radical501_257.vert#L2506)
- [flow](src/desktop/game/radical501_257.vert#L1183), [flutter](src/desktop/game/radical501_257.vert#L500), [foamEdge](src/desktop/game/radical501_257.vert#L2520), [fold](src/desktop/game/radical501_257.vert#L405), [folded](src/desktop/game/radical501_257.vert#L223), [folds](src/desktop/game/radical501_257.vert#L104), [follow](src/desktop/game/radical501_257.vert#L219), [foodArtStockUv](src/desktop/game/radical501_257.vert#L654), [footprint](src/desktop/game/radical501_257.vert#L2503), [frac](src/desktop/game/radical501_257.vert#L1630)
- [fresh49](src/desktop/game/radical501_257.vert#L1246), [from](src/desktop/game/radical501_257.vert#L958), [front](src/desktop/game/radical501_257.vert#L212), [fruitCode](src/desktop/game/radical501_257.vert#L1459), [full](src/desktop/game/radical501_257.vert#L704), [fullness](src/desktop/game/radical501_257.vert#L377), [g](src/desktop/game/radical501_257.vert#L1243), [gate](src/desktop/game/radical501_257.vert#L717), [gathering](src/desktop/game/radical501_257.vert#L2467), [gesture](src/desktop/game/radical501_257.vert#L2145)
- [grip](src/desktop/game/radical501_257.vert#L1788), [guard](src/desktop/game/radical501_257.vert#L233), [guestThrow](src/desktop/game/radical501_257.vert#L245), [guest](src/desktop/game/radical501_257.vert#L676), [h](src/desktop/game/radical501_257.vert#L315), [halfBoard](src/desktop/game/radical501_257.vert#L2543), [hallCurtainPanel](src/desktop/game/radical501_257.vert#L429), [hallCurtainTangent](src/desktop/game/radical501_257.vert#L468), [hallPhysicsPanel](src/desktop/game/radical501_257.vert#L531), [hallPhysicsTangent](src/desktop/game/radical501_257.vert#L537)
- [handLanding](src/desktop/game/radical501_257.vert#L827), [handRing](src/desktop/game/radical501_257.vert#L830), [handShower](src/desktop/game/radical501_257.vert#L823), [hand](src/desktop/game/radical501_257.vert#L302), [hardware](src/desktop/game/radical501_257.vert#L955), [head205](src/desktop/game/radical501_257.vert#L824), [heading](src/desktop/game/radical501_257.vert#L433), [height](src/desktop/game/radical501_257.vert#L463), [held](src/desktop/game/radical501_257.vert#L1539), [hem49](src/desktop/game/radical501_257.vert#L1245)
- [hemFall](src/desktop/game/radical501_257.vert#L397), [hem](src/desktop/game/radical501_257.vert#L106), [hi](src/desktop/game/radical501_257.vert#L1654), [high](src/desktop/game/radical501_257.vert#L1617), [hinge](src/desktop/game/radical501_257.vert#L698), [hips](src/desktop/game/radical501_257.vert#L132), [hit](src/desktop/game/radical501_257.vert#L298), [hn](src/desktop/game/radical501_257.vert#L975), [hold](src/desktop/game/radical501_257.vert#L2640), [hollow](src/desktop/game/radical501_257.vert#L161)
- [home](src/desktop/game/radical501_257.vert#L848), [hood](src/desktop/game/radical501_257.vert#L199), [hoseBend205](src/desktop/game/radical501_257.vert#L338), [hoseCubic205](src/desktop/game/radical501_257.vert#L330), [hoseRest205](src/desktop/game/radical501_257.vert#L333), [hoseRotate205](src/desktop/game/radical501_257.vert#L342), [hub](src/desktop/game/radical501_257.vert#L2383), [i](src/desktop/game/radical501_257.vert#L241), [id](src/desktop/game/radical501_257.vert#L1191), [impact](src/desktop/game/radical501_257.vert#L840)
- [inAir](src/desktop/game/radical501_257.vert#L853), [inHand](src/desktop/game/radical501_257.vert#L1783), [inMix](src/desktop/game/radical501_257.vert#L1416), [inPot](src/desktop/game/radical501_257.vert#L2094), [inSupport](src/desktop/game/radical501_257.vert#L1784), [indexFinger](src/desktop/game/radical501_257.vert#L2169), [index](src/desktop/game/radical501_257.vert#L835), [inlet](src/desktop/game/radical501_257.vert#L1353), [inner](src/desktop/game/radical501_257.vert#L1574), [instep](src/desktop/game/radical501_257.vert#L145)
- [intake](src/desktop/game/radical501_257.vert#L1364), [into](src/desktop/game/radical501_257.vert#L1561), [item](src/desktop/game/radical501_257.vert#L2080), [j](src/desktop/game/radical501_257.vert#L1981), [jet](src/desktop/game/radical501_257.vert#L283), [job](src/desktop/game/radical501_257.vert#L1937), [joint](src/desktop/game/radical501_257.vert#L2197), [k](src/desktop/game/radical501_257.vert#L152), [kettleOrigin](src/desktop/game/radical501_257.vert#L1747), [kettleSite](src/desktop/game/radical501_257.vert#L1748)
- [kettleTilt](src/desktop/game/radical501_257.vert#L1764), [kettleYaw](src/desktop/game/radical501_257.vert#L1763), [knee](src/desktop/game/radical501_257.vert#L159), [knees](src/desktop/game/radical501_257.vert#L103), [knife](src/desktop/game/radical501_257.vert#L2070), [label](src/desktop/game/radical501_257.vert#L1372), [lag](src/desktop/game/radical501_257.vert#L137), [lane](src/desktop/game/radical501_257.vert#L1331), [lap](src/desktop/game/radical501_257.vert#L409), [lateral](src/desktop/game/radical501_257.vert#L1652)
- [launch](src/desktop/game/radical501_257.vert#L850), [lead](src/desktop/game/radical501_257.vert#L384), [leading](src/desktop/game/radical501_257.vert#L408), [len](src/desktop/game/radical501_257.vert#L1645), [level](src/desktop/game/radical501_257.vert#L713), [lever](src/desktop/game/radical501_257.vert#L477), [lid](src/desktop/game/radical501_257.vert#L695), [liftBreakfast](src/desktop/game/radical501_257.vert#L2003), [liftFront](src/desktop/game/radical501_257.vert#L225), [lift](src/desktop/game/radical501_257.vert#L200)
- [link](src/desktop/game/radical501_257.vert#L2259), [lip](src/desktop/game/radical501_257.vert#L1558), [liquid105Count](src/desktop/game/radical501_257.vert#L575), [liquid105Place](src/desktop/game/radical501_257.vert#L608), [liquid105RowZ](src/desktop/game/radical501_257.vert#L580), [liquid105Row](src/desktop/game/radical501_257.vert#L576), [liquid105Shape](src/desktop/game/radical501_257.vert#L584), [liquidCurve103](src/desktop/game/radical501_257.vert#L552), [liquidRadius103](src/desktop/game/radical501_257.vert#L559), [lo](src/desktop/game/radical501_257.vert#L348)
- [load](src/desktop/game/radical501_257.vert#L1065), [localRipple](src/desktop/game/radical501_257.vert#L2524), [localUp](src/desktop/game/radical501_257.vert#L1635), [localY](src/desktop/game/radical501_257.vert#L729), [local](src/desktop/game/radical501_257.vert#L1433), [locality](src/desktop/game/radical501_257.vert#L496), [lodTagged](src/desktop/game/radical501_257.vert#L1615), [loft](src/desktop/game/radical501_257.vert#L2522), [loose](src/desktop/game/radical501_257.vert#L204), [low](src/desktop/game/radical501_257.vert#L2595)
- [lower](src/desktop/game/radical501_257.vert#L2593), [m](src/desktop/game/radical501_257.vert#L254), [main](src/desktop/game/radical501_257.vert#L664), [matching](src/desktop/game/radical501_257.vert#L2043), [midRail](src/desktop/game/radical501_257.vert#L1869), [mid](src/desktop/game/radical501_257.vert#L1673), [middle](src/desktop/game/radical501_257.vert#L712), [mixed](src/desktop/game/radical501_257.vert#L1462), [modeDial](src/desktop/game/radical501_257.vert#L800), [monster](src/desktop/game/radical501_257.vert#L1614)
- [motionCode](src/desktop/game/radical501_257.vert#L1942), [motion](src/desktop/game/radical501_257.vert#L1943), [mouth](src/desktop/game/radical501_257.vert#L1821), [movingPart](src/desktop/game/radical501_257.vert#L1621), [movingVessel](src/desktop/game/radical501_257.vert#L1397), [moving](src/desktop/game/radical501_257.vert#L1099), [n](src/desktop/game/radical501_257.vert#L2630), [narrow](src/desktop/game/radical501_257.vert#L2063), [neck](src/desktop/game/radical501_257.vert#L901), [nose](src/desktop/game/radical501_257.vert#L1559)
- [nozzle205](src/desktop/game/radical501_257.vert#L871), [nozzleTravel](src/desktop/game/radical501_257.vert#L826), [nozzle](src/desktop/game/radical501_257.vert#L282), [o](src/desktop/game/radical501_257.vert#L605), [occupied](src/desktop/game/radical501_257.vert#L2562), [off](src/desktop/game/radical501_257.vert#L993), [offset](src/desktop/game/radical501_257.vert#L1589), [opacity](src/desktop/game/radical501_257.vert#L1195), [open](src/desktop/game/radical501_257.vert#L2162), [opened](src/desktop/game/radical501_257.vert#L1266)
- [openingZ](src/desktop/game/radical501_257.vert#L493), [opening](src/desktop/game/radical501_257.vert#L2174), [origin](src/desktop/game/radical501_257.vert#L2267), [outer](src/desktop/game/radical501_257.vert#L2186), [outward](src/desktop/game/radical501_257.vert#L2429), [over](src/desktop/game/radical501_257.vert#L201), [p](src/desktop/game/radical501_257.vert#L141), [packetHeld](src/desktop/game/radical501_257.vert#L778), [pairSin](src/desktop/game/radical501_257.vert#L438), [pair](src/desktop/game/radical501_257.vert#L400)
- [paired](src/desktop/game/radical501_257.vert#L380), [palmOffset](src/desktop/game/radical501_257.vert#L169), [palm](src/desktop/game/radical501_257.vert#L2160), [pan](src/desktop/game/radical501_257.vert#L1850), [part](src/desktop/game/radical501_257.vert#L665), [pass](src/desktop/game/radical501_257.vert#L1012), [peel](src/desktop/game/radical501_257.vert#L2020), [phase](src/desktop/game/radical501_257.vert#L402), [phi](src/desktop/game/radical501_257.vert#L837), [piece](src/desktop/game/radical501_257.vert#L2547)
- [pin](src/desktop/game/radical501_257.vert#L1412), [pivot](src/desktop/game/radical501_257.vert#L770), [placed](src/desktop/game/radical501_257.vert#L1812), [plant](src/desktop/game/radical501_257.vert#L2599), [plate](src/desktop/game/radical501_257.vert#L1947), [plated](src/desktop/game/radical501_257.vert#L1998), [plumb](src/desktop/game/radical501_257.vert#L450), [pose](src/desktop/game/radical501_257.vert#L1393), [pourTea](src/desktop/game/radical501_257.vert#L1950), [pouring](src/desktop/game/radical501_257.vert#L2491)
- [power](src/desktop/game/radical501_257.vert#L303), [pp](src/desktop/game/radical501_257.vert#L655), [prepPizza](src/desktop/game/radical501_257.vert#L1883), [prep](src/desktop/game/radical501_257.vert#L1489), [press](src/desktop/game/radical501_257.vert#L184), [pressed](src/desktop/game/radical501_257.vert#L2397), [pressure](src/desktop/game/radical501_257.vert#L205), [produce](src/desktop/game/radical501_257.vert#L2092), [profile](src/desktop/game/radical501_257.vert#L146), [pry](src/desktop/game/radical501_257.vert#L1699)
- [pullUp](src/desktop/game/radical501_257.vert#L899), [pull](src/desktop/game/radical501_257.vert#L677), [pulse](src/desktop/game/radical501_257.vert#L1508), [push](src/desktop/game/radical501_257.vert#L502), [q](src/desktop/game/radical501_257.vert#L196), [quiltHeight](src/desktop/game/radical501_257.vert#L99), [r](src/desktop/game/radical501_257.vert#L288), [ra](src/desktop/game/radical501_257.vert#L816), [rack](src/desktop/game/radical501_257.vert#L1258), [rad](src/desktop/game/radical501_257.vert#L1800)
- [radial](src/desktop/game/radical501_257.vert#L135), [radius](src/desktop/game/radical501_257.vert#L230), [rail](src/desktop/game/radical501_257.vert#L1005), [rails](src/desktop/game/radical501_257.vert#L1881), [raised](src/desktop/game/radical501_257.vert#L226), [ray](src/desktop/game/radical501_257.vert#L1911), [rb](src/desktop/game/radical501_257.vert#L817), [reach](src/desktop/game/radical501_257.vert#L284), [reaching](src/desktop/game/radical501_257.vert#L2144), [recipe](src/desktop/game/radical501_257.vert#L1485)
- [recoil](src/desktop/game/radical501_257.vert#L1213), [redistribution](src/desktop/game/radical501_257.vert#L449), [release](src/desktop/game/radical501_257.vert#L1404), [remaining](src/desktop/game/radical501_257.vert#L1095), [rest](src/desktop/game/radical501_257.vert#L2226), [rho](src/desktop/game/radical501_257.vert#L613), [ribbon](src/desktop/game/radical501_257.vert#L1335), [rig](src/desktop/game/radical501_257.vert#L2687), [right](src/desktop/game/radical501_257.vert#L2269), [rim](src/desktop/game/radical501_257.vert#L209)
- [ringU](src/desktop/game/radical501_257.vert#L964), [ring](src/desktop/game/radical501_257.vert#L231), [ripple](src/desktop/game/radical501_257.vert#L249), [rise](src/desktop/game/radical501_257.vert#L175), [rock](src/desktop/game/radical501_257.vert#L1985), [role](src/desktop/game/radical501_257.vert#L1265), [roll](src/desktop/game/radical501_257.vert#L444), [rot](src/desktop/game/radical501_257.vert#L781), [row](src/desktop/game/radical501_257.vert#L2363), [rr](src/desktop/game/radical501_257.vert#L321)
- [rs](src/desktop/game/radical501_257.vert#L1515), [rz](src/desktop/game/radical501_257.vert#L1287), [s](src/desktop/game/radical501_257.vert#L331), [safePush](src/desktop/game/radical501_257.vert#L506), [safeUp](src/desktop/game/radical501_257.vert#L1640), [sag](src/desktop/game/radical501_257.vert#L451), [scale](src/desktop/game/radical501_257.vert#L1156), [screw](src/desktop/game/radical501_257.vert#L1289), [scrubTravel](src/desktop/game/radical501_257.vert#L1944), [scrub](src/desktop/game/radical501_257.vert#L1941)
- [seatMicrowaveBowl](src/desktop/game/radical501_257.vert#L543), [seat](src/desktop/game/radical501_257.vert#L1066), [second](src/desktop/game/radical501_257.vert#L1373), [sectionPoint](src/desktop/game/radical501_257.vert#L240), [section](src/desktop/game/radical501_257.vert#L2081), [seed](src/desktop/game/radical501_257.vert#L843), [segment](src/desktop/game/radical501_257.vert#L1375), [served](src/desktop/game/radical501_257.vert#L1738), [set](src/desktop/game/radical501_257.vert#L1281), [settle](src/desktop/game/radical501_257.vert#L1089)
- [shape](src/desktop/game/radical501_257.vert#L1120), [shaped](src/desktop/game/radical501_257.vert#L1647), [shawl](src/desktop/game/radical501_257.vert#L193), [shift](src/desktop/game/radical501_257.vert#L480), [shin](src/desktop/game/radical501_257.vert#L165), [show](src/desktop/game/radical501_257.vert#L1487), [shown](src/desktop/game/radical501_257.vert#L1378), [sideLag](src/desktop/game/radical501_257.vert#L407), [sideScrub](src/desktop/game/radical501_257.vert#L1945), [side](src/desktop/game/radical501_257.vert#L951)
- [sides](src/desktop/game/radical501_257.vert#L136), [sinkBits](src/desktop/game/radical501_257.vert#L1936), [sink](src/desktop/game/radical501_257.vert#L1425), [site](src/desktop/game/radical501_257.vert#L1538), [skip](src/desktop/game/radical501_257.vert#L681), [slack](src/desktop/game/radical501_257.vert#L406), [sliced](src/desktop/game/radical501_257.vert#L1741), [slide](src/desktop/game/radical501_257.vert#L1087), [slip](src/desktop/game/radical501_257.vert#L925), [slope](src/desktop/game/radical501_257.vert#L907)
- [slot](src/desktop/game/radical501_257.vert#L923), [slow](src/desktop/game/radical501_257.vert#L499), [soaked49](src/desktop/game/radical501_257.vert#L1247), [soaking](src/desktop/game/radical501_257.vert#L2575), [softFan222](src/desktop/game/radical501_257.vert#L1138), [source](src/desktop/game/radical501_257.vert#L1638), [space](src/desktop/game/radical501_257.vert#L505), [spatula](src/desktop/game/radical501_257.vert#L753), [speed](src/desktop/game/radical501_257.vert#L844), [spin](src/desktop/game/radical501_257.vert#L700)
- [spread](src/desktop/game/radical501_257.vert#L198), [squeeze](src/desktop/game/radical501_257.vert#L1718), [srcLen](src/desktop/game/radical501_257.vert#L612), [src](src/desktop/game/radical501_257.vert#L776), [stack](src/desktop/game/radical501_257.vert#L431), [start](src/desktop/game/radical501_257.vert#L872), [state](src/desktop/game/radical501_257.vert#L1484), [station](src/desktop/game/radical501_257.vert#L714), [status](src/desktop/game/radical501_257.vert#L1094), [steep](src/desktop/game/radical501_257.vert#L2044)
- [stepT](src/desktop/game/radical501_257.vert#L1395), [stepUV](src/desktop/game/radical501_257.vert#L2424), [stir](src/desktop/game/radical501_257.vert#L1849), [stockFluid](src/desktop/game/radical501_257.vert#L1605), [stream205](src/desktop/game/radical501_257.vert#L825), [strength](src/desktop/game/radical501_257.vert#L972), [surface](src/desktop/game/radical501_257.vert#L1964), [swing](src/desktop/game/radical501_257.vert#L1078), [t](src/desktop/game/radical501_257.vert#L148), [tag](src/desktop/game/radical501_257.vert#L1370)
- [tang](src/desktop/game/radical501_257.vert#L2454), [tangent](src/desktop/game/radical501_257.vert#L2366), [tap108](src/desktop/game/radical501_257.vert#L1746), [tapScrub](src/desktop/game/radical501_257.vert#L1946), [tape](src/desktop/game/radical501_257.vert#L445), [taper](src/desktop/game/radical501_257.vert#L1674), [target](src/desktop/game/radical501_257.vert#L1547), [teaMove](src/desktop/game/radical501_257.vert#L1745), [th](src/desktop/game/radical501_257.vert#L2413), [theta](src/desktop/game/radical501_257.vert#L615)
- [thigh](src/desktop/game/radical501_257.vert#L2586), [thin](src/desktop/game/radical501_257.vert#L461), [throwSpan](src/desktop/game/radical501_257.vert#L124), [thumb](src/desktop/game/radical501_257.vert#L2149), [tilt](src/desktop/game/radical501_257.vert#L1912), [tip](src/desktop/game/radical501_257.vert#L2019), [tk](src/desktop/game/radical501_257.vert#L774), [toEye](src/desktop/game/radical501_257.vert#L855), [toe](src/desktop/game/radical501_257.vert#L1957), [tool115](src/desktop/game/radical501_257.vert#L750)
- [tool](src/desktop/game/radical501_257.vert#L1392), [top](src/desktop/game/radical501_257.vert#L381), [toyGrip](src/desktop/game/radical501_257.vert#L2151), [toy](src/desktop/game/radical501_257.vert#L2531), [trailing](src/desktop/game/radical501_257.vert#L2581), [travel](src/desktop/game/radical501_257.vert#L491), [trayPacked](src/desktop/game/radical501_257.vert#L792), [tray](src/desktop/game/radical501_257.vert#L1880), [trimNormal](src/desktop/game/radical501_257.vert#L2458), [trim](src/desktop/game/radical501_257.vert#L2455)
- [tubWave](src/desktop/game/radical501_257.vert#L292), [tuck](src/desktop/game/radical501_257.vert#L170), [turn108](src/desktop/game/radical501_257.vert#L1749), [turn](src/desktop/game/radical501_257.vert#L769), [twist](src/desktop/game/radical501_257.vert#L1290), [uAxis](src/desktop/game/radical501_257.vert#L983), [u](src/desktop/game/radical501_257.vert#L131), [up](src/desktop/game/radical501_257.vert#L1088), [used](src/desktop/game/radical501_257.vert#L1267), [vAxis](src/desktop/game/radical501_257.vert#L984)
- [v](src/desktop/game/radical501_257.vert#L313), [value](src/desktop/game/radical501_257.vert#L1377), [variation](src/desktop/game/radical501_257.vert#L1486), [vertical](src/desktop/game/radical501_257.vert#L453), [visible](src/desktop/game/radical501_257.vert#L2095), [vol](src/desktop/game/radical501_257.vert#L1550), [vortex](src/desktop/game/radical501_257.vert#L1424), [w](src/desktop/game/radical501_257.vert#L272), [waterCatch](src/desktop/game/radical501_257.vert#L1956), [water](src/desktop/game/radical501_257.vert#L1824)
- [waterfall](src/desktop/game/radical501_257.vert#L1958), [waveFade](src/desktop/game/radical501_257.vert#L2517), [wave](src/desktop/game/radical501_257.vert#L296), [weight](src/desktop/game/radical501_257.vert#L404), [weighted](src/desktop/game/radical501_257.vert#L452), [wide](src/desktop/game/radical501_257.vert#L2064), [width](src/desktop/game/radical501_257.vert#L2499), [wood](src/desktop/game/radical501_257.vert#L756), [wrapThrow](src/desktop/game/radical501_257.vert#L129), [wrist](src/desktop/game/radical501_257.vert#L2612)
- [x](src/desktop/game/radical501_257.vert#L100), [y0](src/desktop/game/radical501_257.vert#L611), [y](src/desktop/game/radical501_257.vert#L350), [yaw](src/desktop/game/radical501_257.vert#L548), [yogurtFlow](src/desktop/game/radical501_257.vert#L1951), [yogurt](src/desktop/game/radical501_257.vert#L1952), [z](src/desktop/game/radical501_257.vert#L519)

</details>

<details>
<summary>src/desktop/game/recipe_hud.rs</summary>

**New name**

- [BookIngredient](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L94), [Hud](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L31), [Recipe](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L13), [Section](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L950), [Status](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L80), [atlas\_uv](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L984), [backward](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L843), [book\_choices](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L203), [book\_in\_stock](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L199), [book\_ingredients](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L114)
- [cancel\_locate112](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L57), [carried\_recipe\_destination123](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L523), [clean](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L844), [cookbook\_action](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1033), [cookbook\_aim119](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1366), [cookbook\_camera119](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1411), [cookbook\_commit](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1060), [cookbook\_heading170](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L874), [cookbook\_key119](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1372), [cookbook\_paint](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1074)
- [cookbook\_typeset170](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L838), [describe\_book123](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L191), [describe](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L209), [dish\_art](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L989), [fit\_text](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L377), [folio\_qa\_mode110](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L667), [for\_index](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L957), [forward](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L839), [hit](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1028), [ids](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L953)
- [ingredient\_goal112](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L502), [ingredient\_site115](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L168), [kitchen\_bounds](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L76), [missing](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L103), [name](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L19), [number](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L847), [open\_recipe\_book119](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L442), [open](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L67), [paper\_grain](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L910), [pickup\_locate112](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L58)
- [progress](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L90), [protects\_russian\_words\_and\_units\_without\_splitting\_names](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L899), [qa\_camera](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L679), [qa](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L689), [recipe\_caption](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L969), [recipe\_destination112](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L535), [recipe\_hud\_context](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L436), [recipe\_hud\_input](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L448), [recipe\_hud\_view](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L571), [recipe\_pin\_visible110](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L497)
- [screenshot](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L621), [select](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L49), [set\_section](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L66), [shortage](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L102), [status](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L87), [tally](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L104), [text](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L10), [token](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L385), [unit](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L851), [verify\_controls252](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1444)
- [verify\_cookbook119](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L1389), [words](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/recipe_hud.rs#L958)

</details>

<details>
<summary>src/desktop/game/reload.rs</summary>

**Edited region**

- [Snapshot](src/desktop/game/reload.rs#L16), [load](src/desktop/game/reload.rs#L116), [poll](src/desktop/game/reload.rs#L292), [reload\_room](src/desktop/game/reload.rs#L340), [scan](src/desktop/game/reload.rs#L86)

**New name**

- [Asset](src/desktop/game/reload.rs#L186), [Job](src/desktop/game/reload.rs#L185), [bounds](src/desktop/game/reload.rs#L414), [load\_geometry355](src/desktop/game/reload.rs#L184), [parallel\_assets377\_native](src/desktop/game/reload.rs#L380), [parallel\_assets377\_preview](src/desktop/game/reload.rs#L26), [startup356\_enabled](src/desktop/game/reload.rs#L284), [startup356\_status](src/desktop/game/reload.rs#L289), [v3](src/desktop/game/reload.rs#L413)

</details>

<details>
<summary>src/desktop/game/render/assembly541.rs</summary>

**New name**

- [Arm](src/desktop/game/render/assembly541.rs#L103), [admitted549](src/desktop/game/render/assembly541.rs#L36), [begin](src/desktop/game/render/assembly541.rs#L105), [cache\_pin](src/desktop/game/render/assembly541.rs#L65), [cert](src/desktop/game/render/assembly541.rs#L67), [declined](src/desktop/game/render/assembly541.rs#L102), [detach](src/desktop/game/render/assembly541.rs#L96), [enabled](src/desktop/game/render/assembly541.rs#L64), [install\_cached](src/desktop/game/render/assembly541.rs#L79), [issue](src/desktop/game/render/assembly541.rs#L110)
- [j](src/desktop/game/render/assembly541.rs#L35), [log\_mismatch550](src/desktop/game/render/assembly541.rs#L107), [proof](src/desktop/game/render/assembly541.rs#L34), [read\_pinned](src/desktop/game/render/assembly541.rs#L32), [seen](src/desktop/game/render/assembly541.rs#L101), [sha\_bytes](src/desktop/game/render/assembly541.rs#L33), [sha](src/desktop/game/render/assembly541.rs#L66)

</details>

<details>
<summary>src/desktop/game/render/atelier_contact180.glsl</summary>

**New name**

- [a](src/desktop/game/render/atelier_contact180.glsl#L22), [contact180](src/desktop/game/render/atelier_contact180.glsl#L5), [edge180](src/desktop/game/render/atelier_contact180.glsl#L16), [m](src/desktop/game/render/atelier_contact180.glsl#L7), [md](src/desktop/game/render/atelier_contact180.glsl#L8), [pa](src/desktop/game/render/atelier_contact180.glsl#L11), [pb](src/desktop/game/render/atelier_contact180.glsl#L12), [r](src/desktop/game/render/atelier_contact180.glsl#L20), [shelfFoot](src/desktop/game/render/atelier_contact180.glsl#L14), [taper180](src/desktop/game/render/atelier_contact180.glsl#L17)

</details>

<details>
<summary>src/desktop/game/render/atelier_zones180.glsl</summary>

**New name**

- [q180](src/desktop/game/render/atelier_zones180.glsl#L4), [removedCup180](src/desktop/game/render/atelier_zones180.glsl#L12), [workbenchMat180](src/desktop/game/render/atelier_zones180.glsl#L7), [workbenchTop180](src/desktop/game/render/atelier_zones180.glsl#L5)

</details>

<details>
<summary>src/desktop/game/render/bath577.rs</summary>

**New name**

- [active](src/desktop/game/render/bath577.rs#L30), [actual\_outcome](src/desktop/game/render/bath577.rs#L14), [actual\_tub583](src/desktop/game/render/bath577.rs#L19), [begin](src/desktop/game/render/bath577.rs#L31), [bits](src/desktop/game/render/bath577.rs#L10), [destroy](src/desktop/game/render/bath577.rs#L137), [end](src/desktop/game/render/bath577.rs#L110), [ev](src/desktop/game/render/bath577.rs#L9), [gate](src/desktop/game/render/bath577.rs#L105), [mark](src/desktop/game/render/bath577.rs#L71)
- [mirror581](src/desktop/game/render/bath577.rs#L82), [mirror589](src/desktop/game/render/bath577.rs#L89), [mirror598](src/desktop/game/render/bath577.rs#L88), [poll](src/desktop/game/render/bath577.rs#L115), [reject\_mask](src/desktop/game/render/bath577.rs#L11), [scope580](src/desktop/game/render/bath577.rs#L100), [scope583](src/desktop/game/render/bath577.rs#L76), [scope593](src/desktop/game/render/bath577.rs#L97)

</details>

<details>
<summary>src/desktop/game/render/bath_final49.rs</summary>

**New name**

- [a](src/desktop/game/render/bath_final49.rs#L47), [baseline](src/desktop/game/render/bath_final49.rs#L4), [brass49](src/desktop/game/render/bath_final49.rs#L88), [corridor](src/desktop/game/render/bath_final49.rs#L49), [direct49](src/desktop/game/render/bath_final49.rs#L101), [edge](src/desktop/game/render/bath_final49.rs#L115), [enamel49](src/desktop/game/render/bath_final49.rs#L86), [entrance](src/desktop/game/render/bath_final49.rs#L76), [foot](src/desktop/game/render/bath_final49.rs#L57), [fragment](src/desktop/game/render/bath_final49.rs#L42)
- [fresh](src/desktop/game/render/bath_final49.rs#L17), [grid49](src/desktop/game/render/bath_final49.rs#L89), [handle](src/desktop/game/render/bath_final49.rs#L61), [latch](src/desktop/game/render/bath_final49.rs#L60), [layers](src/desktop/game/render/bath_final49.rs#L22), [main](src/desktop/game/render/bath_final49.rs#L127), [mild](src/desktop/game/render/bath_final49.rs#L117), [polished](src/desktop/game/render/bath_final49.rs#L94), [real49](src/desktop/game/render/bath_final49.rs#L112), [rough](src/desktop/game/render/bath_final49.rs#L99)
- [rr](src/desktop/game/render/bath_final49.rs#L100), [spray\_visible](src/desktop/game/render/bath_final49.rs#L14), [stepLight](src/desktop/game/render/bath_final49.rs#L78), [strip](src/desktop/game/render/bath_final49.rs#L103), [t](src/desktop/game/render/bath_final49.rs#L48), [task49](src/desktop/game/render/bath_final49.rs#L104), [tile49](src/desktop/game/render/bath_final49.rs#L87), [tint49](src/desktop/game/render/bath_final49.rs#L111), [variance49](src/desktop/game/render/bath_final49.rs#L83), [variance](src/desktop/game/render/bath_final49.rs#L98)

</details>

<details>
<summary>src/desktop/game/render/bath_mirror.rs</summary>

**New name**

- [Batch](src/desktop/game/render/bath_mirror.rs#L11), [BathMirrorTimer2](src/desktop/game/render/bath_mirror.rs#L537), [Mirror](src/desktop/game/render/bath_mirror.rs#L94), [Probe](src/desktop/game/render/bath_mirror.rs#L734), [SnapshotBath2](src/desktop/game/render/bath_mirror.rs#L85), [Stamp](src/desktop/game/render/bath_mirror.rs#L730), [Target](src/desktop/game/render/bath_mirror.rs#L107), [Value](src/desktop/game/render/bath_mirror.rs#L732), [allowed](src/desktop/game/render/bath_mirror.rs#L738), [batches](src/desktop/game/render/bath_mirror.rs#L23)
- [bathMirrorUv2](src/desktop/game/render/bath_mirror.rs#L684), [begin\_draw](src/desktop/game/render/bath_mirror.rs#L775), [begin](src/desktop/game/render/bath_mirror.rs#L549), [choose\_small\_bath2](src/desktop/game/render/bath_mirror.rs#L618), [crop205](src/desktop/game/render/bath_mirror.rs#L170), [crop](src/desktop/game/render/bath_mirror.rs#L142), [cull\_mode301](src/desktop/game/render/bath_mirror.rs#L19), [destroy](src/desktop/game/render/bath_mirror.rs#L113), [draw](src/desktop/game/render/bath_mirror.rs#L216), [editing](src/desktop/game/render/bath_mirror.rs#L711)
- [end\_draw](src/desktop/game/render/bath_mirror.rs#L795), [end](src/desktop/game/render/bath_mirror.rs#L610), [fragment](src/desktop/game/render/bath_mirror.rs#L674), [legacy\_bath2](src/desktop/game/render/bath_mirror.rs#L624), [matrix\_changed\_bath2](src/desktop/game/render/bath_mirror.rs#L621), [mirror\_depth332\_on](src/desktop/game/render/bath_mirror.rs#L13), [new](src/desktop/game/render/bath_mirror.rs#L116), [p](src/desktop/game/render/bath_mirror.rs#L692), [packet375\_exact](src/desktop/game/render/bath_mirror.rs#L505), [pixel](src/desktop/game/render/bath_mirror.rs#L685)
- [pixels364](src/desktop/game/render/bath_mirror.rs#L507), [poll](src/desktop/game/render/bath_mirror.rs#L811), [q](src/desktop/game/render/bath_mirror.rs#L701), [reflected](src/desktop/game/render/bath_mirror.rs#L141), [reject](src/desktop/game/render/bath_mirror.rs#L762), [report\_bath2](src/desktop/game/render/bath_mirror.rs#L634), [report\_wet202](src/desktop/game/render/bath_mirror.rs#L658), [skip\_wet202](src/desktop/game/render/bath_mirror.rs#L648), [snapshot581](src/desktop/game/render/bath_mirror.rs#L506), [st](src/desktop/game/render/bath_mirror.rs#L693)
- [tex](src/desktop/game/render/bath_mirror.rs#L695), [unbind](src/desktop/game/render/bath_mirror.rs#L527), [visible\_runs](src/desktop/game/render/bath_mirror.rs#L58)

</details>

<details>
<summary>src/desktop/game/render/bath_optics2.rs</summary>

**New name**

- [diffused](src/desktop/game/render/bath_optics2.rs#L38), [emitter](src/desktop/game/render/bath_optics2.rs#L37), [facing](src/desktop/game/render/bath_optics2.rs#L14), [fixtureGlint](src/desktop/game/render/bath_optics2.rs#L19), [fragment](src/desktop/game/render/bath_optics2.rs#L2), [h](src/desktop/game/render/bath_optics2.rs#L12), [l](src/desktop/game/render/bath_optics2.rs#L11), [mixEdge](src/desktop/game/render/bath_optics2.rs#L34), [mode2](src/desktop/game/render/bath_optics2.rs#L52), [nh](src/desktop/game/render/bath_optics2.rs#L13)
- [opticalBowl2](src/desktop/game/render/bath_optics2.rs#L22), [opticalTap2](src/desktop/game/render/bath_optics2.rs#L21), [r2](src/desktop/game/render/bath_optics2.rs#L10), [response](src/desktop/game/render/bath_optics2.rs#L16), [spread](src/desktop/game/render/bath_optics2.rs#L15)

</details>

<details>
<summary>src/desktop/game/render/contact158.rs</summary>

**New name**

- [boardAA178](src/desktop/game/render/contact158.rs#L83), [boardDx178](src/desktop/game/render/contact158.rs#L81), [boardDy178](src/desktop/game/render/contact158.rs#L82), [boardWeight178](src/desktop/game/render/contact158.rs#L85), [bounceLight](src/desktop/game/render/contact158.rs#L25), [close166](src/desktop/game/render/contact158.rs#L34), [corrected158](src/desktop/game/render/contact158.rs#L22), [dx](src/desktop/game/render/contact158.rs#L33), [edge158](src/desktop/game/render/contact158.rs#L20), [edge](src/desktop/game/render/contact158.rs#L101)
- [fragment](src/desktop/game/render/contact158.rs#L2), [ghost](src/desktop/game/render/contact158.rs#L106), [outline](src/desktop/game/render/contact158.rs#L98), [pile166](src/desktop/game/render/contact158.rs#L36), [prepBoard178](src/desktop/game/render/contact158.rs#L87), [q](src/desktop/game/render/contact158.rs#L32), [roomX](src/desktop/game/render/contact158.rs#L94), [tint](src/desktop/game/render/contact158.rs#L99)

</details>

<details>
<summary>src/desktop/game/render/cost327.rs</summary>

**New name**

- [inject](src/desktop/game/render/cost327.rs#L2)

</details>

<details>
<summary>src/desktop/game/render/counter_contact182.glsl</summary>

**New name**

- [dish182](src/desktop/game/render/counter_contact182.glsl#L20), [glass182](src/desktop/game/render/counter_contact182.glsl#L21), [oldD182](src/desktop/game/render/counter_contact182.glsl#L12), [oldP182](src/desktop/game/render/counter_contact182.glsl#L11), [pot182](src/desktop/game/render/counter_contact182.glsl#L19), [repair182](src/desktop/game/render/counter_contact182.glsl#L13), [site182](src/desktop/game/render/counter_contact182.glsl#L22), [wall182](src/desktop/game/render/counter_contact182.glsl#L14)

</details>

<details>
<summary>src/desktop/game/render/coverage466.rs</summary>

**New name**

- [Coverage466](src/desktop/game/render/coverage466.rs#L33), [Element466](src/desktop/game/render/coverage466.rs#L30), [clear\_cache\_errors466c](src/desktop/game/render/coverage466.rs#L130), [copy\_from\_stock](src/desktop/game/render/coverage466.rs#L213), [coverage\_source466](src/desktop/game/render/coverage466.rs#L6), [create](src/desktop/game/render/coverage466.rs#L138), [hash466c](src/desktop/game/render/coverage466.rs#L124), [link\_source466c](src/desktop/game/render/coverage466.rs#L107), [private\_cache\_mode466c](src/desktop/game/render/coverage466.rs#L39), [validate\_interface466c](src/desktop/game/render/coverage466.rs#L64)

</details>

<details>
<summary>src/desktop/game/render/coverage467.rs</summary>

**New name**

- [AliasField](src/desktop/game/render/coverage467.rs#L21), [AliasSeed](src/desktop/game/render/coverage467.rs#L15), [Alias](src/desktop/game/render/coverage467.rs#L23), [Elem](src/desktop/game/render/coverage467.rs#L175), [GroupSeed](src/desktop/game/render/coverage467.rs#L13), [Group](src/desktop/game/render/coverage467.rs#L19), [Ledger](src/desktop/game/render/coverage467.rs#L25), [Seed](src/desktop/game/render/coverage467.rs#L11), [Shadow](src/desktop/game/render/coverage467.rs#L177), [Stock](src/desktop/game/render/coverage467.rs#L17)
- [SyncFault](src/desktop/game/render/coverage467.rs#L26), [alias](src/desktop/game/render/coverage467.rs#L128), [ctx](src/desktop/game/render/coverage467.rs#L183), [domain521\_enabled](src/desktop/game/render/coverage467.rs#L182), [enabled](src/desktop/game/render/coverage467.rs#L173), [family\_active](src/desktop/game/render/coverage467.rs#L187), [family\_registration\_stock\_seed\_drift\_fails\_all\_and\_alias\_fault\_is\_local](src/desktop/game/render/coverage467.rs#L157), [family\_schema](src/desktop/game/render/coverage467.rs#L224), [family\_shared\_stock\_routes\_independent\_dirty\_and\_invalidation](src/desktop/game/render/coverage467.rs#L130), [field](src/desktop/game/render/coverage467.rs#L120)
- [flush521](src/desktop/game/render/coverage467.rs#L380), [flush541](src/desktop/game/render/coverage467.rs#L367), [flush\_family](src/desktop/game/render/coverage467.rs#L247), [flush\_target](src/desktop/game/render/coverage467.rs#L384), [flush](src/desktop/game/render/coverage467.rs#L377), [groups](src/desktop/game/render/coverage467.rs#L124), [inspect\_family](src/desktop/game/render/coverage467.rs#L188), [invalidate\_alias](src/desktop/game/render/coverage467.rs#L113), [is\_empty](src/desktop/game/render/coverage467.rs#L115), [new](src/desktop/game/render/coverage467.rs#L28)
- [pending](src/desktop/game/render/coverage467.rs#L87), [read](src/desktop/game/render/coverage467.rs#L289), [ready521](src/desktop/game/render/coverage467.rs#L371), [ready541](src/desktop/game/render/coverage467.rs#L364), [ready\_family](src/desktop/game/render/coverage467.rs#L239), [ready](src/desktop/game/render/coverage467.rs#L86), [record](src/desktop/game/render/coverage467.rs#L338), [register521](src/desktop/game/render/coverage467.rs#L296), [register541](src/desktop/game/render/coverage467.rs#L359), [register\_family](src/desktop/game/render/coverage467.rs#L227)
- [register\_target](src/desktop/game/render/coverage467.rs#L301), [register](src/desktop/game/render/coverage467.rs#L29), [shape](src/desktop/game/render/coverage467.rs#L286), [sync](src/desktop/game/render/coverage467.rs#L91), [unregister521](src/desktop/game/render/coverage467.rs#L370), [unregister541](src/desktop/game/render/coverage467.rs#L363), [unregister\_family\_alias](src/desktop/game/render/coverage467.rs#L242), [unregister\_family\_context](src/desktop/game/render/coverage467.rs#L246), [unregister\_family\_stock](src/desktop/game/render/coverage467.rs#L245), [unregister](src/desktop/game/render/coverage467.rs#L114)
- [write](src/desktop/game/render/coverage467.rs#L70)

</details>

<details>
<summary>src/desktop/game/render/domain521.glsl</summary>

**New name**

- [A](src/desktop/game/render/domain521.glsl#L2814), [a0](src/desktop/game/render/domain521.glsl#L3575), [a157](src/desktop/game/render/domain521.glsl#L3008), [a1](src/desktop/game/render/domain521.glsl#L3576), [a](src/desktop/game/render/domain521.glsl#L181), [aaFade](src/desktop/game/render/domain521.glsl#L1447), [aa](src/desktop/game/render/domain521.glsl#L171), [aaf](src/desktop/game/render/domain521.glsl#L1425), [ab](src/desktop/game/render/domain521.glsl#L1258), [access](src/desktop/game/render/domain521.glsl#L3529)
- [across](src/desktop/game/render/domain521.glsl#L880), [activeGlare](src/desktop/game/render/domain521.glsl#L2183), [activity101](src/desktop/game/render/domain521.glsl#L4103), [actorShadow](src/desktop/game/render/domain521.glsl#L546), [actorUsesSun](src/desktop/game/render/domain521.glsl#L3359), [adapt](src/desktop/game/render/domain521.glsl#L79), [adaptation](src/desktop/game/render/domain521.glsl#L2028), [adv](src/desktop/game/render/domain521.glsl#L4518), [age](src/desktop/game/render/domain521.glsl#L1774), [aim](src/desktop/game/render/domain521.glsl#L850)
- [allowed176](src/desktop/game/render/domain521.glsl#L3953), [alongAA](src/desktop/game/render/domain521.glsl#L664), [along](src/desktop/game/render/domain521.glsl#L676), [alpha](src/desktop/game/render/domain521.glsl#L1110), [amber](src/desktop/game/render/domain521.glsl#L3488), [ambient](src/desktop/game/render/domain521.glsl#L60), [amount](src/desktop/game/render/domain521.glsl#L957), [ang](src/desktop/game/render/domain521.glsl#L4442), [angle](src/desktop/game/render/domain521.glsl#L1557), [ao](src/desktop/game/render/domain521.glsl#L3543)
- [aperture](src/desktop/game/render/domain521.glsl#L1799), [appColor](src/desktop/game/render/domain521.glsl#L99), [apron](src/desktop/game/render/domain521.glsl#L1575), [arc](src/desktop/game/render/domain521.glsl#L48), [area](src/desktop/game/render/domain521.glsl#L3793), [artArea](src/desktop/game/render/domain521.glsl#L3246), [at](src/desktop/game/render/domain521.glsl#L165), [atten](src/desktop/game/render/domain521.glsl#L1582), [audio](src/desktop/game/render/domain521.glsl#L2587), [average](src/desktop/game/render/domain521.glsl#L650)
- [az](src/desktop/game/render/domain521.glsl#L1808), [b0](src/desktop/game/render/domain521.glsl#L3558), [b](src/desktop/game/render/domain521.glsl#L196), [backHit](src/desktop/game/render/domain521.glsl#L2134), [back](src/desktop/game/render/domain521.glsl#L2136), [badgeFace](src/desktop/game/render/domain521.glsl#L2968), [bag](src/desktop/game/render/domain521.glsl#L3710), [band](src/desktop/game/render/domain521.glsl#L39), [bands](src/desktop/game/render/domain521.glsl#L3317), [bars](src/desktop/game/render/domain521.glsl#L2112)
- [base176](src/desktop/game/render/domain521.glsl#L3909), [base](src/desktop/game/render/domain521.glsl#L660), [basinWhite209](src/desktop/game/render/domain521.glsl#L3108), [basket](src/desktop/game/render/domain521.glsl#L3565), [batch](src/desktop/game/render/domain521.glsl#L2836), [bathAuxBounce192](src/desktop/game/render/domain521.glsl#L841), [bathCeil](src/desktop/game/render/domain521.glsl#L3185), [bathCoat49](src/desktop/game/render/domain521.glsl#L3166), [bathEnergy](src/desktop/game/render/domain521.glsl#L971), [bathExposure195](src/desktop/game/render/domain521.glsl#L1711)
- [bathFixture](src/desktop/game/render/domain521.glsl#L2614), [bathInterior](src/desktop/game/render/domain521.glsl#L3183), [bathMirrorUv2](src/desktop/game/render/domain521.glsl#L132), [bathOpticalDisc2](src/desktop/game/render/domain521.glsl#L807), [bathScene49](src/desktop/game/render/domain521.glsl#L1692), [bathScreenSurface2](src/desktop/game/render/domain521.glsl#L1640), [bathSurface](src/desktop/game/render/domain521.glsl#L1040), [bathTileHead](src/desktop/game/render/domain521.glsl#L3245), [bathWetTile203](src/desktop/game/render/domain521.glsl#L1528), [bathZone](src/desktop/game/render/domain521.glsl#L3636)
- [bath](src/desktop/game/render/domain521.glsl#L56), [batter](src/desktop/game/render/domain521.glsl#L4099), [bay](src/desktop/game/render/domain521.glsl#L3522), [bead](src/desktop/game/render/domain521.glsl#L1449), [beads](src/desktop/game/render/domain521.glsl#L1897), [beam](src/desktop/game/render/domain521.glsl#L3329), [beat](src/desktop/game/render/domain521.glsl#L2479), [bedding](src/desktop/game/render/domain521.glsl#L3718), [bedroomCeiling172](src/desktop/game/render/domain521.glsl#L3202), [bedroomEdge172](src/desktop/game/render/domain521.glsl#L3204)
- [bedroomRug](src/desktop/game/render/domain521.glsl#L609), [bedroomToneZone172](src/desktop/game/render/domain521.glsl#L4482), [begin](src/desktop/game/render/domain521.glsl#L1515), [below](src/desktop/game/render/domain521.glsl#L3288), [bent](src/desktop/game/render/domain521.glsl#L4515), [bevel](src/desktop/game/render/domain521.glsl#L2840), [bias](src/desktop/game/render/domain521.glsl#L1992), [bindingAA](src/desktop/game/render/domain521.glsl#L2728), [binding](src/desktop/game/render/domain521.glsl#L2729), [blade](src/desktop/game/render/domain521.glsl#L4542)
- [blanket](src/desktop/game/render/domain521.glsl#L2617), [bleed](src/desktop/game/render/domain521.glsl#L1203), [blend](src/desktop/game/render/domain521.glsl#L1369), [blenderJug](src/desktop/game/render/domain521.glsl#L2428), [blob](src/desktop/game/render/domain521.glsl#L194), [blocked](src/desktop/game/render/domain521.glsl#L461), [blockerCount](src/desktop/game/render/domain521.glsl#L500), [blur](src/desktop/game/render/domain521.glsl#L2110), [boardAA178](src/desktop/game/render/domain521.glsl#L4188), [boardDx178](src/desktop/game/render/domain521.glsl#L4186)
- [boardDy178](src/desktop/game/render/domain521.glsl#L4187), [boardHalf](src/desktop/game/render/domain521.glsl#L4259), [boardTone](src/desktop/game/render/domain521.glsl#L668), [boardWeight178](src/desktop/game/render/domain521.glsl#L4191), [board](src/desktop/game/render/domain521.glsl#L665), [body](src/desktop/game/render/domain521.glsl#L1676), [border](src/desktop/game/render/domain521.glsl#L2698), [bottleLocalDirection106](src/desktop/game/render/domain521.glsl#L233), [bottlePower](src/desktop/game/render/domain521.glsl#L2298), [bottleSky](src/desktop/game/render/domain521.glsl#L2299)
- [bottom](src/desktop/game/render/domain521.glsl#L1820), [bounceLight](src/desktop/game/render/domain521.glsl#L3986), [bounce](src/desktop/game/render/domain521.glsl#L887), [bounced](src/desktop/game/render/domain521.glsl#L3679), [boundary](src/desktop/game/render/domain521.glsl#L652), [boundsX](src/desktop/game/render/domain521.glsl#L3234), [boundsZ](src/desktop/game/render/domain521.glsl#L3651), [box](src/desktop/game/render/domain521.glsl#L3548), [brass49](src/desktop/game/render/domain521.glsl#L3169), [breakup](src/desktop/game/render/domain521.glsl#L1894)
- [brightMetal](src/desktop/game/render/domain521.glsl#L4462), [broad](src/desktop/game/render/domain521.glsl#L1541), [bubble](src/desktop/game/render/domain521.glsl#L2485), [c](src/desktop/game/render/domain521.glsl#L190), [cameraAcross](src/desktop/game/render/domain521.glsl#L2308), [cameraClose98](src/desktop/game/render/domain521.glsl#L1412), [can103](src/desktop/game/render/domain521.glsl#L1938), [can](src/desktop/game/render/domain521.glsl#L1935), [canopy](src/desktop/game/render/domain521.glsl#L919), [capped176](src/desktop/game/render/domain521.glsl#L3892)
- [captured](src/desktop/game/render/domain521.glsl#L3761), [caramel](src/desktop/game/render/domain521.glsl#L1365), [carriedLight264](src/desktop/game/render/domain521.glsl#L2536), [cavityDark105](src/desktop/game/render/domain521.glsl#L1840), [cavity](src/desktop/game/render/domain521.glsl#L3772), [cell](src/desktop/game/render/domain521.glsl#L166), [cells](src/desktop/game/render/domain521.glsl#L1070), [center](src/desktop/game/render/domain521.glsl#L1423), [centre](src/desktop/game/render/domain521.glsl#L1247), [ceramic](src/desktop/game/render/domain521.glsl#L1824)
- [chair](src/desktop/game/render/domain521.glsl#L771), [checkFace](src/desktop/game/render/domain521.glsl#L2981), [chilled](src/desktop/game/render/domain521.glsl#L2296), [chord](src/desktop/game/render/domain521.glsl#L2345), [chosen](src/desktop/game/render/domain521.glsl#L1853), [circuit](src/desktop/game/render/domain521.glsl#L6), [clean182](src/desktop/game/render/domain521.glsl#L3835), [clear176](src/desktop/game/render/domain521.glsl#L3900), [clearEdge](src/desktop/game/render/domain521.glsl#L2401), [clear](src/desktop/game/render/domain521.glsl#L1157)
- [clipY](src/desktop/game/render/domain521.glsl#L2232), [clip](src/desktop/game/render/domain521.glsl#L254), [clipped](src/desktop/game/render/domain521.glsl#L2231), [clock](src/desktop/game/render/domain521.glsl#L2155), [close166](src/desktop/game/render/domain521.glsl#L2929), [closeView](src/desktop/game/render/domain521.glsl#L4262), [close](src/desktop/game/render/domain521.glsl#L3794), [closetStrip](src/desktop/game/render/domain521.glsl#L1116), [clothEdge](src/desktop/game/render/domain521.glsl#L4053), [clothHit](src/desktop/game/render/domain521.glsl#L2109)
- [cloth](src/desktop/game/render/domain521.glsl#L28), [cloud](src/desktop/game/render/domain521.glsl#L1764), [coXz](src/desktop/game/render/domain521.glsl#L490), [coYz](src/desktop/game/render/domain521.glsl#L491), [coarse](src/desktop/game/render/domain521.glsl#L1896), [coat](src/desktop/game/render/domain521.glsl#L4065), [coating](src/desktop/game/render/domain521.glsl#L3138), [col](src/desktop/game/render/domain521.glsl#L1305), [coldDrops](src/desktop/game/render/domain521.glsl#L1436), [color](src/desktop/game/render/domain521.glsl#L700)
- [compactCeil](src/desktop/game/render/domain521.glsl#L3195), [compactContact](src/desktop/game/render/domain521.glsl#L3658), [cond](src/desktop/game/render/domain521.glsl#L1496), [cone](src/desktop/game/render/domain521.glsl#L3479), [contact101](src/desktop/game/render/domain521.glsl#L2546), [contact176](src/desktop/game/render/domain521.glsl#L3891), [contact180](src/desktop/game/render/domain521.glsl#L3802), [contactD](src/desktop/game/render/domain521.glsl#L3214), [contactFeet158](src/desktop/game/render/domain521.glsl#L744), [contactShade](src/desktop/game/render/domain521.glsl#L3704)
- [contactWater](src/desktop/game/render/domain521.glsl#L1097), [contact](src/desktop/game/render/domain521.glsl#L3845), [cookBubble98](src/desktop/game/render/domain521.glsl#L1418), [cool](src/desktop/game/render/domain521.glsl#L1786), [cord](src/desktop/game/render/domain521.glsl#L3000), [core](src/desktop/game/render/domain521.glsl#L1431), [cornerBlend](src/desktop/game/render/domain521.glsl#L3243), [cornerCavity](src/desktop/game/render/domain521.glsl#L3244), [cornerDistance](src/desktop/game/render/domain521.glsl#L3231), [corner](src/desktop/game/render/domain521.glsl#L3539)
- [corrected158](src/desktop/game/render/domain521.glsl#L3938), [corridor](src/desktop/game/render/domain521.glsl#L860), [cosTerm](src/desktop/game/render/domain521.glsl#L1123), [count](src/desktop/game/render/domain521.glsl#L4166), [counterLight](src/desktop/game/render/domain521.glsl#L44), [counter](src/desktop/game/render/domain521.glsl#L3734), [cov](src/desktop/game/render/domain521.glsl#L1877), [cover](src/desktop/game/render/domain521.glsl#L31), [craftBasinTap204](src/desktop/game/render/domain521.glsl#L3071), [craftBrass204](src/desktop/game/render/domain521.glsl#L3079)
- [craftGlaze204](src/desktop/game/render/domain521.glsl#L3076), [craftMetal204](src/desktop/game/render/domain521.glsl#L3075), [craftNickel204](src/desktop/game/render/domain521.glsl#L3080), [craftPoint209](src/desktop/game/render/domain521.glsl#L3067), [craftShower204](src/desktop/game/render/domain521.glsl#L3068), [craftWaste204](src/desktop/game/render/domain521.glsl#L3072), [craftWear204](src/desktop/game/render/domain521.glsl#L3087), [crest](src/desktop/game/render/domain521.glsl#L1059), [cross](src/desktop/game/render/domain521.glsl#L1576), [crown](src/desktop/game/render/domain521.glsl#L2446)
- [cups](src/desktop/game/render/domain521.glsl#L3553), [curl](src/desktop/game/render/domain521.glsl#L2580), [current](src/desktop/game/render/domain521.glsl#L1809), [curtainFabric](src/desktop/game/render/domain521.glsl#L1851), [curtainFacing](src/desktop/game/render/domain521.glsl#L1848), [curve](src/desktop/game/render/domain521.glsl#L644), [cx](src/desktop/game/render/domain521.glsl#L4032), [cycles](src/desktop/game/render/domain521.glsl#L1890), [d176](src/desktop/game/render/domain521.glsl#L3875), [d2](src/desktop/game/render/domain521.glsl#L1194)
- [d49](src/desktop/game/render/domain521.glsl#L1076), [d](src/desktop/game/render/domain521.glsl#L45), [darkLine](src/desktop/game/render/domain521.glsl#L2385), [dark](src/desktop/game/render/domain521.glsl#L2146), [day](src/desktop/game/render/domain521.glsl#L1794), [daylightBeam](src/desktop/game/render/domain521.glsl#L3313), [daylightTint](src/desktop/game/render/domain521.glsl#L430), [daylight](src/desktop/game/render/domain521.glsl#L3700), [dd](src/desktop/game/render/domain521.glsl#L2807), [decalInk](src/desktop/game/render/domain521.glsl#L4179)
- [deep](src/desktop/game/render/domain521.glsl#L248), [deltaScreen](src/desktop/game/render/domain521.glsl#L3763), [delta](src/desktop/game/render/domain521.glsl#L374), [denom](src/desktop/game/render/domain521.glsl#L177), [dense](src/desktop/game/render/domain521.glsl#L2230), [density](src/desktop/game/render/domain521.glsl#L1898), [deposition](src/desktop/game/render/domain521.glsl#L1502), [depth](src/desktop/game/render/domain521.glsl#L466), [deriv49x](src/desktop/game/render/domain521.glsl#L1860), [deriv](src/desktop/game/render/domain521.glsl#L2268)
- [design](src/desktop/game/render/domain521.glsl#L1368), [desk](src/desktop/game/render/domain521.glsl#L2090), [desktop](src/desktop/game/render/domain521.glsl#L2168), [det](src/desktop/game/render/domain521.glsl#L1622), [detail](src/desktop/game/render/domain521.glsl#L587), [determinant](src/desktop/game/render/domain521.glsl#L492), [diffusePortals](src/desktop/game/render/domain521.glsl#L982), [diffuse](src/desktop/game/render/domain521.glsl#L1566), [diffused](src/desktop/game/render/domain521.glsl#L3407), [diffuser](src/desktop/game/render/domain521.glsl#L3600)
- [digits](src/desktop/game/render/domain521.glsl#L1297), [dims](src/desktop/game/render/domain521.glsl#L4195), [dir](src/desktop/game/render/domain521.glsl#L1122), [direct49](src/desktop/game/render/domain521.glsl#L3425), [directSun](src/desktop/game/render/domain521.glsl#L76), [direct](src/desktop/game/render/domain521.glsl#L852), [disc](src/desktop/game/render/domain521.glsl#L1512), [dish182](src/desktop/game/render/domain521.glsl#L3976), [displayLum](src/desktop/game/render/domain521.glsl#L4491), [displayRgb](src/desktop/game/render/domain521.glsl#L4492)
- [dist](src/desktop/game/render/domain521.glsl#L179), [distanceToGlass](src/desktop/game/render/domain521.glsl#L3038), [diverter](src/desktop/game/render/domain521.glsl#L3089), [done](src/desktop/game/render/domain521.glsl#L1288), [doorLed105](src/desktop/game/render/domain521.glsl#L1841), [doorSpill105](src/desktop/game/render/domain521.glsl#L270), [doorZ](src/desktop/game/render/domain521.glsl#L3383), [door](src/desktop/game/render/domain521.glsl#L371), [dose](src/desktop/game/render/domain521.glsl#L3535), [dotD](src/desktop/game/render/domain521.glsl#L4346)
- [dotMask](src/desktop/game/render/domain521.glsl#L4279), [dots](src/desktop/game/render/domain521.glsl#L2164), [down](src/desktop/game/render/domain521.glsl#L1195), [drain](src/desktop/game/render/domain521.glsl#L1821), [drawerTowel2](src/desktop/game/render/domain521.glsl#L4016), [drift](src/desktop/game/render/domain521.glsl#L1066), [drink](src/desktop/game/render/domain521.glsl#L2235), [dropHashScreen2](src/desktop/game/render/domain521.glsl#L1639), [drop](src/desktop/game/render/domain521.glsl#L1886), [dryFoot](src/desktop/game/render/domain521.glsl#L2349)
- [dryScatter](src/desktop/game/render/domain521.glsl#L4068), [dryVisibility](src/desktop/game/render/domain521.glsl#L2661), [dusk](src/desktop/game/render/domain521.glsl#L72), [dw](src/desktop/game/render/domain521.glsl#L1162), [dxContinuous](src/desktop/game/render/domain521.glsl#L672), [dxOriginal](src/desktop/game/render/domain521.glsl#L673), [dx](src/desktop/game/render/domain521.glsl#L199), [dy](src/desktop/game/render/domain521.glsl#L1670), [dye2](src/desktop/game/render/domain521.glsl#L4020), [dye](src/desktop/game/render/domain521.glsl#L596)
- [dz](src/desktop/game/render/domain521.glsl#L879), [e](src/desktop/game/render/domain521.glsl#L1208), [ed](src/desktop/game/render/domain521.glsl#L2806), [edge145](src/desktop/game/render/domain521.glsl#L4247), [edge158](src/desktop/game/render/domain521.glsl#L3936), [edge176](src/desktop/game/render/domain521.glsl#L3878), [edge180](src/desktop/game/render/domain521.glsl#L3813), [edge49](src/desktop/game/render/domain521.glsl#L1500), [edgeDist](src/desktop/game/render/domain521.glsl#L1647), [edgeLight](src/desktop/game/render/domain521.glsl#L2222)
- [edge](src/desktop/game/render/domain521.glsl#L26), [editing](src/desktop/game/render/domain521.glsl#L1749), [egg](src/desktop/game/render/domain521.glsl#L4098), [ellipse](src/desktop/game/render/domain521.glsl#L715), [emboss](src/desktop/game/render/domain521.glsl#L4445), [emit](src/desktop/game/render/domain521.glsl#L3762), [emitter](src/desktop/game/render/domain521.glsl#L3406), [enamel49](src/desktop/game/render/domain521.glsl#L3167), [end258](src/desktop/game/render/domain521.glsl#L3121), [endSpan](src/desktop/game/render/domain521.glsl#L3264)
- [endWall](src/desktop/game/render/domain521.glsl#L2827), [end](src/desktop/game/render/domain521.glsl#L1516), [ends](src/desktop/game/render/domain521.glsl#L47), [energy](src/desktop/game/render/domain521.glsl#L2300), [entrance](src/desktop/game/render/domain521.glsl#L999), [entryEnergy](src/desktop/game/render/domain521.glsl#L968), [entryInterior](src/desktop/game/render/domain521.glsl#L3184), [entryLevel](src/desktop/game/render/domain521.glsl#L3656), [env](src/desktop/game/render/domain521.glsl#L4140), [eveningWarmth](src/desktop/game/render/domain521.glsl#L426)
- [evening](src/desktop/game/render/domain521.glsl#L3440), [exact](src/desktop/game/render/domain521.glsl#L2331), [excess](src/desktop/game/render/domain521.glsl#L4472), [exposed](src/desktop/game/render/domain521.glsl#L3446), [extent](src/desktop/game/render/domain521.glsl#L733), [exteriorPane](src/desktop/game/render/domain521.glsl#L2460), [eye49](src/desktop/game/render/domain521.glsl#L1080), [eyeNormal](src/desktop/game/render/domain521.glsl#L2434), [fLocal](src/desktop/game/render/domain521.glsl#L1922), [fPixel](src/desktop/game/render/domain521.glsl#L1923)
- [fTile](src/desktop/game/render/domain521.glsl#L1920), [f](src/desktop/game/render/domain521.glsl#L167), [fabricLift](src/desktop/game/render/domain521.glsl#L3538), [fabric](src/desktop/game/render/domain521.glsl#L2119), [face](src/desktop/game/render/domain521.glsl#L1563), [facingWet49](src/desktop/game/render/domain521.glsl#L3127), [facing](src/desktop/game/render/domain521.glsl#L551), [fade](src/desktop/game/render/domain521.glsl#L516), [fall49](src/desktop/game/render/domain521.glsl#L2747), [fall](src/desktop/game/render/domain521.glsl#L882)
- [fallback](src/desktop/game/render/domain521.glsl#L3291), [falloff](src/desktop/game/render/domain521.glsl#L2581), [farBank](src/desktop/game/render/domain521.glsl#L594), [farDepth](src/desktop/game/render/domain521.glsl#L1047), [farP](src/desktop/game/render/domain521.glsl#L183), [feather](src/desktop/game/render/domain521.glsl#L947), [feet](src/desktop/game/render/domain521.glsl#L3546), [fiber157](src/desktop/game/render/domain521.glsl#L3018), [field](src/desktop/game/render/domain521.glsl#L1834), [fill](src/desktop/game/render/domain521.glsl#L1593)
- [film49](src/desktop/game/render/domain521.glsl#L3130), [film](src/desktop/game/render/domain521.glsl#L1537), [filter](src/desktop/game/render/domain521.glsl#L1891), [fine](src/desktop/game/render/domain521.glsl#L4450), [fingerMask258](src/desktop/game/render/domain521.glsl#L1477), [finishTile](src/desktop/game/render/domain521.glsl#L406), [finish](src/desktop/game/render/domain521.glsl#L2848), [first](src/desktop/game/render/domain521.glsl#L522), [fit](src/desktop/game/render/domain521.glsl#L102), [fixedLocalUp](src/desktop/game/render/domain521.glsl#L2332)
- [fixedRight](src/desktop/game/render/domain521.glsl#L955), [fixtureGlint](src/desktop/game/render/domain521.glsl#L819), [flash](src/desktop/game/render/domain521.glsl#L2509), [flat176](src/desktop/game/render/domain521.glsl#L3879), [flatBottle](src/desktop/game/render/domain521.glsl#L1936), [flax](src/desktop/game/render/domain521.glsl#L597), [fleck](src/desktop/game/render/domain521.glsl#L1683), [floorFinish](src/desktop/game/render/domain521.glsl#L659), [floorMat](src/desktop/game/render/domain521.glsl#L2615), [floorSurface](src/desktop/game/render/domain521.glsl#L3176)
- [floorTone](src/desktop/game/render/domain521.glsl#L4156), [floorWeight](src/desktop/game/render/domain521.glsl#L1196), [floor](src/desktop/game/render/domain521.glsl#L883), [flow](src/desktop/game/render/domain521.glsl#L1779), [foamDose](src/desktop/game/render/domain521.glsl#L2764), [foamEdge](src/desktop/game/render/domain521.glsl#L1063), [foam](src/desktop/game/render/domain521.glsl#L2475), [fogGlass203](src/desktop/game/render/domain521.glsl#L1488), [fold](src/desktop/game/render/domain521.glsl#L1762), [folded2](src/desktop/game/render/domain521.glsl#L4015)
- [foldedLinen](src/desktop/game/render/domain521.glsl#L2940), [folds](src/desktop/game/render/domain521.glsl#L1048), [foodContact107](src/desktop/game/render/domain521.glsl#L297), [foodFoot107](src/desktop/game/render/domain521.glsl#L293), [foodSoft107](src/desktop/game/render/domain521.glsl#L289), [foot](src/desktop/game/render/domain521.glsl#L868), [footprint2](src/desktop/game/render/domain521.glsl#L2907), [footprintPx](src/desktop/game/render/domain521.glsl#L2589), [footprint](src/desktop/game/render/domain521.glsl#L623), [fraction](src/desktop/game/render/domain521.glsl#L2326)
- [frameSurface](src/desktop/game/render/domain521.glsl#L3379), [frame](src/desktop/game/render/domain521.glsl#L101), [frames](src/desktop/game/render/domain521.glsl#L1219), [freezerPane264](src/desktop/game/render/domain521.glsl#L2528), [fres](src/desktop/game/render/domain521.glsl#L1827), [fresh](src/desktop/game/render/domain521.glsl#L2774), [fresnel](src/desktop/game/render/domain521.glsl#L1051), [fridgeContact101](src/desktop/game/render/domain521.glsl#L359), [fridgeCross186](src/desktop/game/render/domain521.glsl#L1603), [fridgeLevel](src/desktop/game/render/domain521.glsl#L4375)
- [fridgeLight178](src/desktop/game/render/domain521.glsl#L1550), [fridgeOpen](src/desktop/game/render/domain521.glsl#L4376), [fridgeSpill186](src/desktop/game/render/domain521.glsl#L1604), [fringe176](src/desktop/game/render/domain521.glsl#L3948), [fromLamp](src/desktop/game/render/domain521.glsl#L1577), [fromNear](src/desktop/game/render/domain521.glsl#L1613), [frontPrint](src/desktop/game/render/domain521.glsl#L1943), [frost](src/desktop/game/render/domain521.glsl#L1658), [froth](src/desktop/game/render/domain521.glsl#L2493), [frozenShade](src/desktop/game/render/domain521.glsl#L341)
- [frozen](src/desktop/game/render/domain521.glsl#L1553), [furnitureContact](src/desktop/game/render/domain521.glsl#L748), [g2](src/desktop/game/render/domain521.glsl#L2098), [g](src/desktop/game/render/domain521.glsl#L521), [galleyWeight](src/desktop/game/render/domain521.glsl#L1170), [galley](src/desktop/game/render/domain521.glsl#L2613), [gamut](src/desktop/game/render/domain521.glsl#L4495), [gap176](src/desktop/game/render/domain521.glsl#L3951), [gap](src/desktop/game/render/domain521.glsl#L30), [gate](src/desktop/game/render/domain521.glsl#L3521)
- [gauge](src/desktop/game/render/domain521.glsl#L1871), [ghost](src/desktop/game/render/domain521.glsl#L4177), [glass182](src/desktop/game/render/domain521.glsl#L3977), [glassAlpha](src/desktop/game/render/domain521.glsl#L2276), [glassColor](src/desktop/game/render/domain521.glsl#L2262), [glassSky](src/desktop/game/render/domain521.glsl#L2117), [glass](src/desktop/game/render/domain521.glsl#L1660), [glaze](src/desktop/game/render/domain521.glsl#L685), [gleam](src/desktop/game/render/domain521.glsl#L2504), [glintSide](src/desktop/game/render/domain521.glsl#L834)
- [glint](src/desktop/game/render/domain521.glsl#L799), [gloss](src/desktop/game/render/domain521.glsl#L1332), [glossy](src/desktop/game/render/domain521.glsl#L1829), [glyph](src/desktop/game/render/domain521.glsl#L1310), [grade](src/desktop/game/render/domain521.glsl#L2015), [grain157](src/desktop/game/render/domain521.glsl#L3022), [grainF](src/desktop/game/render/domain521.glsl#L4443), [grainST](src/desktop/game/render/domain521.glsl#L671), [grainUV](src/desktop/game/render/domain521.glsl#L669), [grain](src/desktop/game/render/domain521.glsl#L674)
- [grate](src/desktop/game/render/domain521.glsl#L2280), [grazing](src/desktop/game/render/domain521.glsl#L2026), [grid49](src/desktop/game/render/domain521.glsl#L3170), [gridAlpha](src/desktop/game/render/domain521.glsl#L2275), [grid](src/desktop/game/render/domain521.glsl#L1419), [grille](src/desktop/game/render/domain521.glsl#L2602), [grip209](src/desktop/game/render/domain521.glsl#L3093), [grip](src/desktop/game/render/domain521.glsl#L4448), [group](src/desktop/game/render/domain521.glsl#L1895), [grout](src/desktop/game/render/domain521.glsl#L2809)
- [gx](src/desktop/game/render/domain521.glsl#L456), [h](src/desktop/game/render/domain521.glsl#L168), [halfAngle](src/desktop/game/render/domain521.glsl#L1540), [halfLine](src/desktop/game/render/domain521.glsl#L1883), [halfSize](src/desktop/game/render/domain521.glsl#L1695), [halfVector](src/desktop/game/render/domain521.glsl#L802), [hallEnergy](src/desktop/game/render/domain521.glsl#L964), [hallFront](src/desktop/game/render/domain521.glsl#L3178), [hallLintel](src/desktop/game/render/domain521.glsl#L3179), [hallRoofEdge](src/desktop/game/render/domain521.glsl#L3181)
- [hallSunTile](src/desktop/game/render/domain521.glsl#L476), [hall](src/desktop/game/render/domain521.glsl#L1795), [hand49](src/desktop/game/render/domain521.glsl#L1869), [handle](src/desktop/game/render/domain521.glsl#L872), [hash](src/desktop/game/render/domain521.glsl#L189), [hat](src/desktop/game/render/domain521.glsl#L3552), [haze](src/desktop/game/render/domain521.glsl#L1523), [head](src/desktop/game/render/domain521.glsl#L3370), [heat](src/desktop/game/render/domain521.glsl#L1772), [heavy49](src/desktop/game/render/domain521.glsl#L1675)
- [heel](src/desktop/game/render/domain521.glsl#L2306), [height](src/desktop/game/render/domain521.glsl#L949), [held](src/desktop/game/render/domain521.glsl#L234), [hem49](src/desktop/game/render/domain521.glsl#L3128), [hemWeight](src/desktop/game/render/domain521.glsl#L2639), [hem](src/desktop/game/render/domain521.glsl#L603), [hi](src/desktop/game/render/domain521.glsl#L253), [highballShell](src/desktop/game/render/domain521.glsl#L2429), [highlight](src/desktop/game/render/domain521.glsl#L2259), [hinge](src/desktop/game/render/domain521.glsl#L275)
- [hitDoor](src/desktop/game/render/domain521.glsl#L1246), [hit](src/desktop/game/render/domain521.glsl#L25), [hole](src/desktop/game/render/domain521.glsl#L1104), [hood](src/desktop/game/render/domain521.glsl#L1124), [horizon](src/desktop/game/render/domain521.glsl#L2873), [hotBand](src/desktop/game/render/domain521.glsl#L4302), [hub](src/desktop/game/render/domain521.glsl#L4544), [hung2](src/desktop/game/render/domain521.glsl#L4013), [i](src/desktop/game/render/domain521.glsl#L1467), [id](src/desktop/game/render/domain521.glsl#L188)
- [illum](src/desktop/game/render/domain521.glsl#L1107), [inGlass](src/desktop/game/render/domain521.glsl#L1648), [index](src/desktop/game/render/domain521.glsl#L4345), [influence](src/desktop/game/render/domain521.glsl#L4329), [ink](src/desktop/game/render/domain521.glsl#L4034), [inner](src/desktop/game/render/domain521.glsl#L2290), [inside](src/desktop/game/render/domain521.glsl#L2236), [interior176](src/desktop/game/render/domain521.glsl#L3916), [interior](src/desktop/game/render/domain521.glsl#L2437), [inv](src/desktop/game/render/domain521.glsl#L238)
- [inward](src/desktop/game/render/domain521.glsl#L4511), [ior](src/desktop/game/render/domain521.glsl#L2342), [item](src/desktop/game/render/domain521.glsl#L1933), [ivory](src/desktop/game/render/domain521.glsl#L1367), [ix](src/desktop/game/render/domain521.glsl#L1665), [jambDist](src/desktop/game/render/domain521.glsl#L3790), [jamb](src/desktop/game/render/domain521.glsl#L3369), [jn](src/desktop/game/render/domain521.glsl#L2477), [join](src/desktop/game/render/domain521.glsl#L2731), [k](src/desktop/game/render/domain521.glsl#L197)
- [key145](src/desktop/game/render/domain521.glsl#L4252), [key](src/desktop/game/render/domain521.glsl#L62), [kitchenTile](src/desktop/game/render/domain521.glsl#L410), [l](src/desktop/game/render/domain521.glsl#L811), [lace](src/desktop/game/render/domain521.glsl#L2495), [lake](src/desktop/game/render/domain521.glsl#L707), [lampBase](src/desktop/game/render/domain521.glsl#L3726), [lampIndex](src/desktop/game/render/domain521.glsl#L4306), [lamp](src/desktop/game/render/domain521.glsl#L1055), [lane49](src/desktop/game/render/domain521.glsl#L3129)
- [lane](src/desktop/game/render/domain521.glsl#L1667), [largeRoom](src/desktop/game/render/domain521.glsl#L3197), [latch](src/desktop/game/render/domain521.glsl#L871), [lateral](src/desktop/game/render/domain521.glsl#L251), [latteFoam](src/desktop/game/render/domain521.glsl#L1358), [latteHeart](src/desktop/game/render/domain521.glsl#L1351), [latteInk](src/desktop/game/render/domain521.glsl#L1347), [latteOval](src/desktop/game/render/domain521.glsl#L1348), [leaf](src/desktop/game/render/domain521.glsl#L3641), [ledPos](src/desktop/game/render/domain521.glsl#L4307)
- [led](src/desktop/game/render/domain521.glsl#L1308), [left](src/desktop/game/render/domain521.glsl#L956), [legacy](src/desktop/game/render/domain521.glsl#L3784), [legs](src/desktop/game/render/domain521.glsl#L754), [lens](src/desktop/game/render/domain521.glsl#L1334), [level](src/desktop/game/render/domain521.glsl#L1816), [lever](src/desktop/game/render/domain521.glsl#L3092), [li](src/desktop/game/render/domain521.glsl#L1657), [life](src/desktop/game/render/domain521.glsl#L1427), [light178](src/desktop/game/render/domain521.glsl#L2526)
- [light98](src/desktop/game/render/domain521.glsl#L4081), [lightDir](src/desktop/game/render/domain521.glsl#L1828), [lightLine](src/desktop/game/render/domain521.glsl#L2386), [light](src/desktop/game/render/domain521.glsl#L1181), [limit](src/desktop/game/render/domain521.glsl#L479), [lineIntegral](src/desktop/game/render/domain521.glsl#L1121), [line](src/desktop/game/render/domain521.glsl#L585), [linenGrad](src/desktop/game/render/domain521.glsl#L418), [linen](src/desktop/game/render/domain521.glsl#L415), [liner](src/desktop/game/render/domain521.glsl#L1554)
- [linger](src/desktop/game/render/domain521.glsl#L1433), [lint](src/desktop/game/render/domain521.glsl#L2279), [lipDark](src/desktop/game/render/domain521.glsl#L2387), [lip](src/desktop/game/render/domain521.glsl#L1976), [liquidBase](src/desktop/game/render/domain521.glsl#L2357), [liquidMeniscus](src/desktop/game/render/domain521.glsl#L2248), [liquidPlane106](src/desktop/game/render/domain521.glsl#L243), [liquidTone](src/desktop/game/render/domain521.glsl#L2364), [liquid](src/desktop/game/render/domain521.glsl#L2242), [lit](src/desktop/game/render/domain521.glsl#L1432)
- [liveDisplay](src/desktop/game/render/domain521.glsl#L3758), [live](src/desktop/game/render/domain521.glsl#L2494), [livingLight](src/desktop/game/render/domain521.glsl#L54), [lo](src/desktop/game/render/domain521.glsl#L252), [lobe](src/desktop/game/render/domain521.glsl#L1182), [localBounce](src/desktop/game/render/domain521.glsl#L3454), [localDisplay](src/desktop/game/render/domain521.glsl#L3757), [localLight](src/desktop/game/render/domain521.glsl#L4117), [localLivingLight](src/desktop/game/render/domain521.glsl#L893), [local](src/desktop/game/render/domain521.glsl#L3740)
- [lockScreen](src/desktop/game/render/domain521.glsl#L2087), [longitudinal](src/desktop/game/render/domain521.glsl#L4353), [loungeRug](src/desktop/game/render/domain521.glsl#L591), [lowLight](src/desktop/game/render/domain521.glsl#L2400), [low](src/desktop/game/render/domain521.glsl#L1590), [lower176](src/desktop/game/render/domain521.glsl#L3913), [lower258](src/desktop/game/render/domain521.glsl#L3134), [lower](src/desktop/game/render/domain521.glsl#L301), [lum](src/desktop/game/render/domain521.glsl#L3997), [luma](src/desktop/game/render/domain521.glsl#L615)
- [luminance](src/desktop/game/render/domain521.glsl#L3047), [ly](src/desktop/game/render/domain521.glsl#L200), [m](src/desktop/game/render/domain521.glsl#L535), [mainWindowShaft](src/desktop/game/render/domain521.glsl#L1024), [main](src/desktop/game/render/domain521.glsl#L4551), [mapped](src/desktop/game/render/domain521.glsl#L103), [mark](src/desktop/game/render/domain521.glsl#L1336), [masking](src/desktop/game/render/domain521.glsl#L4520), [matContact](src/desktop/game/render/domain521.glsl#L3990), [matEdge](src/desktop/game/render/domain521.glsl#L3989)
- [md](src/desktop/game/render/domain521.glsl#L3805), [meniscus](src/desktop/game/render/domain521.glsl#L1830), [micro49](src/desktop/game/render/domain521.glsl#L1501), [mild](src/desktop/game/render/domain521.glsl#L1738), [milk](src/desktop/game/render/domain521.glsl#L1374), [mineral](src/desktop/game/render/domain521.glsl#L688), [minuteOfDay](src/desktop/game/render/domain521.glsl#L2157), [mixEdge](src/desktop/game/render/domain521.glsl#L3403), [modeAt](src/desktop/game/render/domain521.glsl#L1328), [modePilot](src/desktop/game/render/domain521.glsl#L1329)
- [monster102](src/desktop/game/render/domain521.glsl#L1937), [monster](src/desktop/game/render/domain521.glsl#L4425), [morningWarmth](src/desktop/game/render/domain521.glsl#L422), [mottling](src/desktop/game/render/domain521.glsl#L2898), [movingBathMetal209](src/desktop/game/render/domain521.glsl#L3066), [n](src/desktop/game/render/domain521.glsl#L1641), [nap](src/desktop/game/render/domain521.glsl#L4129), [narrow](src/desktop/game/render/domain521.glsl#L3857), [nd](src/desktop/game/render/domain521.glsl#L38), [ndc](src/desktop/game/render/domain521.glsl#L438)
- [nearBank](src/desktop/game/render/domain521.glsl#L595), [nearFade](src/desktop/game/render/domain521.glsl#L4118), [nearP](src/desktop/game/render/domain521.glsl#L182), [nearPane](src/desktop/game/render/domain521.glsl#L70), [nearX](src/desktop/game/render/domain521.glsl#L3238), [nearZ](src/desktop/game/render/domain521.glsl#L3239), [near](src/desktop/game/render/domain521.glsl#L1191), [neckReflection](src/desktop/game/render/domain521.glsl#L2403), [neck](src/desktop/game/render/domain521.glsl#L2399), [nh](src/desktop/game/render/domain521.glsl#L813)
- [night](src/desktop/game/render/domain521.glsl#L2876), [nn](src/desktop/game/render/domain521.glsl#L2909), [norm](src/desktop/game/render/domain521.glsl#L540), [oat](src/desktop/game/render/domain521.glsl#L2697), [occ](src/desktop/game/render/domain521.glsl#L3723), [off](src/desktop/game/render/domain521.glsl#L1621), [offset](src/desktop/game/render/domain521.glsl#L505), [oil](src/desktop/game/render/domain521.glsl#L4096), [oldD182](src/desktop/game/render/domain521.glsl#L3968), [oldP182](src/desktop/game/render/domain521.glsl#L3967)
- [oldPost](src/desktop/game/render/domain521.glsl#L3783), [on](src/desktop/game/render/domain521.glsl#L1558), [opacity](src/desktop/game/render/domain521.glsl#L1703), [opalY](src/desktop/game/render/domain521.glsl#L3599), [opal](src/desktop/game/render/domain521.glsl#L2041), [openCone](src/desktop/game/render/domain521.glsl#L1574), [open](src/desktop/game/render/domain521.glsl#L1212), [opened](src/desktop/game/render/domain521.glsl#L271), [opening](src/desktop/game/render/domain521.glsl#L55), [opticalAbsorb](src/desktop/game/render/domain521.glsl#L2362)
- [opticalBowl2](src/desktop/game/render/domain521.glsl#L3082), [opticalTap2](src/desktop/game/render/domain521.glsl#L3081), [optical](src/desktop/game/render/domain521.glsl#L1522), [osWallpaper](src/desktop/game/render/domain521.glsl#L692), [outline](src/desktop/game/render/domain521.glsl#L4176), [outsideRain](src/desktop/game/render/domain521.glsl#L175), [outside](src/desktop/game/render/domain521.glsl#L1589), [outward](src/desktop/game/render/domain521.glsl#L2448), [oven79Bar](src/desktop/game/render/domain521.glsl#L1257), [oven79Digit](src/desktop/game/render/domain521.glsl#L1274)
- [oven79Mask](src/desktop/game/render/domain521.glsl#L1262), [oven79Screen](src/desktop/game/render/domain521.glsl#L1286), [over](src/desktop/game/render/domain521.glsl#L3039), [overheadBlock](src/desktop/game/render/domain521.glsl#L3289), [overheadReceiver](src/desktop/game/render/domain521.glsl#L3452), [p182](src/desktop/game/render/domain521.glsl#L3831), [p](src/desktop/game/render/domain521.glsl#L441), [pa](src/desktop/game/render/domain521.glsl#L3808), [pad](src/desktop/game/render/domain521.glsl#L3741), [painted](src/desktop/game/render/domain521.glsl#L4074)
- [palm](src/desktop/game/render/domain521.glsl#L4051), [panScan](src/desktop/game/render/domain521.glsl#L4094), [paneGloss](src/desktop/game/render/domain521.glsl#L3347), [paneHit](src/desktop/game/render/domain521.glsl#L2108), [paneRain](src/desktop/game/render/domain521.glsl#L186), [pane](src/desktop/game/render/domain521.glsl#L578), [panel](src/desktop/game/render/domain521.glsl#L1620), [panorama](src/desktop/game/render/domain521.glsl#L22), [paper](src/desktop/game/render/domain521.glsl#L2847), [partitionEdge101](src/desktop/game/render/domain521.glsl#L3648)
- [passage](src/desktop/game/render/domain521.glsl#L3525), [patch](src/desktop/game/render/domain521.glsl#L1498), [pathWet](src/desktop/game/render/domain521.glsl#L2347), [path](src/desktop/game/render/domain521.glsl#L2348), [paused](src/desktop/game/render/domain521.glsl#L1289), [pb](src/desktop/game/render/domain521.glsl#L3809), [peak](src/desktop/game/render/domain521.glsl#L2541), [pendant](src/desktop/game/render/domain521.glsl#L36), [penumbra](src/desktop/game/render/domain521.glsl#L27), [perimeterShade](src/desktop/game/render/domain521.glsl#L3657)
- [phase](src/desktop/game/render/domain521.glsl#L483), [phoneSlot](src/desktop/game/render/domain521.glsl#L4172), [pictureOn](src/desktop/game/render/domain521.glsl#L2169), [picture](src/desktop/game/render/domain521.glsl#L2144), [pile166](src/desktop/game/render/domain521.glsl#L2931), [pile222](src/desktop/game/render/domain521.glsl#L3118), [pile](src/desktop/game/render/domain521.glsl#L2953), [pitch](src/desktop/game/render/domain521.glsl#L2830), [pixel](src/desktop/game/render/domain521.glsl#L110), [plaid](src/desktop/game/render/domain521.glsl#L2984)
- [plane](src/desktop/game/render/domain521.glsl#L249), [planted](src/desktop/game/render/domain521.glsl#L3712), [plaster](src/desktop/game/render/domain521.glsl#L2850), [pleat](src/desktop/game/render/domain521.glsl#L4292), [plume](src/desktop/game/render/domain521.glsl#L1069), [pocketWindow](src/desktop/game/render/domain521.glsl#L952), [pointLight](src/desktop/game/render/domain521.glsl#L2305), [polished](src/desktop/game/render/domain521.glsl#L3175), [pool](src/desktop/game/render/domain521.glsl#L59), [pore](src/desktop/game/render/domain521.glsl#L1994)
- [portalSurface](src/desktop/game/render/domain521.glsl#L960), [portalWindow](src/desktop/game/render/domain521.glsl#L944), [pos](src/desktop/game/render/domain521.glsl#L481), [post](src/desktop/game/render/domain521.glsl#L766), [pot182](src/desktop/game/render/domain521.glsl#L3975), [pot](src/desktop/game/render/domain521.glsl#L4297), [power](src/desktop/game/render/domain521.glsl#L58), [prepBoard178](src/desktop/game/render/domain521.glsl#L4196), [pressure258](src/desktop/game/render/domain521.glsl#L1870), [printed](src/desktop/game/render/domain521.glsl#L4428)
- [probe](src/desktop/game/render/domain521.glsl#L1236), [programSeconds](src/desktop/game/render/domain521.glsl#L1291), [projectedSun](src/desktop/game/render/domain521.glsl#L3304), [projected](src/desktop/game/render/domain521.glsl#L436), [pulse](src/desktop/game/render/domain521.glsl#L4178), [pulses](src/desktop/game/render/domain521.glsl#L1810), [px](src/desktop/game/render/domain521.glsl#L2565), [q176](src/desktop/game/render/domain521.glsl#L3888), [q180](src/desktop/game/render/domain521.glsl#L3219), [q](src/desktop/game/render/domain521.glsl#L276)
- [quartzWhite209](src/desktop/game/render/domain521.glsl#L3111), [r2](src/desktop/game/render/domain521.glsl#L37), [r49](src/desktop/game/render/domain521.glsl#L1077), [r](src/desktop/game/render/domain521.glsl#L831), [rackDx181](src/desktop/game/render/domain521.glsl#L4189), [rackFeet](src/desktop/game/render/domain521.glsl#L3567), [rack](src/desktop/game/render/domain521.glsl#L366), [rad](src/desktop/game/render/domain521.glsl#L1508), [radial](src/desktop/game/render/domain521.glsl#L1989), [radius](src/desktop/game/render/domain521.glsl#L193)
- [rainHash](src/desktop/game/render/domain521.glsl#L163), [rainLayer](src/desktop/game/render/domain521.glsl#L164), [rainy](src/desktop/game/render/domain521.glsl#L3048), [rand](src/desktop/game/render/domain521.glsl#L829), [rate](src/desktop/game/render/domain521.glsl#L3098), [ratioStep](src/desktop/game/render/domain521.glsl#L525), [ratio](src/desktop/game/render/domain521.glsl#L524), [rawPeak](src/desktop/game/render/domain521.glsl#L4469), [rayUp](src/desktop/game/render/domain521.glsl#L2346), [ray](src/desktop/game/render/domain521.glsl#L176)
- [rd](src/desktop/game/render/domain521.glsl#L1227), [reach](src/desktop/game/render/domain521.glsl#L24), [readable](src/desktop/game/render/domain521.glsl#L2184), [real49](src/desktop/game/render/domain521.glsl#L1725), [rearFlat](src/desktop/game/render/domain521.glsl#L1942), [receiver](src/desktop/game/render/domain521.glsl#L3373), [refView](src/desktop/game/render/domain521.glsl#L1815), [reference](src/desktop/game/render/domain521.glsl#L3998), [reflectedMix](src/desktop/game/render/domain521.glsl#L2369), [reflectedSun](src/desktop/game/render/domain521.glsl#L3358)
- [reflected](src/desktop/game/render/domain521.glsl#L1734), [reflection](src/desktop/game/render/domain521.glsl#L708), [region176](src/desktop/game/render/domain521.glsl#L3890), [region182](src/desktop/game/render/domain521.glsl#L3832), [remain](src/desktop/game/render/domain521.glsl#L1292), [removedCup180](src/desktop/game/render/domain521.glsl#L3227), [repair182](src/desktop/game/render/domain521.glsl#L3969), [response](src/desktop/game/render/domain521.glsl#L816), [rest](src/desktop/game/render/domain521.glsl#L3588), [result192](src/desktop/game/render/domain521.glsl#L845)
- [result](src/desktop/game/render/domain521.glsl#L983), [returnLight](src/desktop/game/render/domain521.glsl#L2101), [revealPlaster](src/desktop/game/render/domain521.glsl#L3381), [rfrac](src/desktop/game/render/domain521.glsl#L1807), [rgb](src/desktop/game/render/domain521.glsl#L2320), [rib](src/desktop/game/render/domain521.glsl#L2897), [ribbon](src/desktop/game/render/domain521.glsl#L2743), [ridge](src/desktop/game/render/domain521.glsl#L702), [ridges](src/desktop/game/render/domain521.glsl#L4449), [right](src/desktop/game/render/domain521.glsl#L1294)
- [rim](src/desktop/game/render/domain521.glsl#L2204), [ring](src/desktop/game/render/domain521.glsl#L833), [ripple](src/desktop/game/render/domain521.glsl#L1709), [rising](src/desktop/game/render/domain521.glsl#L1519), [roofInset](src/desktop/game/render/domain521.glsl#L3198), [roomID](src/desktop/game/render/domain521.glsl#L2798), [roomPower](src/desktop/game/render/domain521.glsl#L14), [roomReflection](src/desktop/game/render/domain521.glsl#L1833), [roomX](src/desktop/game/render/domain521.glsl#L4203), [room](src/desktop/game/render/domain521.glsl#L1543)
- [rough](src/desktop/game/render/domain521.glsl#L3423), [rowA](src/desktop/game/render/domain521.glsl#L635), [rowB](src/desktop/game/render/domain521.glsl#L638), [rowC](src/desktop/game/render/domain521.glsl#L641), [rowSum](src/desktop/game/render/domain521.glsl#L536), [rowWeight](src/desktop/game/render/domain521.glsl#L537), [rowX](src/desktop/game/render/domain521.glsl#L487), [rowY](src/desktop/game/render/domain521.glsl#L488), [row](src/desktop/game/render/domain521.glsl#L1669), [rows](src/desktop/game/render/domain521.glsl#L549)
- [rr](src/desktop/game/render/domain521.glsl#L1361), [rstrip](src/desktop/game/render/domain521.glsl#L4437), [rtc](src/desktop/game/render/domain521.glsl#L1290), [rugContact](src/desktop/game/render/domain521.glsl#L3258), [run](src/desktop/game/render/domain521.glsl#L1287), [runner](src/desktop/game/render/domain521.glsl#L4519), [rw](src/desktop/game/render/domain521.glsl#L455), [rx](src/desktop/game/render/domain521.glsl#L452), [ry](src/desktop/game/render/domain521.glsl#L453), [rz](src/desktop/game/render/domain521.glsl#L454)
- [s](src/desktop/game/render/domain521.glsl#L304), [sampleAt](src/desktop/game/render/domain521.glsl#L3392), [sampleTone](src/desktop/game/render/domain521.glsl#L3995), [sampledUV](src/desktop/game/render/domain521.glsl#L670), [sashFrame](src/desktop/game/render/domain521.glsl#L565), [sashOpening](src/desktop/game/render/domain521.glsl#L569), [satinPull](src/desktop/game/render/domain521.glsl#L3141), [saucer176](src/desktop/game/render/domain521.glsl#L3924), [scale](src/desktop/game/render/domain521.glsl#L2722), [scan](src/desktop/game/render/domain521.glsl#L4079)
- [screenBrightness](src/desktop/game/render/domain521.glsl#L2154), [sd](src/desktop/game/render/domain521.glsl#L4312), [sdf](src/desktop/game/render/domain521.glsl#L724), [seam](src/desktop/game/render/domain521.glsl#L678), [seatHit](src/desktop/game/render/domain521.glsl#L2133), [seat](src/desktop/game/render/domain521.glsl#L793), [seed](src/desktop/game/render/domain521.glsl#L1888), [select](src/desktop/game/render/domain521.glsl#L1673), [selected](src/desktop/game/render/domain521.glsl#L1143), [sensor](src/desktop/game/render/domain521.glsl#L3512)
- [sewn](src/desktop/game/render/domain521.glsl#L2694), [shade](src/desktop/game/render/domain521.glsl#L749), [shadowTile](src/desktop/game/render/domain521.glsl#L434), [shadow](src/desktop/game/render/domain521.glsl#L369), [shaft](src/desktop/game/render/domain521.glsl#L3355), [shape](src/desktop/game/render/domain521.glsl#L1765), [sheen](src/desktop/game/render/domain521.glsl#L195), [sheets](src/desktop/game/render/domain521.glsl#L2893), [shelf176](src/desktop/game/render/domain521.glsl#L3920), [shelfFoot](src/desktop/game/render/domain521.glsl#L3811)
- [shelf](src/desktop/game/render/domain521.glsl#L363), [shelves](src/desktop/game/render/domain521.glsl#L1565), [shimmer](src/desktop/game/render/domain521.glsl#L1899), [shine](src/desktop/game/render/domain521.glsl#L803), [shoe157](src/desktop/game/render/domain521.glsl#L3014), [shoe](src/desktop/game/render/domain521.glsl#L3705), [shoes](src/desktop/game/render/domain521.glsl#L3711), [shortPath](src/desktop/game/render/domain521.glsl#L2358), [shoulder](src/desktop/game/render/domain521.glsl#L2307), [side176](src/desktop/game/render/domain521.glsl#L3874)
- [side222](src/desktop/game/render/domain521.glsl#L3123), [sideBand](src/desktop/game/render/domain521.glsl#L3269), [sideContact](src/desktop/game/render/domain521.glsl#L3270), [sideGlare](src/desktop/game/render/domain521.glsl#L2181), [sideNormal](src/desktop/game/render/domain521.glsl#L2309), [sideSpan](src/desktop/game/render/domain521.glsl#L3268), [sideThrough](src/desktop/game/render/domain521.glsl#L2363), [side](src/desktop/game/render/domain521.glsl#L277), [sideseam](src/desktop/game/render/domain521.glsl#L2638), [sigma](src/desktop/game/render/domain521.glsl#L519)
- [silhouette](src/desktop/game/render/domain521.glsl#L3691), [silk](src/desktop/game/render/domain521.glsl#L3099), [sinkEdge176](src/desktop/game/render/domain521.glsl#L3889), [site182](src/desktop/game/render/domain521.glsl#L3978), [site](src/desktop/game/render/domain521.glsl#L372), [size49](src/desktop/game/render/domain521.glsl#L1674), [size](src/desktop/game/render/domain521.glsl#L100), [skyLevel](src/desktop/game/render/domain521.glsl#L433), [sky](src/desktop/game/render/domain521.glsl#L73), [slopeLight](src/desktop/game/render/domain521.glsl#L1823)
- [slope](src/desktop/game/render/domain521.glsl#L458), [slot](src/desktop/game/render/domain521.glsl#L4168), [smoked](src/desktop/game/render/domain521.glsl#L2278), [soaked](src/desktop/game/render/domain521.glsl#L1825), [soapFilm](src/desktop/game/render/domain521.glsl#L825), [sofa](src/desktop/game/render/domain521.glsl#L2137), [softContact158](src/desktop/game/render/domain521.glsl#L739), [soft](src/desktop/game/render/domain521.glsl#L377), [soleShadow](src/desktop/game/render/domain521.glsl#L727), [sole](src/desktop/game/render/domain521.glsl#L2999)
- [source](src/desktop/game/render/domain521.glsl#L1560), [span](src/desktop/game/render/domain521.glsl#L278), [sparkle](src/desktop/game/render/domain521.glsl#L2505), [spec](src/desktop/game/render/domain521.glsl#L2314), [spillThrough](src/desktop/game/render/domain521.glsl#L3460), [spill](src/desktop/game/render/domain521.glsl#L50), [spin49](src/desktop/game/render/domain521.glsl#L1079), [spiral49](src/desktop/game/render/domain521.glsl#L1078), [spoke](src/desktop/game/render/domain521.glsl#L775), [spot](src/desktop/game/render/domain521.glsl#L1993)
- [spots](src/desktop/game/render/domain521.glsl#L4041), [spray](src/desktop/game/render/domain521.glsl#L1866), [spread176](src/desktop/game/render/domain521.glsl#L3876), [spread](src/desktop/game/render/domain521.glsl#L553), [sq](src/desktop/game/render/domain521.glsl#L4325), [square](src/desktop/game/render/domain521.glsl#L4416), [st](src/desktop/game/render/domain521.glsl#L403), [stable](src/desktop/game/render/domain521.glsl#L1426), [stand](src/desktop/game/render/domain521.glsl#L3725), [steam203](src/desktop/game/render/domain521.glsl#L1505)
- [stepLight](src/desktop/game/render/domain521.glsl#L1001), [stillTowel2](src/desktop/game/render/domain521.glsl#L4018), [stitch](src/desktop/game/render/domain521.glsl#L2567), [stitches](src/desktop/game/render/domain521.glsl#L2732), [stone](src/desktop/game/render/domain521.glsl#L1980), [streak](src/desktop/game/render/domain521.glsl#L172), [strength](src/desktop/game/render/domain521.glsl#L1868), [strike](src/desktop/game/render/domain521.glsl#L1651), [strip](src/desktop/game/render/domain521.glsl#L2304), [stripe](src/desktop/game/render/domain521.glsl#L1975)
- [stroke](src/desktop/game/render/domain521.glsl#L2770), [structureCavity](src/desktop/game/render/domain521.glsl#L3215), [structure](src/desktop/game/render/domain521.glsl#L3212), [studioEnergy](src/desktop/game/render/domain521.glsl#L977), [studio](src/desktop/game/render/domain521.glsl#L3449), [sumDistance](src/desktop/game/render/domain521.glsl#L499), [sun](src/desktop/game/render/domain521.glsl#L593), [sunward](src/desktop/game/render/domain521.glsl#L18), [surf](src/desktop/game/render/domain521.glsl#L1814), [surface](src/desktop/game/render/domain521.glsl#L1108)
- [swish](src/desktop/game/render/domain521.glsl#L1913), [t0](src/desktop/game/render/domain521.glsl#L180), [t](src/desktop/game/render/domain521.glsl#L627), [table](src/desktop/game/render/domain521.glsl#L753), [tag](src/desktop/game/render/domain521.glsl#L4407), [tail176](src/desktop/game/render/domain521.glsl#L3907), [tail](src/desktop/game/render/domain521.glsl#L1680), [taper180](src/desktop/game/render/domain521.glsl#L3814), [taper](src/desktop/game/render/domain521.glsl#L1902), [task49](src/desktop/game/render/domain521.glsl#L3428)
- [tc](src/desktop/game/render/domain521.glsl#L2107), [temp](src/desktop/game/render/domain521.glsl#L3090), [tex](src/desktop/game/render/domain521.glsl#L1721), [texelSpan](src/desktop/game/render/domain521.glsl#L2735), [thick](src/desktop/game/render/domain521.glsl#L2416), [thin](src/desktop/game/render/domain521.glsl#L1408), [thread](src/desktop/game/render/domain521.glsl#L2644), [threads](src/desktop/game/render/domain521.glsl#L2695), [throat](src/desktop/game/render/domain521.glsl#L1822), [throughColor](src/desktop/game/render/domain521.glsl#L2376)
- [through](src/desktop/game/render/domain521.glsl#L1125), [throwing](src/desktop/game/render/domain521.glsl#L2006), [tight](src/desktop/game/render/domain521.glsl#L1542), [tile49](src/desktop/game/render/domain521.glsl#L3168), [tileSize](src/desktop/game/render/domain521.glsl#L477), [tile](src/desktop/game/render/domain521.glsl#L401), [tint49](src/desktop/game/render/domain521.glsl#L1724), [tintWater](src/desktop/game/render/domain521.glsl#L1060), [tint](src/desktop/game/render/domain521.glsl#L4238), [tip](src/desktop/game/render/domain521.glsl#L2771)
- [toCeiling](src/desktop/game/render/domain521.glsl#L3294), [toPane](src/desktop/game/render/domain521.glsl#L3295), [toast](src/desktop/game/render/domain521.glsl#L1996), [toe176](src/desktop/game/render/domain521.glsl#L3952), [toiletWhite209](src/desktop/game/render/domain521.glsl#L3109), [toneZone172](src/desktop/game/render/domain521.glsl#L4484), [topTape](src/desktop/game/render/domain521.glsl#L2637), [top](src/desktop/game/render/domain521.glsl#L1940), [towerSide182](src/desktop/game/render/domain521.glsl#L3827), [tower](src/desktop/game/render/domain521.glsl#L3308)
- [tp](src/desktop/game/render/domain521.glsl#L2106), [track](src/desktop/game/render/domain521.glsl#L1339), [trail](src/desktop/game/render/domain521.glsl#L201), [transmissionBeer](src/desktop/game/render/domain521.glsl#L2361), [transmission](src/desktop/game/render/domain521.glsl#L2316), [transmitted](src/desktop/game/render/domain521.glsl#L2246), [transportBounceLite](src/desktop/game/render/domain521.glsl#L1177), [transportBounce](src/desktop/game/render/domain521.glsl#L1185), [transportBounds](src/desktop/game/render/domain521.glsl#L1136), [transportFloor](src/desktop/game/render/domain521.glsl#L1142)
- [transportHallPane](src/desktop/game/render/domain521.glsl#L1211), [transportIncident](src/desktop/game/render/domain521.glsl#L1160), [transportProbe](src/desktop/game/render/domain521.glsl#L1222), [transportRect](src/desktop/game/render/domain521.glsl#L1207), [transportRoom](src/desktop/game/render/domain521.glsl#L3469), [transportSky](src/desktop/game/render/domain521.glsl#L1156), [transportWall](src/desktop/game/render/domain521.glsl#L1149), [transportZone](src/desktop/game/render/domain521.glsl#L1133), [travel](src/desktop/game/render/domain521.glsl#L1228), [travelling](src/desktop/game/render/domain521.glsl#L1831)
- [trayY](src/desktop/game/render/domain521.glsl#L3589), [trim](src/desktop/game/render/domain521.glsl#L1448), [tubWhite209](src/desktop/game/render/domain521.glsl#L3107), [tvColor](src/desktop/game/render/domain521.glsl#L109), [twill157](src/desktop/game/render/domain521.glsl#L3010), [twill](src/desktop/game/render/domain521.glsl#L2559), [u](src/desktop/game/render/domain521.glsl#L1379), [up](src/desktop/game/render/domain521.glsl#L2330), [upper176](src/desktop/game/render/domain521.glsl#L3914), [upperRoof](src/desktop/game/render/domain521.glsl#L3205)
- [upperWall](src/desktop/game/render/domain521.glsl#L3208), [upper](src/desktop/game/render/domain521.glsl#L909), [upright](src/desktop/game/render/domain521.glsl#L2085), [uvArt](src/desktop/game/render/domain521.glsl#L621), [uvCold](src/desktop/game/render/domain521.glsl#L1440), [ux](src/desktop/game/render/domain521.glsl#L1951), [v](src/desktop/game/render/domain521.glsl#L29), [valley](src/desktop/game/render/domain521.glsl#L2683), [valueOf](src/desktop/game/render/domain521.glsl#L414), [variance49](src/desktop/game/render/domain521.glsl#L1861)
- [variance](src/desktop/game/render/domain521.glsl#L3422), [vein](src/desktop/game/render/domain521.glsl#L2896), [verticalPlaster](src/desktop/game/render/domain521.glsl#L3232), [vertical](src/desktop/game/render/domain521.glsl#L279), [viewSpec](src/desktop/game/render/domain521.glsl#L4463), [view](src/desktop/game/render/domain521.glsl#L1802), [visibleLine](src/desktop/game/render/domain521.glsl#L2384), [visibleNeck](src/desktop/game/render/domain521.glsl#L2402), [visible](src/desktop/game/render/domain521.glsl#L1623), [vv](src/desktop/game/render/domain521.glsl#L1510)
- [w0](src/desktop/game/render/domain521.glsl#L523), [w12](src/desktop/game/render/domain521.glsl#L633), [w1](src/desktop/game/render/domain521.glsl#L526), [w2](src/desktop/game/render/domain521.glsl#L527), [w3](src/desktop/game/render/domain521.glsl#L528), [w](src/desktop/game/render/domain521.glsl#L1382), [wall182](src/desktop/game/render/domain521.glsl#L3970), [wallDist](src/desktop/game/render/domain521.glsl#L907), [wallEdge](src/desktop/game/render/domain521.glsl#L3634), [wallMask](src/desktop/game/render/domain521.glsl#L2350)
- [wallPlane](src/desktop/game/render/domain521.glsl#L3207), [wallTone](src/desktop/game/render/domain521.glsl#L4157), [wallTrimMask](src/desktop/game/render/domain521.glsl#L3367), [wallWeight](src/desktop/game/render/domain521.glsl#L1200), [wallY](src/desktop/game/render/domain521.glsl#L2786), [wall](src/desktop/game/render/domain521.glsl#L1046), [wardrobeLocalZ](src/desktop/game/render/domain521.glsl#L3513), [wardrobeRightBay](src/desktop/game/render/domain521.glsl#L3510), [warmDay264](src/desktop/game/render/domain521.glsl#L2529), [warmSet2](src/desktop/game/render/domain521.glsl#L4012)
- [warm](src/desktop/game/render/domain521.glsl#L57), [warp](src/desktop/game/render/domain521.glsl#L2758), [wash](src/desktop/game/render/domain521.glsl#L3677), [water](src/desktop/game/render/domain521.glsl#L706), [wave](src/desktop/game/render/domain521.glsl#L1090), [waves49](src/desktop/game/render/domain521.glsl#L2748), [wcHeightFetch371](src/desktop/game/render/domain521.glsl#L1458), [wcRadiusFetch371](src/desktop/game/render/domain521.glsl#L1461), [wcRim258](src/desktop/game/render/domain521.glsl#L1465), [wd](src/desktop/game/render/domain521.glsl#L4217)
- [weak](src/desktop/game/render/domain521.glsl#L1811), [weave](src/desktop/game/render/domain521.glsl#L2558), [weight](src/desktop/game/render/domain521.glsl#L3736), [weights](src/desktop/game/render/domain521.glsl#L2910), [westBedroomPlaster172](src/desktop/game/render/domain521.glsl#L4479), [wet258](src/desktop/game/render/domain521.glsl#L3135), [wetAlpha](src/desktop/game/render/domain521.glsl#L2368), [wetRayFraction106](src/desktop/game/render/domain521.glsl#L261), [wetRgb](src/desktop/game/render/domain521.glsl#L2370), [wet](src/desktop/game/render/domain521.glsl#L1538)
- [wetted](src/desktop/game/render/domain521.glsl#L2353), [width](src/desktop/game/render/domain521.glsl#L734), [windowBlock](src/desktop/game/render/domain521.glsl#L3290), [windowGlare](src/desktop/game/render/domain521.glsl#L2182), [windowImage](src/desktop/game/render/domain521.glsl#L573), [windowLight](src/desktop/game/render/domain521.glsl#L1800), [wipeMask203](src/desktop/game/render/domain521.glsl#L1483), [wipe](src/desktop/game/render/domain521.glsl#L1490), [wisps](src/desktop/game/render/domain521.glsl#L2579), [wood](src/desktop/game/render/domain521.glsl#L2616)
- [workbenchMat180](src/desktop/game/render/domain521.glsl#L3222), [workbenchTop180](src/desktop/game/render/domain521.glsl#L3220), [woven](src/desktop/game/render/domain521.glsl#L2601), [wrapScale](src/desktop/game/render/domain521.glsl#L1953), [wrap](src/desktop/game/render/domain521.glsl#L3482), [wrinkles](src/desktop/game/render/domain521.glsl#L1363), [writeEdge](src/desktop/game/render/domain521.glsl#L1405), [wt](src/desktop/game/render/domain521.glsl#L4521), [wtail](src/desktop/game/render/domain521.glsl#L529), [wx](src/desktop/game/render/domain521.glsl#L446)
- [wy](src/desktop/game/render/domain521.glsl#L447), [x2](src/desktop/game/render/domain521.glsl#L1353), [x](src/desktop/game/render/domain521.glsl#L169), [xy](src/desktop/game/render/domain521.glsl#L1443), [y](src/desktop/game/render/domain521.glsl#L246), [yarn153](src/desktop/game/render/domain521.glsl#L2965), [yarn](src/desktop/game/render/domain521.glsl#L2937), [yface](src/desktop/game/render/domain521.glsl#L1231), [ygate](src/desktop/game/render/domain521.glsl#L1618), [yrun](src/desktop/game/render/domain521.glsl#L1650)
- [yy](src/desktop/game/render/domain521.glsl#L170), [z0](src/desktop/game/render/domain521.glsl#L3515), [zScale](src/desktop/game/render/domain521.glsl#L489), [z](src/desktop/game/render/domain521.glsl#L448), [zenith](src/desktop/game/render/domain521.glsl#L2874), [zgate](src/desktop/game/render/domain521.glsl#L1616), [zrun](src/desktop/game/render/domain521.glsl#L1649)

</details>

<details>
<summary>src/desktop/game/render/domain521.rs</summary>

**New name**

- [Arm](src/desktop/game/render/domain521.rs#L115), [Witness](src/desktop/game/render/domain521.rs#L12), [begin](src/desktop/game/render/domain521.rs#L117), [cert\_a](src/desktop/game/render/domain521.rs#L31), [cert\_b](src/desktop/game/render/domain521.rs#L58), [detach](src/desktop/game/render/domain521.rs#L110), [eligible](src/desktop/game/render/domain521.rs#L88), [enabled](src/desktop/game/render/domain521.rs#L20), [install\_exact](src/desktop/game/render/domain521.rs#L102), [issue](src/desktop/game/render/domain521.rs#L120)
- [link](src/desktop/game/render/domain521.rs#L92), [manual](src/desktop/game/render/domain521.rs#L19), [mesh\_cert](src/desktop/game/render/domain521.rs#L85), [overlaps](src/desktop/game/render/domain521.rs#L29), [quality](src/desktop/game/render/domain521.rs#L26), [sha](src/desktop/game/render/domain521.rs#L30), [take\_witness](src/desktop/game/render/domain521.rs#L28), [test\_select](src/desktop/game/render/domain521.rs#L27)

</details>

<details>
<summary>src/desktop/game/render/draw306.rs</summary>

**New name**

- [Probe](src/desktop/game/render/draw306.rs#L35), [Stamp](src/desktop/game/render/draw306.rs#L33), [Stats367](src/desktop/game/render/draw306.rs#L10), [begin](src/desktop/game/render/draw306.rs#L51), [destroy](src/desktop/game/render/draw306.rs#L159), [draw](src/desktop/game/render/draw306.rs#L60), [enabled](src/desktop/game/render/draw306.rs#L41), [end](src/desktop/game/render/draw306.rs#L90), [poll](src/desktop/game/render/draw306.rs#L96), [ranges](src/desktop/game/render/draw306.rs#L12)
- [select](src/desktop/game/render/draw306.rs#L13)

</details>

<details>
<summary>src/desktop/game/render/drink_return181.glsl</summary>

**New name**

- [a](src/desktop/game/render/drink_return181.glsl#L9), [aa](src/desktop/game/render/drink_return181.glsl#L15), [c](src/desktop/game/render/drink_return181.glsl#L10), [edge](src/desktop/game/render/drink_return181.glsl#L14), [inside](src/desktop/game/render/drink_return181.glsl#L17), [key](src/desktop/game/render/drink_return181.glsl#L18), [outline](src/desktop/game/render/drink_return181.glsl#L16), [plane](src/desktop/game/render/drink_return181.glsl#L4), [q](src/desktop/game/render/drink_return181.glsl#L12), [radius](src/desktop/game/render/drink_return181.glsl#L13)
- [wd](src/desktop/game/render/drink_return181.glsl#L11)

</details>

<details>
<summary>src/desktop/game/render/floor_contact158.glsl</summary>

**New name**

- [a](src/desktop/game/render/floor_contact158.glsl#L38), [at](src/desktop/game/render/floor_contact158.glsl#L9), [chair](src/desktop/game/render/floor_contact158.glsl#L35), [contactFeet158](src/desktop/game/render/floor_contact158.glsl#L8), [d](src/desktop/game/render/floor_contact158.glsl#L4), [dist](src/desktop/game/render/floor_contact158.glsl#L5), [furnitureContact](src/desktop/game/render/floor_contact158.glsl#L12), [legs](src/desktop/game/render/floor_contact158.glsl#L18), [post](src/desktop/game/render/floor_contact158.glsl#L30), [seat](src/desktop/game/render/floor_contact158.glsl#L57)
- [shade](src/desktop/game/render/floor_contact158.glsl#L13), [softContact158](src/desktop/game/render/floor_contact158.glsl#L3), [spoke](src/desktop/game/render/floor_contact158.glsl#L39), [table](src/desktop/game/render/floor_contact158.glsl#L17)

</details>

<details>
<summary>src/desktop/game/render/fridge178.glsl</summary>

**New name**

- [angle](src/desktop/game/render/fridge178.glsl#L9), [apron](src/desktop/game/render/fridge178.glsl#L27), [atten](src/desktop/game/render/fridge178.glsl#L34), [bounce](src/desktop/game/render/fridge178.glsl#L30), [cross](src/desktop/game/render/fridge178.glsl#L28), [d](src/desktop/game/render/fridge178.glsl#L13), [diffuse](src/desktop/game/render/fridge178.glsl#L18), [direct](src/desktop/game/render/fridge178.glsl#L33), [door](src/desktop/game/render/fridge178.glsl#L3), [face](src/desktop/game/render/fridge178.glsl#L15)
- [facing](src/desktop/game/render/fridge178.glsl#L22), [fill](src/desktop/game/render/fridge178.glsl#L45), [fridgeLight178](src/desktop/game/render/fridge178.glsl#L2), [fromLamp](src/desktop/game/render/fridge178.glsl#L29), [frozen](src/desktop/game/render/fridge178.glsl#L5), [gloss](src/desktop/game/render/fridge178.glsl#L16), [liner](src/desktop/game/render/fridge178.glsl#L6), [low](src/desktop/game/render/fridge178.glsl#L42), [on](src/desktop/game/render/fridge178.glsl#L10), [openCone](src/desktop/game/render/fridge178.glsl#L26)
- [outside](src/desktop/game/render/fridge178.glsl#L41), [rack](src/desktop/game/render/fridge178.glsl#L4), [ray](src/desktop/game/render/fridge178.glsl#L14), [shelves](src/desktop/game/render/fridge178.glsl#L17), [soft](src/desktop/game/render/fridge178.glsl#L32), [source](src/desktop/game/render/fridge178.glsl#L12)

</details>

<details>
<summary>src/desktop/game/render/fridge178.rs</summary>

**New name**

- [carriedLight264](src/desktop/game/render/fridge178.rs#L106), [contact101](src/desktop/game/render/fridge178.rs#L58), [contact](src/desktop/game/render/fridge178.rs#L65), [day\_freezer264](src/desktop/game/render/fridge178.rs#L90), [film](src/desktop/game/render/fridge178.rs#L78), [frozenShade](src/desktop/game/render/fridge178.rs#L22), [inject](src/desktop/game/render/fridge178.rs#L7), [led](src/desktop/game/render/fridge178.rs#L67), [lens](src/desktop/game/render/fridge178.rs#L69), [light178](src/desktop/game/render/fridge178.rs#L54)
- [once](src/desktop/game/render/fridge178.rs#L1), [peak](src/desktop/game/render/fridge178.rs#L111), [q](src/desktop/game/render/fridge178.rs#L76), [r](src/desktop/game/render/fridge178.rs#L77), [sheen](src/desktop/game/render/fridge178.rs#L79), [shoulder](src/desktop/game/render/fridge178.rs#L112), [warmDay264](src/desktop/game/render/fridge178.rs#L99)

</details>

<details>
<summary>src/desktop/game/render/fridge_spill186.glsl</summary>

**New name**

- [a](src/desktop/game/render/fridge_spill186.glsl#L20), [at](src/desktop/game/render/fridge_spill186.glsl#L27), [delta](src/desktop/game/render/fridge_spill186.glsl#L11), [det](src/desktop/game/render/fridge_spill186.glsl#L23), [edge](src/desktop/game/render/fridge_spill186.glsl#L15), [fade](src/desktop/game/render/fridge_spill186.glsl#L34), [fridgeCross186](src/desktop/game/render/fridge_spill186.glsl#L4), [fridgeSpill186](src/desktop/game/render/fridge_spill186.glsl#L5), [fromNear](src/desktop/game/render/fridge_spill186.glsl#L14), [lo](src/desktop/game/render/fridge_spill186.glsl#L16)
- [off](src/desktop/game/render/fridge_spill186.glsl#L22), [on](src/desktop/game/render/fridge_spill186.glsl#L8), [panel](src/desktop/game/render/fridge_spill186.glsl#L21), [shadow](src/desktop/game/render/fridge_spill186.glsl#L29), [source](src/desktop/game/render/fridge_spill186.glsl#L10), [spread](src/desktop/game/render/fridge_spill186.glsl#L35), [t](src/desktop/game/render/fridge_spill186.glsl#L12), [through](src/desktop/game/render/fridge_spill186.glsl#L13), [u](src/desktop/game/render/fridge_spill186.glsl#L26), [visible](src/desktop/game/render/fridge_spill186.glsl#L24)
- [y](src/desktop/game/render/fridge_spill186.glsl#L28), [ygate](src/desktop/game/render/fridge_spill186.glsl#L19), [zgate](src/desktop/game/render/fridge_spill186.glsl#L17)

</details>

<details>
<summary>src/desktop/game/render/geometry_weld377.rs</summary>

**New name**

- [Upload](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L55), [actual\_glb\_ordered\_corners](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L131), [assert\_stages](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L49), [check\_final](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L44), [compact](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L57), [key](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L56), [mode](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L8), [prepare](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L105), [raw\_pair\_ok](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L35), [spans](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L90)
- [stage\_ok](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/game/render/geometry_weld377.rs#L41)

</details>

<details>
<summary>src/desktop/game/render/hall_bounds298.rs</summary>

**New name**

- [HallBounds](src/desktop/game/render/hall_bounds298.rs#L78), [State](src/desktop/game/render/hall_bounds298.rs#L50), [create](src/desktop/game/render/hall_bounds298.rs#L93), [d](src/desktop/game/render/hall_bounds298.rs#L43), [destroy](src/desktop/game/render/hall_bounds298.rs#L128), [enabled](src/desktop/game/render/hall_bounds298.rs#L6), [hi](src/desktop/game/render/hall_bounds298.rs#L26), [inject](src/desktop/game/render/hall_bounds298.rs#L12), [lo](src/desktop/game/render/hall_bounds298.rs#L25), [main](src/desktop/game/render/hall_bounds298.rs#L39)
- [program](src/desktop/game/render/hall_bounds298.rs#L80), [q0](src/desktop/game/render/hall_bounds298.rs#L21), [q1](src/desktop/game/render/hall_bounds298.rs#L22), [q2](src/desktop/game/render/hall_bounds298.rs#L23), [q3](src/desktop/game/render/hall_bounds298.rs#L24), [r](src/desktop/game/render/hall_bounds298.rs#L27), [refresh](src/desktop/game/render/hall_bounds298.rs#L111), [requested](src/desktop/game/render/hall_bounds298.rs#L2), [restore](src/desktop/game/render/hall_bounds298.rs#L68), [save](src/desktop/game/render/hall_bounds298.rs#L56)
- [supported](src/desktop/game/render/hall_bounds298.rs#L9)

</details>

<details>
<summary>src/desktop/game/render/kitchen_contacts176.glsl</summary>

**New name**

- [base176](src/desktop/game/render/kitchen_contacts176.glsl#L43), [capped176](src/desktop/game/render/kitchen_contacts176.glsl#L26), [clear176](src/desktop/game/render/kitchen_contacts176.glsl#L34), [contact176](src/desktop/game/render/kitchen_contacts176.glsl#L25), [d176](src/desktop/game/render/kitchen_contacts176.glsl#L9), [edge176](src/desktop/game/render/kitchen_contacts176.glsl#L12), [flat176](src/desktop/game/render/kitchen_contacts176.glsl#L13), [interior176](src/desktop/game/render/kitchen_contacts176.glsl#L50), [lower176](src/desktop/game/render/kitchen_contacts176.glsl#L47), [q176](src/desktop/game/render/kitchen_contacts176.glsl#L22)
- [region176](src/desktop/game/render/kitchen_contacts176.glsl#L24), [saucer176](src/desktop/game/render/kitchen_contacts176.glsl#L58), [shelf176](src/desktop/game/render/kitchen_contacts176.glsl#L54), [side176](src/desktop/game/render/kitchen_contacts176.glsl#L8), [sinkEdge176](src/desktop/game/render/kitchen_contacts176.glsl#L23), [spread176](src/desktop/game/render/kitchen_contacts176.glsl#L10), [tail176](src/desktop/game/render/kitchen_contacts176.glsl#L41), [upper176](src/desktop/game/render/kitchen_contacts176.glsl#L48)

</details>

<details>
<summary>src/desktop/game/render/manual_perf508.rs</summary>

**New name**

- [Pending](src/desktop/game/render/manual_perf508.rs#L35), [Probe](src/desktop/game/render/manual_perf508.rs#L38), [Region](src/desktop/game/render/manual_perf508.rs#L28), [Series](src/desktop/game/render/manual_perf508.rs#L13), [Ticket](src/desktop/game/render/manual_perf508.rs#L36), [acquire](src/desktop/game/render/manual_perf508.rs#L66), [alias\_kind3](src/desktop/game/render/manual_perf508.rs#L105), [alias](src/desktop/game/render/manual_perf508.rs#L100), [begin](src/desktop/game/render/manual_perf508.rs#L75), [destroy](src/desktop/game/render/manual_perf508.rs#L128)
- [drain](src/desktop/game/render/manual_perf508.rs#L44), [end](src/desktop/game/render/manual_perf508.rs#L108), [put](src/desktop/game/render/manual_perf508.rs#L15), [report](src/desktop/game/render/manual_perf508.rs#L120), [summary](src/desktop/game/render/manual_perf508.rs#L16)

</details>

<details>
<summary>src/desktop/game/render/niche_floor176.glsl</summary>

**New name**

- [allowed176](src/desktop/game/render/niche_floor176.glsl#L13), [fringe176](src/desktop/game/render/niche_floor176.glsl#L8), [gap176](src/desktop/game/render/niche_floor176.glsl#L11), [toe176](src/desktop/game/render/niche_floor176.glsl#L12)

</details>

<details>
<summary>src/desktop/game/render/ordinary478_guard.rs</summary>

**New name**

- [Depth561Pin](src/desktop/game/render/ordinary478_guard.rs#L809), [Family559Pin](src/desktop/game/render/ordinary478_guard.rs#L784), [ProofPin](src/desktop/game/render/ordinary478_guard.rs#L19), [Trial](src/desktop/game/render/ordinary478_guard.rs#L21), [adjacent](src/desktop/game/render/ordinary478_guard.rs#L48), [allowed\_profile](src/desktop/game/render/ordinary478_guard.rs#L80), [approved\_regions](src/desktop/game/render/ordinary478_guard.rs#L647), [bath555\_allowed](src/desktop/game/render/ordinary478_guard.rs#L696), [bath574\_allowed](src/desktop/game/render/ordinary478_guard.rs#L854), [bath580\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L871)
- [bath580\_validate\_startup](src/desktop/game/render/ordinary478_guard.rs#L872), [bath583\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1005), [bath583\_validate\_startup](src/desktop/game/render/ordinary478_guard.rs#L1006), [bath590\_entry\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1136), [bath592\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1213), [bath593\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1261), [bath595\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1324), [bath597\_cache\_pin](src/desktop/game/render/ordinary478_guard.rs#L1429), [bath597\_capture\_requested](src/desktop/game/render/ordinary478_guard.rs#L1378), [bath597\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1387)
- [bounded\_read](src/desktop/game/render/ordinary478_guard.rs#L57), [check](src/desktop/game/render/ordinary478_guard.rs#L676), [corridor553\_allowed](src/desktop/game/render/ordinary478_guard.rs#L673), [depth561\_seed\_admitted](src/desktop/game/render/ordinary478_guard.rs#L818), [direct563\_allowed](src/desktop/game/render/ordinary478_guard.rs#L836), [domain521\_evidence](src/desktop/game/render/ordinary478_guard.rs#L221), [domain521\_manual\_allowed](src/desktop/game/render/ordinary478_guard.rs#L671), [env\_adjacent](src/desktop/game/render/ordinary478_guard.rs#L54), [family559\_admitted](src/desktop/game/render/ordinary478_guard.rs#L790), [family559\_cache\_pin](src/desktop/game/render/ordinary478_guard.rs#L807)
- [file\_sha](src/desktop/game/render/ordinary478_guard.rs#L67), [get](src/desktop/game/render/ordinary478_guard.rs#L633), [hex\_sha](src/desktop/game/render/ordinary478_guard.rs#L24), [jstr](src/desktop/game/render/ordinary478_guard.rs#L78), [jtrue](src/desktop/game/render/ordinary478_guard.rs#L79), [kitchen556\_allowed](src/desktop/game/render/ordinary478_guard.rs#L717), [lane\_pin](src/desktop/game/render/ordinary478_guard.rs#L645), [lane\_valid](src/desktop/game/render/ordinary478_guard.rs#L89), [mirror558\_allowed](src/desktop/game/render/ordinary478_guard.rs#L749), [mirror558\_cache\_pin](src/desktop/game/render/ordinary478_guard.rs#L748)
- [mirror581\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L936), [mirror581\_validate\_startup](src/desktop/game/render/ordinary478_guard.rs#L937), [mirror589\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1067), [mirror589\_validate\_startup](src/desktop/game/render/ordinary478_guard.rs#L1068), [mirror598\_cache\_pin](src/desktop/game/render/ordinary478_guard.rs#L1458), [mirror598\_capture\_requested](src/desktop/game/render/ordinary478_guard.rs#L1439), [mirror598\_prevalidated](src/desktop/game/render/ordinary478_guard.rs#L1445), [mode](src/desktop/game/render/ordinary478_guard.rs#L640), [owned\_slot](src/desktop/game/render/ordinary478_guard.rs#L37), [pack494\_mode](src/desktop/game/render/ordinary478_guard.rs#L662)
- [plain\_root](src/desktop/game/render/ordinary478_guard.rs#L34), [plain](src/desktop/game/render/ordinary478_guard.rs#L31), [profile\_pin\_sha](src/desktop/game/render/ordinary478_guard.rs#L643), [radical501\_manual\_allowed](src/desktop/game/render/ordinary478_guard.rs#L669), [radical501\_proof\_allowed](src/desktop/game/render/ordinary478_guard.rs#L666), [real](src/desktop/game/render/ordinary478_guard.rs#L26), [rear543\_proof](src/desktop/game/render/ordinary478_guard.rs#L257), [rebase551\_allowed](src/desktop/game/render/ordinary478_guard.rs#L638), [receipt](src/desktop/game/render/ordinary478_guard.rs#L99), [region\_scope\_sha](src/desktop/game/render/ordinary478_guard.rs#L650)
- [room\_only547\_allowed](src/desktop/game/render/ordinary478_guard.rs#L637), [route\_pin](src/desktop/game/render/ordinary478_guard.rs#L658), [same\_sha](src/desktop/game/render/ordinary478_guard.rs#L25), [scripted](src/desktop/game/render/ordinary478_guard.rs#L653), [slot\_valid](src/desktop/game/render/ordinary478_guard.rs#L636), [timing\_mode](src/desktop/game/render/ordinary478_guard.rs#L657), [trial551](src/desktop/game/render/ordinary478_guard.rs#L316), [trial](src/desktop/game/render/ordinary478_guard.rs#L355), [warm\_requested](src/desktop/game/render/ordinary478_guard.rs#L642)

</details>

<details>
<summary>src/desktop/game/render/pancake178.glsl</summary>

**New name**

- [a](src/desktop/game/render/pancake178.glsl#L21), [aa](src/desktop/game/render/pancake178.glsl#L11), [bias](src/desktop/game/render/pancake178.glsl#L8), [cell](src/desktop/game/render/pancake178.glsl#L7), [d](src/desktop/game/render/pancake178.glsl#L28), [done](src/desktop/game/render/pancake178.glsl#L4), [edge](src/desktop/game/render/pancake178.glsl#L13), [grade](src/desktop/game/render/pancake178.glsl#L31), [pore](src/desktop/game/render/pancake178.glsl#L10), [q](src/desktop/game/render/pancake178.glsl#L3)
- [r](src/desktop/game/render/pancake178.glsl#L29), [radial](src/desktop/game/render/pancake178.glsl#L5), [ring](src/desktop/game/render/pancake178.glsl#L30), [s](src/desktop/game/render/pancake178.glsl#L6), [spot](src/desktop/game/render/pancake178.glsl#L9), [throwing](src/desktop/game/render/pancake178.glsl#L22), [toast](src/desktop/game/render/pancake178.glsl#L12), [y](src/desktop/game/render/pancake178.glsl#L20)

</details>

<details>
<summary>src/desktop/game/render/perf.rs</summary>

**New name**

- [Probe](src/desktop/game/render/perf.rs#L33), [Report](src/desktop/game/render/perf.rs#L11), [Status](src/desktop/game/render/perf.rs#L26), [Ticket](src/desktop/game/render/perf.rs#L28), [active\_phone\_gate](src/desktop/game/render/perf.rs#L75), [begin](src/desktop/game/render/perf.rs#L109), [destroy](src/desktop/game/render/perf.rs#L204), [end](src/desktop/game/render/perf.rs#L200), [geometry](src/desktop/game/render/perf.rs#L4), [percentile](src/desktop/game/render/perf.rs#L105)
- [reset\_bad\_size276](src/desktop/game/render/perf.rs#L53), [start486](src/desktop/game/render/perf.rs#L67), [start](src/desktop/game/render/perf.rs#L61), [status](src/desktop/game/render/perf.rs#L71)

</details>

<details>
<summary>src/desktop/game/render/phase277.rs</summary>

**New name**

- [Bucket](src/desktop/game/render/phase277.rs#L10), [Probe](src/desktop/game/render/phase277.rs#L39), [Trace](src/desktop/game/render/phase277.rs#L11), [begin](src/desktop/game/render/phase277.rs#L87), [destroy](src/desktop/game/render/phase277.rs#L192), [dynamic440](src/desktop/game/render/phase277.rs#L47), [enabled](src/desktop/game/render/phase277.rs#L52), [end](src/desktop/game/render/phase277.rs#L148), [mark](src/desktop/game/render/phase277.rs#L12), [opaque\_begin](src/desktop/game/render/phase277.rs#L22)
- [opaque\_end](src/desktop/game/render/phase277.rs#L30), [partitions\_roundtrip](src/desktop/game/render/phase277.rs#L250), [poll](src/desktop/game/render/phase277.rs#L155), [report](src/desktop/game/render/phase277.rs#L204), [reset](src/desktop/game/render/phase277.rs#L195), [setting](src/desktop/game/render/phase277.rs#L66), [stride](src/desktop/game/render/phase277.rs#L69), [target](src/desktop/game/render/phase277.rs#L73), [timings](src/desktop/game/render/phase277.rs#L77)

</details>

<details>
<summary>src/desktop/game/render/preshader324.rs</summary>

**New name**

- [add](src/desktop/game/render/preshader324.rs#L77), [clear](src/desktop/game/render/preshader324.rs#L35), [enabled](src/desktop/game/render/preshader324.rs#L58), [inject](src/desktop/game/render/preshader324.rs#L62), [mix](src/desktop/game/render/preshader324.rs#L78), [packet](src/desktop/game/render/preshader324.rs#L79), [scale](src/desktop/game/render/preshader324.rs#L76), [sky](src/desktop/game/render/preshader324.rs#L20), [ss](src/desktop/game/render/preshader324.rs#L73)

</details>

<details>
<summary>src/desktop/game/render/program_cache335.rs</summary>

**New name**

- [Key](src/desktop/game/render/program_cache335.rs#L8), [cache\_dir356](src/desktop/game/render/program_cache335.rs#L20), [digest391](src/desktop/game/render/program_cache335.rs#L10), [key](src/desktop/game/render/program_cache335.rs#L40), [load\_impl541](src/desktop/game/render/program_cache335.rs#L69), [load\_pinned541](src/desktop/game/render/program_cache335.rs#L68), [load](src/desktop/game/render/program_cache335.rs#L67), [preview\_budget356](src/desktop/game/render/program_cache335.rs#L105), [publish356](src/desktop/game/render/program_cache335.rs#L119), [real356](src/desktop/game/render/program_cache335.rs#L11)
- [save](src/desktop/game/render/program_cache335.rs#L84), [valid\_file](src/desktop/game/render/program_cache335.rs#L63)

</details>

<details>
<summary>src/desktop/game/render/renderdoc336.rs</summary>

**New name**

- [GetModuleHandleA](src/desktop/game/render/renderdoc336.rs#L13), [GetProcAddress](src/desktop/game/render/renderdoc336.rs#L14), [observe](src/desktop/game/render/renderdoc336.rs#L4)

</details>

<details>
<summary>src/desktop/game/render/replay_samples371.rs</summary>

**New name**

- [Cert](src/desktop/game/render/replay_samples371.rs#L64), [Frame](src/desktop/game/render/replay_samples371.rs#L177), [Packet](src/desktop/game/render/replay_samples371.rs#L171), [Pending](src/desktop/game/render/replay_samples371.rs#L176), [Probe](src/desktop/game/render/replay_samples371.rs#L179), [State](src/desktop/game/render/replay_samples371.rs#L110), [after\_issue](src/desktop/game/render/replay_samples371.rs#L299), [before\_issue](src/desktop/game/render/replay_samples371.rs#L276), [begin\_frame](src/desktop/game/render/replay_samples371.rs#L253), [cert](src/desktop/game/render/replay_samples371.rs#L87)
- [current\_queries\_clear](src/desktop/game/render/replay_samples371.rs#L41), [enabled](src/desktop/game/render/replay_samples371.rs#L26), [finish\_frame](src/desktop/game/render/replay_samples371.rs#L329), [get](src/desktop/game/render/replay_samples371.rs#L117), [late](src/desktop/game/render/replay_samples371.rs#L305), [noerr](src/desktop/game/render/replay_samples371.rs#L23), [packet](src/desktop/game/render/replay_samples371.rs#L220), [poll](src/desktop/game/render/replay_samples371.rs#L183), [proc](src/desktop/game/render/replay_samples371.rs#L17), [qbo\_free](src/desktop/game/render/replay_samples371.rs#L54)
- [req](src/desktop/game/render/replay_samples371.rs#L22), [safe\_source](src/desktop/game/render/replay_samples371.rs#L65), [uf](src/desktop/game/render/replay_samples371.rs#L164), [ui](src/desktop/game/render/replay_samples371.rs#L161), [uiset](src/desktop/game/render/replay_samples371.rs#L167)

</details>

<details>
<summary>src/desktop/game/render/scaled.rs</summary>

**New name**

- [Cache](src/desktop/game/render/scaled.rs#L237), [Exposure](src/desktop/game/render/scaled.rs#L157), [Key](src/desktop/game/render/scaled.rs#L27), [Restore](src/desktop/game/render/scaled.rs#L123), [Target](src/desktop/game/render/scaled.rs#L30), [allocate](src/desktop/game/render/scaled.rs#L45), [b](src/desktop/game/render/scaled.rs#L94), [begin](src/desktop/game/render/scaled.rs#L247), [c](src/desktop/game/render/scaled.rs#L143), [d](src/desktop/game/render/scaled.rs#L93)
- [destroy](src/desktop/game/render/scaled.rs#L115), [edge](src/desktop/game/render/scaled.rs#L91), [exposure\_qa\_log](src/desktop/game/render/scaled.rs#L16), [finish](src/desktop/game/render/scaled.rs#L296), [gain](src/desktop/game/render/scaled.rs#L152), [l](src/desktop/game/render/scaled.rs#L145), [last](src/desktop/game/render/scaled.rs#L150), [legacy\_scaled\_uniforms](src/desktop/game/render/scaled.rs#L9), [local\_viewport](src/desktop/game/render/scaled.rs#L129), [main](src/desktop/game/render/scaled.rs#L137)
- [mean](src/desktop/game/render/scaled.rs#L148), [p](src/desktop/game/render/scaled.rs#L142), [r](src/desktop/game/render/scaled.rs#L90), [rate](src/desktop/game/render/scaled.rs#L151), [res](src/desktop/game/render/scaled.rs#L89), [step](src/desktop/game/render/scaled.rs#L196), [sum](src/desktop/game/render/scaled.rs#L138), [target](src/desktop/game/render/scaled.rs#L149), [w](src/desktop/game/render/scaled.rs#L144)

</details>

<details>
<summary>src/desktop/game/render/shadow_gather272.rs</summary>

**New name**

- [g00](src/desktop/game/render/shadow_gather272.rs#L29), [g01](src/desktop/game/render/shadow_gather272.rs#L32), [g02](src/desktop/game/render/shadow_gather272.rs#L35), [g10](src/desktop/game/render/shadow_gather272.rs#L30), [g11](src/desktop/game/render/shadow_gather272.rs#L33), [g12](src/desktop/game/render/shadow_gather272.rs#L36), [g20](src/desktop/game/render/shadow_gather272.rs#L31), [g21](src/desktop/game/render/shadow_gather272.rs#L34), [g22](src/desktop/game/render/shadow_gather272.rs#L37), [gather272](src/desktop/game/render/shadow_gather272.rs#L22)
- [inject](src/desktop/game/render/shadow_gather272.rs#L15), [mode](src/desktop/game/render/shadow_gather272.rs#L4), [scale272](src/desktop/game/render/shadow_gather272.rs#L28), [taps272](src/desktop/game/render/shadow_gather272.rs#L26)

</details>

<details>
<summary>src/desktop/game/render/shadow_rect372.rs</summary>

**New name**

- [Bounds](src/desktop/game/render/shadow_rect372.rs#L96), [Chair](src/desktop/game/render/shadow_rect372.rs#L106), [Rect](src/desktop/game/render/shadow_rect372.rs#L148), [Save](src/desktop/game/render/shadow_rect372.rs#L225), [Trial](src/desktop/game/render/shadow_rect372.rs#L253), [action\_ready](src/desktop/game/render/shadow_rect372.rs#L63), [active](src/desktop/game/render/shadow_rect372.rs#L18), [add](src/desktop/game/render/shadow_rect372.rs#L99), [begin](src/desktop/game/render/shadow_rect372.rs#L335), [certify](src/desktop/game/render/shadow_rect372.rs#L107)
- [contains](src/desktop/game/render/shadow_rect372.rs#L150), [depth24](src/desktop/game/render/shadow_rect372.rs#L193), [err](src/desktop/game/render/shadow_rect372.rs#L190), [finish](src/desktop/game/render/shadow_rect372.rs#L375), [invalidate](src/desktop/game/render/shadow_rect372.rs#L64), [may\_probe](src/desktop/game/render/shadow_rect372.rs#L74), [need](src/desktop/game/render/shadow_rect372.rs#L189), [new](src/desktop/game/render/shadow_rect372.rs#L231), [read\_depth\_region](src/desktop/game/render/shadow_rect372.rs#L206), [read\_depth](src/desktop/game/render/shadow_rect372.rs#L203)
- [rectangle](src/desktop/game/render/shadow_rect372.rs#L154), [rejected](src/desktop/game/render/shadow_rect372.rs#L75), [release](src/desktop/game/render/shadow_rect372.rs#L252), [renderer\_ok](src/desktop/game/render/shadow_rect372.rs#L54), [restore](src/desktop/game/render/shadow_rect372.rs#L241), [scissor](src/desktop/game/render/shadow_rect372.rs#L151), [source\_proof](src/desktop/game/render/shadow_rect372.rs#L79), [timed\_private](src/desktop/game/render/shadow_rect372.rs#L257), [timing](src/desktop/game/render/shadow_rect372.rs#L17), [witness\_ready](src/desktop/game/render/shadow_rect372.rs#L65)

</details>

<details>
<summary>src/desktop/game/render/shadows.rs</summary>

**New name**

- [DoorPartition381](src/desktop/game/render/shadows.rs#L46), [DoorUnion381](src/desktop/game/render/shadows.rs#L240), [certify](src/desktop/game/render/shadows.rs#L48), [dirty269](src/desktop/game/render/shadows.rs#L590), [door\_key381](src/desktop/game/render/shadows.rs#L221), [door\_shadow378\_candidate](src/desktop/game/render/shadows.rs#L183), [door\_shadow378\_probe](src/desktop/game/render/shadows.rs#L213), [door\_union381\_active](src/desktop/game/render/shadows.rs#L11), [exact\_cases](src/desktop/game/render/shadows.rs#L598), [floats](src/desktop/game/render/shadows.rs#L224)
- [issue](src/desktop/game/render/shadows.rs#L78), [proof](src/desktop/game/render/shadows.rs#L255)

**Edited region**

- [Cache](src/desktop/game/render/shadows.rs#L328), [Casters](src/desktop/game/render/shadows.rs#L105), [destroy](src/desktop/game/render/shadows.rs#L254), [invalidate](src/desktop/game/render/shadows.rs#L342), [new](src/desktop/game/render/shadows.rs#L132), [prepare](src/desktop/game/render/shadows.rs#L353), [views](src/desktop/game/render/shadows.rs#L155)

</details>

<details>
<summary>src/desktop/game/render/tower_shadow182.glsl</summary>

**New name**

- [clean182](src/desktop/game/render/tower_shadow182.glsl#L11), [p182](src/desktop/game/render/tower_shadow182.glsl#L7), [region182](src/desktop/game/render/tower_shadow182.glsl#L8), [towerSide182](src/desktop/game/render/tower_shadow182.glsl#L3)

</details>

<details>
<summary>src/desktop/game/render/uniform_depth367_sample.rs</summary>

**New name**

- [Backup469](src/desktop/game/render/uniform_depth367_sample.rs#L784), [CoverageArm466](src/desktop/game/render/uniform_depth367_sample.rs#L463), [Cpu488](src/desktop/game/render/uniform_depth367_sample.rs#L756), [CpuRows488](src/desktop/game/render/uniform_depth367_sample.rs#L757), [Data](src/desktop/game/render/uniform_depth367_sample.rs#L136), [Fast472](src/desktop/game/render/uniform_depth367_sample.rs#L439), [Issue462](src/desktop/game/render/uniform_depth367_sample.rs#L433), [Lane469b](src/desktop/game/render/uniform_depth367_sample.rs#L786), [Ledger462](src/desktop/game/render/uniform_depth367_sample.rs#L435), [Pending462](src/desktop/game/render/uniform_depth367_sample.rs#L585)
- [Prepared](src/desktop/game/render/uniform_depth367_sample.rs#L1119), [Save](src/desktop/game/render/uniform_depth367_sample.rs#L49), [Shot462](src/desktop/game/render/uniform_depth367_sample.rs#L609), [Snap423](src/desktop/game/render/uniform_depth367_sample.rs#L326), [Temps](src/desktop/game/render/uniform_depth367_sample.rs#L96), [Unit](src/desktop/game/render/uniform_depth367_sample.rs#L46), [backup469](src/desktop/game/render/uniform_depth367_sample.rs#L838), [backup\_new469](src/desktop/game/render/uniform_depth367_sample.rs#L820), [blit469](src/desktop/game/render/uniform_depth367_sample.rs#L870), [calibrate469b](src/desktop/game/render/uniform_depth367_sample.rs#L1079)
- [capture](src/desktop/game/render/uniform_depth367_sample.rs#L56), [certify462](src/desktop/game/render/uniform_depth367_sample.rs#L447), [certify466](src/desktop/game/render/uniform_depth367_sample.rs#L464), [check472](src/desktop/game/render/uniform_depth367_sample.rs#L556), [clean](src/desktop/game/render/uniform_depth367_sample.rs#L1139), [color\_mask466b](src/desktop/game/render/uniform_depth367_sample.rs#L518), [compare423](src/desktop/game/render/uniform_depth367_sample.rs#L363), [coverage466\_depth\_arm](src/desktop/game/render/uniform_depth367_sample.rs#L481), [coverage466\_enabled](src/desktop/game/render/uniform_depth367_sample.rs#L455), [coverage466\_issue](src/desktop/game/render/uniform_depth367_sample.rs#L482)
- [cpu488\_begin](src/desktop/game/render/uniform_depth367_sample.rs#L759), [cpu488\_finish](src/desktop/game/render/uniform_depth367_sample.rs#L767), [cpu488\_mark](src/desktop/game/render/uniform_depth367_sample.rs#L764), [data\_from469b](src/desktop/game/render/uniform_depth367_sample.rs#L1017), [destroy](src/desktop/game/render/uniform_depth367_sample.rs#L1123), [disable](src/desktop/game/render/uniform_depth367_sample.rs#L1121), [disabled](src/desktop/game/render/uniform_depth367_sample.rs#L1122), [end472](src/desktop/game/render/uniform_depth367_sample.rs#L573), [err](src/desktop/game/render/uniform_depth367_sample.rs#L42), [fail462](src/desktop/game/render/uniform_depth367_sample.rs#L592)
- [fbo462](src/desktop/game/render/uniform_depth367_sample.rs#L582), [finish462](src/desktop/game/render/uniform_depth367_sample.rs#L714), [free](src/desktop/game/render/uniform_depth367_sample.rs#L111), [fs462](src/desktop/game/render/uniform_depth367_sample.rs#L603), [glGetIntegerv](src/desktop/game/render/uniform_depth367_sample.rs#L23), [glGetTexLevelParameteriv](src/desktop/game/render/uniform_depth367_sample.rs#L22), [lane\_pattern469b](src/desktop/game/render/uniform_depth367_sample.rs#L1041), [main469\_inner](src/desktop/game/render/uniform_depth367_sample.rs#L915), [main469\_mode](src/desktop/game/render/uniform_depth367_sample.rs#L740), [main469\_prepare](src/desktop/game/render/uniform_depth367_sample.rs#L846)
- [main469\_present\_color](src/desktop/game/render/uniform_depth367_sample.rs#L743), [main469\_programs\_ok](src/desktop/game/render/uniform_depth367_sample.rs#L1004), [main469](src/desktop/game/render/uniform_depth367_sample.rs#L909), [main478](src/desktop/game/render/uniform_depth367_sample.rs#L912), [main](src/desktop/game/render/uniform_depth367_sample.rs#L120), [new\_fb](src/desktop/game/render/uniform_depth367_sample.rs#L101), [new\_shader](src/desktop/game/render/uniform_depth367_sample.rs#L107), [new\_tex](src/desktop/game/render/uniform_depth367_sample.rs#L104), [observe](src/desktop/game/render/uniform_depth367_sample.rs#L280), [oracle462\_active](src/desktop/game/render/uniform_depth367_sample.rs#L526)
- [oracle462\_due](src/desktop/game/render/uniform_depth367_sample.rs#L587), [oracle462\_equal](src/desktop/game/render/uniform_depth367_sample.rs#L527), [oracle462\_issue](src/desktop/game/render/uniform_depth367_sample.rs#L529), [oracle462\_mode](src/desktop/game/render/uniform_depth367_sample.rs#L454), [oracle462\_reject](src/desktop/game/render/uniform_depth367_sample.rs#L528), [oracle462](src/desktop/game/render/uniform_depth367_sample.rs#L610), [p](src/desktop/game/render/uniform_depth367_sample.rs#L121), [parse\_lane469b](src/desktop/game/render/uniform_depth367_sample.rs#L1108), [poll462](src/desktop/game/render/uniform_depth367_sample.rs#L720), [preflight469](src/desktop/game/render/uniform_depth367_sample.rs#L877)
- [prepare](src/desktop/game/render/uniform_depth367_sample.rs#L1124), [program\_ok462](src/desktop/game/render/uniform_depth367_sample.rs#L453), [raw\_snapshot469b](src/desktop/game/render/uniform_depth367_sample.rs#L1022), [report\_mismatch462](src/desktop/game/render/uniform_depth367_sample.rs#L594), [require](src/desktop/game/render/uniform_depth367_sample.rs#L41), [restore469](src/desktop/game/render/uniform_depth367_sample.rs#L903), [restore](src/desktop/game/render/uniform_depth367_sample.rs#L78), [run](src/desktop/game/render/uniform_depth367_sample.rs#L1141), [same462](src/desktop/game/render/uniform_depth367_sample.rs#L593), [sample\_pos](src/desktop/game/render/uniform_depth367_sample.rs#L25)
- [save\_file](src/desktop/game/render/uniform_depth367_sample.rs#L276), [scratch423](src/desktop/game/render/uniform_depth367_sample.rs#L332), [scripted484\_count](src/desktop/game/render/uniform_depth367_sample.rs#L749), [scripted484\_failed](src/desktop/game/render/uniform_depth367_sample.rs#L750), [seed\_snapshot469b](src/desktop/game/render/uniform_depth367_sample.rs#L1035), [set\_fbo462](src/desktop/game/render/uniform_depth367_sample.rs#L581), [snap423](src/desktop/game/render/uniform_depth367_sample.rs#L327), [snapshot469](src/desktop/game/render/uniform_depth367_sample.rs#L1028), [source469](src/desktop/game/render/uniform_depth367_sample.rs#L791), [source\_ok462](src/desktop/game/render/uniform_depth367_sample.rs#L441)
- [start462](src/desktop/game/render/uniform_depth367_sample.rs#L555), [start472](src/desktop/game/render/uniform_depth367_sample.rs#L566), [take462](src/desktop/game/render/uniform_depth367_sample.rs#L579), [tex\_level](src/desktop/game/render/uniform_depth367_sample.rs#L38), [timing486\_reset](src/desktop/game/render/uniform_depth367_sample.rs#L752), [timing486\_result](src/desktop/game/render/uniform_depth367_sample.rs#L753), [triplet460](src/desktop/game/render/uniform_depth367_sample.rs#L389), [verify\_pattern469b](src/desktop/game/render/uniform_depth367_sample.rs#L1066), [wglGetCurrentContext](src/desktop/game/render/uniform_depth367_sample.rs#L21), [wglGetProcAddress](src/desktop/game/render/uniform_depth367_sample.rs#L20)

</details>

<details>
<summary>src/desktop/game/render/vertex_fetch337.rs</summary>

**New name**

- [reorder](src/desktop/game/render/vertex_fetch337.rs#L21), [requested](src/desktop/game/render/vertex_fetch337.rs#L5), [shader\_ok](src/desktop/game/render/vertex_fetch337.rs#L10)

</details>

<details>
<summary>src/desktop/game/render/wardrobe_contact158.glsl</summary>

**New name**

- [a0](src/desktop/game/render/wardrobe_contact158.glsl#L35), [a1](src/desktop/game/render/wardrobe_contact158.glsl#L36), [a](src/desktop/game/render/wardrobe_contact158.glsl#L2), [ao](src/desktop/game/render/wardrobe_contact158.glsl#L3), [b0](src/desktop/game/render/wardrobe_contact158.glsl#L18), [basket](src/desktop/game/render/wardrobe_contact158.glsl#L25), [box](src/desktop/game/render/wardrobe_contact158.glsl#L8), [c](src/desktop/game/render/wardrobe_contact158.glsl#L33), [cups](src/desktop/game/render/wardrobe_contact158.glsl#L13), [d](src/desktop/game/render/wardrobe_contact158.glsl#L34)
- [f](src/desktop/game/render/wardrobe_contact158.glsl#L53), [feet](src/desktop/game/render/wardrobe_contact158.glsl#L6), [hat](src/desktop/game/render/wardrobe_contact158.glsl#L12), [l](src/desktop/game/render/wardrobe_contact158.glsl#L20), [legs](src/desktop/game/render/wardrobe_contact158.glsl#L39), [r](src/desktop/game/render/wardrobe_contact158.glsl#L21), [rackFeet](src/desktop/game/render/wardrobe_contact158.glsl#L27), [radius](src/desktop/game/render/wardrobe_contact158.glsl#L52), [rest](src/desktop/game/render/wardrobe_contact158.glsl#L48), [trayY](src/desktop/game/render/wardrobe_contact158.glsl#L49)
- [upper](src/desktop/game/render/wardrobe_contact158.glsl#L32)

</details>

<details>
<summary>src/desktop/game/render.rs</summary>

**New name**

- [Async357](src/desktop/game/render.rs#L6503), [AtlasPixels](src/desktop/game/render.rs#L199), [DepthFamily374Link](src/desktop/game/render.rs#L1772), [DepthFamily374Shot](src/desktop/game/render.rs#L1815), [FrameTailScope360](src/desktop/game/render.rs#L6528), [FrameTailSpan360](src/desktop/game/render.rs#L6518), [GenericNk373Span](src/desktop/game/render.rs#L1496), [GetForegroundWindow](src/desktop/game/render.rs#L3660), [GetWindowThreadProcessId](src/desktop/game/render.rs#L3661), [InstallTrace377](src/desktop/game/render.rs#L354)
- [KitchenMainQa](src/desktop/game/render.rs#L3373), [LateDomains367](src/desktop/game/render.rs#L1087), [LiquidGpu127](src/desktop/game/render.rs#L3511), [Main](src/desktop/game/render.rs#L11045), [Map](src/desktop/game/render.rs#L3898), [Night282](src/desktop/game/render.rs#L3502), [Pair](src/desktop/game/render.rs#L11026), [ParallelJob354](src/desktop/game/render.rs#L6494), [ParallelPending354](src/desktop/game/render.rs#L6498), [Patch](src/desktop/game/render.rs#L3847)
- [PreviewMaterial359](src/desktop/game/render.rs#L2600), [Source](src/desktop/game/render.rs#L11355), [Spirv458](src/desktop/game/render.rs#L5707), [StaticWarm382](src/desktop/game/render.rs#L3641), [Trace](src/desktop/game/render.rs#L3951), [Triplet460](src/desktop/game/render.rs#L5717), [UniformCache](src/desktop/game/render.rs#L370), [a353](src/desktop/game/render.rs#L2493), [a](src/desktop/game/render.rs#L728), [actor\_loop360\_on](src/desktop/game/render.rs#L2431)
- [actor\_loop360\_source](src/desktop/game/render.rs#L2445), [add](src/desktop/game/render.rs#L1090), [adv](src/desktop/game/render.rs#L841), [age](src/desktop/game/render.rs#L624), [agitation](src/desktop/game/render.rs#L729), [amount](src/desktop/game/render.rs#L8411), [append\_extra\_depth442](src/desktop/game/render.rs#L4938), [append\_large\_depth](src/desktop/game/render.rs#L4908), [apply\_anisotropy](src/desktop/game/render.rs#L9169), [arc](src/desktop/game/render.rs#L836)
- [arm](src/desktop/game/render.rs#L11581), [armed](src/desktop/game/render.rs#L11582), [assemble354](src/desktop/game/render.rs#L7755), [async\_cache358\_on](src/desktop/game/render.rs#L6581), [at](src/desktop/game/render.rs#L634), [atlas\_rgb8\_mode](src/desktop/game/render.rs#L232), [atlas\_rgb8\_normal384](src/desktop/game/render.rs#L213), [az](src/desktop/game/render.rs#L697), [b353](src/desktop/game/render.rs#L2494), [b](src/desktop/game/render.rs#L6620)
- [band](src/desktop/game/render.rs#L839), [bath425\_cert](src/desktop/game/render.rs#L997), [bath425\_mode](src/desktop/game/render.rs#L987), [bath425\_pair](src/desktop/game/render.rs#L895), [bath432\_alias](src/desktop/game/render.rs#L959), [bath590\_enabled](src/desktop/game/render.rs#L3598), [bath592\_enabled](src/desktop/game/render.rs#L3614), [bath593\_enabled](src/desktop/game/render.rs#L3610), [bath595\_enabled](src/desktop/game/render.rs#L3606), [bath597\_enabled](src/desktop/game/render.rs#L3602)
- [bathPressure258](src/desktop/game/render.rs#L501), [bathSpoutSpot258](src/desktop/game/render.rs#L504), [bath\_assembly351\_certified](src/desktop/game/render.rs#L2414), [bath\_assembly351\_on](src/desktop/game/render.rs#L1440), [bath\_commit574](src/desktop/game/render.rs#L11470), [bath\_commit583](src/desktop/game/render.rs#L11458), [bath\_family390\_source](src/desktop/game/render.rs#L11083), [bath\_key309](src/desktop/game/render.rs#L1382), [bath\_late359\_on](src/desktop/game/render.rs#L2396), [bath\_late359\_source](src/desktop/game/render.rs#L2404)
- [bath\_solid309](src/desktop/game/render.rs#L1377), [bath\_tile\_color288](src/desktop/game/render.rs#L1385), [bath\_wethook343\_on](src/desktop/game/render.rs#L1418), [bath\_wethook343\_span](src/desktop/game/render.rs#L1424), [bath\_zone364\_allowed](src/desktop/game/render.rs#L1281), [bath\_zone364\_dynamic](src/desktop/game/render.rs#L1255), [bath\_zone364\_mode](src/desktop/game/render.rs#L1235), [bath\_zone364\_source](src/desktop/game/render.rs#L1288), [bath\_zone364\_tile](src/desktop/game/render.rs#L1250), [beads](src/desktop/game/render.rs#L752)
- [bedroom\_key293](src/desktop/game/render.rs#L3369), [bedroom\_solid293](src/desktop/game/render.rs#L1396), [begin\_first360](src/desktop/game/render.rs#L382), [begin](src/desktop/game/render.rs#L356), [benchmark\_start486](src/desktop/game/render.rs#L4064), [benchmark\_start](src/desktop/game/render.rs#L4062), [benchmark\_status](src/desktop/game/render.rs#L4063), [bent](src/desktop/game/render.rs#L838), [body](src/desktop/game/render.rs#L817), [bottom](src/desktop/game/render.rs#L709)
- [breakup](src/desktop/game/render.rs#L749), [broad\_event593](src/desktop/game/render.rs#L11440), [broad\_families\_warm593](src/desktop/game/render.rs#L11439), [broad\_idx593](src/desktop/game/render.rs#L11429), [bubble](src/desktop/game/render.rs#L816), [c](src/desktop/game/render.rs#L811), [cache\_key358](src/desktop/game/render.rs#L6907), [candidate329\_on](src/desktop/game/render.rs#L1354), [candidate](src/desktop/game/render.rs#L3963), [caps](src/desktop/game/render.rs#L5662)
- [capture\_stable\_material](src/desktop/game/render.rs#L6), [capture](src/desktop/game/render.rs#L11212), [cell](src/desktop/game/render.rs#L809), [cells](src/desktop/game/render.rs#L666), [center](src/desktop/game/render.rs#L8467), [ceramic](src/desktop/game/render.rs#L713), [certify](src/desktop/game/render.rs#L11279), [change](src/desktop/game/render.rs#L11473), [channels](src/desktop/game/render.rs#L8685), [clean\_dir](src/desktop/game/render.rs#L5687)
- [clean](src/desktop/game/render.rs#L6158), [clear\_broad593](src/desktop/game/render.rs#L11438), [clear](src/desktop/game/render.rs#L404), [clothEdge](src/desktop/game/render.rs#L806), [coarse](src/desktop/game/render.rs#L751), [coat](src/desktop/game/render.rs#L818), [color](src/desktop/game/render.rs#L11617), [committed597](src/desktop/game/render.rs#L11443), [compact347](src/desktop/game/render.rs#L2702), [compact349](src/desktop/game/render.rs#L2771)
- [compact](src/desktop/game/render.rs#L2635), [compile\_kitchen\_main\_qa](src/desktop/game/render.rs#L7501), [compile\_main\_qa\_set](src/desktop/game/render.rs#L7102), [compile\_night282](src/desktop/game/render.rs#L7573), [contact\_strength158](src/desktop/game/render.rs#L10994), [copy458](src/desktop/game/render.rs#L6060), [cross](src/desktop/game/render.rs#L3891), [ctx](src/desktop/game/render.rs#L11361), [curl](src/desktop/game/render.rs#L8413), [current](src/desktop/game/render.rs#L698)
- [curtain340\_on](src/desktop/game/render.rs#L2561), [curtain340\_spans](src/desktop/game/render.rs#L2565), [d](src/desktop/game/render.rs#L524), [daylight](src/desktop/game/render.rs#L8548), [deep](src/desktop/game/render.rs#L736), [defer\_geometry](src/desktop/game/render.rs#L11475), [delta271](src/desktop/game/render.rs#L8710), [delta](src/desktop/game/render.rs#L8726), [dense305\_requested357](src/desktop/game/render.rs#L3342), [density](src/desktop/game/render.rs#L753)
- [depth442\_mode](src/desktop/game/render.rs#L966), [depth445\_selected](src/desktop/game/render.rs#L5544), [depth\_family374\_hold](src/desktop/game/render.rs#L1761), [depth\_family374\_issue](src/desktop/game/render.rs#L1821), [depth\_family374\_mode](src/desktop/game/render.rs#L1716), [depth\_family374\_requested](src/desktop/game/render.rs#L1712), [depth\_family374\_shot\_begin](src/desktop/game/render.rs#L1817), [depth\_family374\_shot\_finish](src/desktop/game/render.rs#L1842), [depth\_family374\_stage\_cert](src/desktop/game/render.rs#L1774), [depth\_section304](src/desktop/game/render.rs#L3332)
- [depth\_triangle304](src/desktop/game/render.rs#L3346), [depth](src/desktop/game/render.rs#L706), [desk\_key307](src/desktop/game/render.rs#L1374), [desk\_local363\_certified](src/desktop/game/render.rs#L1151), [desk\_local363\_on](src/desktop/game/render.rs#L1136), [desk\_solid307](src/desktop/game/render.rs#L1369), [detach](src/desktop/game/render.rs#L11049), [diffuse353](src/desktop/game/render.rs#L2512), [dose](src/desktop/game/render.rs#L625), [drain](src/desktop/game/render.rs#L710)
- [draw\_bath\_screen2](src/desktop/game/render.rs#L10969), [draw\_depth](src/desktop/game/render.rs#L5556), [drift](src/desktop/game/render.rs#L582), [drop](src/desktop/game/render.rs#L363), [dryScatter](src/desktop/game/render.rs#L821), [early304](src/desktop/game/render.rs#L1401), [early328\_key](src/desktop/game/render.rs#L1414), [early328\_on](src/desktop/game/render.rs#L1408), [early\_key304](src/desktop/game/render.rs#L1405), [early\_kind347](src/desktop/game/render.rs#L3324)
- [early\_part347](src/desktop/game/render.rs#L3323), [early\_vertex321](src/desktop/game/render.rs#L3325), [edge](src/desktop/game/render.rs#L815), [edit](src/desktop/game/render.rs#L5640), [enabled](src/desktop/game/render.rs#L3848), [end\_first360](src/desktop/game/render.rs#L386), [entry590\_ranges](src/desktop/game/render.rs#L11451), [entry590](src/desktop/game/render.rs#L11446), [entry\_commit590](src/desktop/game/render.rs#L11454), [entry\_expected592](src/desktop/game/render.rs#L11452)
- [entry\_frame590](src/desktop/game/render.rs#L11444), [export455](src/desktop/game/render.rs#L5682), [f](src/desktop/game/render.rs#L8551), [fade271](src/desktop/game/render.rs#L8709), [fade](src/desktop/game/render.rs#L664), [failed](src/desktop/game/render.rs#L11474), [falloff](src/desktop/game/render.rs#L8480), [family369\_tile\_source](src/desktop/game/render.rs#L2011), [farDepth](src/desktop/game/render.rs#L651), [fatal](src/desktop/game/render.rs#L11471)
- [fbo459](src/desktop/game/render.rs#L5715), [feed](src/desktop/game/render.rs#L612), [field](src/desktop/game/render.rs#L723), [final\_stage358](src/desktop/game/render.rs#L6885), [finite361](src/desktop/game/render.rs#L8816), [first\_draw](src/desktop/game/render.rs#L6480), [first\_use360\_on](src/desktop/game/render.rs#L378), [flight\_depth338\_on](src/desktop/game/render.rs#L1361), [flight\_material329\_on](src/desktop/game/render.rs#L1365), [flow203](src/desktop/game/render.rs#L619)
- [flush354](src/desktop/game/render.rs#L7861), [foamDose](src/desktop/game/render.rs#L768), [foamEdge](src/desktop/game/render.rs#L659), [foam](src/desktop/game/render.rs#L803), [footprint](src/desktop/game/render.rs#L608), [frame\_tail360\_on](src/desktop/game/render.rs#L6514), [frame\_tail\_app\_update360](src/desktop/game/render.rs#L6549), [frame\_tail\_begin360](src/desktop/game/render.rs#L6535), [frame\_tail\_span360](src/desktop/game/render.rs#L6545), [fres](src/desktop/game/render.rs#L716)
- [fresh](src/desktop/game/render.rs#L636), [fresnel](src/desktop/game/render.rs#L734), [g](src/desktop/game/render.rs#L8468), [gap](src/desktop/game/render.rs#L6601), [gate](src/desktop/game/render.rs#L548), [gather](src/desktop/game/render.rs#L8430), [gauge](src/desktop/game/render.rs#L744), [generic\_early321](src/desktop/game/render.rs#L2547), [generic\_nk373\_mode](src/desktop/game/render.rs#L1454), [generic\_nk373\_proof](src/desktop/game/render.rs#L1497)
- [generic\_nk373\_stage\_cert](src/desktop/game/render.rs#L1671), [generic\_non\_kitchen373\_source](src/desktop/game/render.rs#L1548), [geometry](src/desktop/game/render.rs#L11031), [get](src/desktop/game/render.rs#L390), [glints](src/desktop/game/render.rs#L733), [glossy](src/desktop/game/render.rs#L718), [grain](src/desktop/game/render.rs#L667), [grid](src/desktop/game/render.rs#L808), [grip](src/desktop/game/render.rs#L8417), [group](src/desktop/game/render.rs#L750)
- [gust](src/desktop/game/render.rs#L572), [gx271](src/desktop/game/render.rs#L8706), [h](src/desktop/game/render.rs#L837), [halfDot353](src/desktop/game/render.rs#L7803), [halfSq353](src/desktop/game/render.rs#L7802), [hallZero361](src/desktop/game/render.rs#L8821), [hall\_zone361\_allowed](src/desktop/game/render.rs#L1224), [hall\_zone361\_certified](src/desktop/game/render.rs#L1191), [hall\_zone361\_on](src/desktop/game/render.rs#L1172), [hallwood303](src/desktop/game/render.rs#L3360)
- [hash](src/desktop/game/render.rs#L11030), [hides](src/desktop/game/render.rs#L3930), [hinge](src/desktop/game/render.rs#L8433), [hitTime](src/desktop/game/render.rs#L591), [hit](src/desktop/game/render.rs#L8474), [hole](src/desktop/game/render.rs#L676), [i](src/desktop/game/render.rs#L686), [idle353\_allowed](src/desktop/game/render.rs#L3448), [idle353\_mode](src/desktop/game/render.rs#L3434), [idle353\_source](src/desktop/game/render.rs#L3452)
- [impact258](src/desktop/game/render.rs#L581), [impact](src/desktop/game/render.rs#L610), [inner258](src/desktop/game/render.rs#L601), [install377\_passive\_route](src/desktop/game/render.rs#L311), [install\_all](src/desktop/game/render.rs#L11369), [interference](src/desktop/game/render.rs#L732), [interior](src/desktop/game/render.rs#L541), [inv353](src/desktop/game/render.rs#L2508), [inv362](src/desktop/game/render.rs#L6614), [inward](src/desktop/game/render.rs#L834)
- [issue](src/desktop/game/render.rs#L11048), [k](src/desktop/game/render.rs#L687), [kind](src/desktop/game/render.rs#L2636), [kitchen\_solid290](src/desktop/game/render.rs#L1391), [late\_domains367\_mode](src/desktop/game/render.rs#L1071), [late\_domains367\_proof](src/desktop/game/render.rs#L1088), [late\_domains367\_source](src/desktop/game/render.rs#L1119), [late\_domains367\_vert](src/desktop/game/render.rs#L1112), [level](src/desktop/game/render.rs#L705), [lightDir](src/desktop/game/render.rs#L717)
- [light\_support369\_mode](src/desktop/game/render.rs#L2922), [light\_support369\_source](src/desktop/game/render.rs#L2971), [light](src/desktop/game/render.rs#L721), [line](src/desktop/game/render.rs#L5639), [link457](src/desktop/game/render.rs#L6153), [lit](src/desktop/game/render.rs#L735), [living435\_cert](src/desktop/game/render.rs#L1033), [living435\_mode](src/desktop/game/render.rs#L975), [load\_stock\_or\_559](src/desktop/game/render.rs#L11365), [load](src/desktop/game/render.rs#L11342)
- [log](src/desktop/game/render.rs#L11561), [lower258](src/desktop/game/render.rs#L793), [m](src/desktop/game/render.rs#L627), [main](src/desktop/game/render.rs#L11047), [mask351\_mode](src/desktop/game/render.rs#L3386), [mask351\_ok](src/desktop/game/render.rs#L3396), [mask351\_rewrite](src/desktop/game/render.rs#L3403), [mask](src/desktop/game/render.rs#L8475), [masking](src/desktop/game/render.rs#L843), [masks351](src/desktop/game/render.rs#L2739)
- [material\_shaders](src/desktop/game/render.rs#L1347), [meniscus](src/desktop/game/render.rs#L719), [mirror558\_allowed](src/desktop/game/render.rs#L3023), [mirror558\_main\_scope](src/desktop/game/render.rs#L3027), [mirror598\_enabled](src/desktop/game/render.rs#L3623), [mirror\_pack375\_mode](src/desktop/game/render.rs#L3031), [mirror\_pack375\_scene](src/desktop/game/render.rs#L3066), [mirror\_pack375\_source](src/desktop/game/render.rs#L3099), [mirror\_pack375\_stage\_cert](src/desktop/game/render.rs#L3229), [mirror\_pass364\_mode](src/desktop/game/render.rs#L2832)
- [mirror\_source364](src/desktop/game/render.rs#L3010), [mode](src/desktop/game/render.rs#L5630), [name](src/desktop/game/render.rs#L5637), [nd](src/desktop/game/render.rs#L2475), [neck](src/desktop/game/render.rs#L613), [night\_eligible282](src/desktop/game/render.rs#L7082), [nonbath435\_name](src/desktop/game/render.rs#L1030), [nonbath509\_manual](src/desktop/game/render.rs#L960), [normal\_wc391\_mode](src/desktop/game/render.rs#L2198), [observe](src/desktop/game/render.rs#L11385)
- [offset](src/desktop/game/render.rs#L766), [ordinary478\_foreground](src/desktop/game/render.rs#L3657), [ordinary478\_region](src/desktop/game/render.rs#L3649), [ordinary478\_scope\_sha](src/desktop/game/render.rs#L3666), [overview390\_cutaway](src/desktop/game/render.rs#L3775), [overview390\_enabled](src/desktop/game/render.rs#L3752), [overview390\_fail](src/desktop/game/render.rs#L3776), [overview390\_parked](src/desktop/game/render.rs#L3773), [overview390\_state](src/desktop/game/render.rs#L3774), [overview\_wc391\_mode](src/desktop/game/render.rs#L2239)
- [overview\_wc391\_pair](src/desktop/game/render.rs#L2264), [own593](src/desktop/game/render.rs#L11430), [pack494\_mode](src/desktop/game/render.rs#L3690), [paid](src/desktop/game/render.rs#L6487), [painted](src/desktop/game/render.rs#L8518), [pair\_for](src/desktop/game/render.rs#L11401), [paired353\_on](src/desktop/game/render.rs#L2458), [paired353\_rewrite](src/desktop/game/render.rs#L2472), [palm](src/desktop/game/render.rs#L804), [parallel354](src/desktop/game/render.rs#L7059)
- [patches](src/desktop/game/render.rs#L3853), [photo152](src/desktop/game/render.rs#L10979), [physical](src/desktop/game/render.rs#L11039), [pin](src/desktop/game/render.rs#L11359), [pinky](src/desktop/game/render.rs#L8442), [pixel271](src/desktop/game/render.rs#L8740), [plan\_solid\_spans](src/desktop/game/render.rs#L4966), [plume](src/desktop/game/render.rs#L665), [point](src/desktop/game/render.rs#L3885), [poll460](src/desktop/game/render.rs#L5721)
- [portal350\_hidden](src/desktop/game/render.rs#L3984), [portal\_visible](src/desktop/game/render.rs#L4051), [prepare\_startup356](src/desktop/game/render.rs#L283), [prepare](src/desktop/game/render.rs#L3953), [preserve271](src/desktop/game/render.rs#L8686), [pressure258](src/desktop/game/render.rs#L558), [preview\_material359](src/desktop/game/render.rs#L2638), [preview\_vertex359](src/desktop/game/render.rs#L2658), [proc](src/desktop/game/render.rs#L1676), [program\_wc\_raw](src/desktop/game/render.rs#L7925)
- [project](src/desktop/game/render.rs#L3886), [proof458](src/desktop/game/render.rs#L6125), [pulses](src/desktop/game/render.rs#L699), [q](src/desktop/game/render.rs#L812), [r2](src/desktop/game/render.rs#L2474), [r](src/desktop/game/render.rs#L532), [rad](src/desktop/game/render.rs#L813), [radical504\_warm\_pair](src/desktop/game/render.rs#L865), [radius](src/desktop/game/render.rs#L626), [range271](src/desktop/game/render.rs#L8688)
- [raw](src/desktop/game/render.rs#L11038), [ray](src/desktop/game/render.rs#L8473), [reach](src/desktop/game/render.rs#L505), [ready](src/desktop/game/render.rs#L11293), [rebase551\_allowed](src/desktop/game/render.rs#L2630), [rebase551\_links\_exact](src/desktop/game/render.rs#L2621), [rebase551\_stage\_ok](src/desktop/game/render.rs#L2603), [refView](src/desktop/game/render.rs#L704), [reflected](src/desktop/game/render.rs#L845), [register460](src/desktop/game/render.rs#L5768)
- [reject](src/desktop/game/render.rs#L11364), [report](src/desktop/game/render.rs#L3971), [requested357](src/desktop/game/render.rs#L6570), [requested](src/desktop/game/render.rs#L11029), [reset\_speculative](src/desktop/game/render.rs#L11046), [reset\_warm567](src/desktop/game/render.rs#L11463), [retain458](src/desktop/game/render.rs#L5774), [rewrite425](src/desktop/game/render.rs#L851), [rfrac](src/desktop/game/render.rs#L696), [rim](src/desktop/game/render.rs#L8599)
- [ripple](src/desktop/game/render.rs#L731), [roof352\_hidden](src/desktop/game/render.rs#L4011), [roof352\_witness](src/desktop/game/render.rs#L4040), [roof\_solid299](src/desktop/game/render.rs#L3364), [roomReflection](src/desktop/game/render.rs#L722), [room\_class362\_bit](src/desktop/game/render.rs#L3294), [room\_class362\_mode](src/desktop/game/render.rs#L3270), [room\_class362\_proof](src/desktop/game/render.rs#L3297), [room\_class362\_target](src/desktop/game/render.rs#L3288), [room\_only547\_allowed](src/desktop/game/render.rs#L42)
- [runner](src/desktop/game/render.rs#L842), [sa353](src/desktop/game/render.rs#L2492), [sampleAt](src/desktop/game/render.rs#L8727), [scene\_prep357\_enabled](src/desktop/game/render.rs#L3338), [schema](src/desktop/game/render.rs#L11319), [scratch\_active458](src/desktop/game/render.rs#L5712), [scripted484\_count](src/desktop/game/render.rs#L3720), [scripted484\_enabled](src/desktop/game/render.rs#L3702), [scripted484\_failed](src/desktop/game/render.rs#L3726), [scripted484\_foreground](src/desktop/game/render.rs#L3708)
- [scripted484\_region](src/desktop/game/render.rs#L3714), [sea](src/desktop/game/render.rs#L521), [seed](src/desktop/game/render.rs#L810), [select351](src/desktop/game/render.rs#L3473), [select353](src/desktop/game/render.rs#L3467), [selected](src/desktop/game/render.rs#L11616), [set\_broad593](src/desktop/game/render.rs#L11434), [set\_entry590](src/desktop/game/render.rs#L11445), [set\_fbo459](src/desktop/game/render.rs#L5714), [set\_frame](src/desktop/game/render.rs#L11423)
- [set\_tub583](src/desktop/game/render.rs#L11457), [set\_warm567](src/desktop/game/render.rs#L11461), [sha](src/desktop/game/render.rs#L5638), [shadow\_rect372\_action\_ready](src/desktop/game/render.rs#L17), [shimmer](src/desktop/game/render.rs#L754), [shine](src/desktop/game/render.rs#L7797), [side222](src/desktop/game/render.rs#L788), [slopeLight](src/desktop/game/render.rs#L712), [slope](src/desktop/game/render.rs#L701), [slot351](src/desktop/game/render.rs#L2736)
- [smallPhase](src/desktop/game/render.rs#L542), [soaked](src/desktop/game/render.rs#L714), [source354](src/desktop/game/render.rs#L7056), [span](src/desktop/game/render.rs#L3892), [specialize340\_key](src/desktop/game/render.rs#L2562), [specialize340\_mode](src/desktop/game/render.rs#L2553), [speed](src/desktop/game/render.rs#L590), [spill](src/desktop/game/render.rs#L8728), [spread](src/desktop/game/render.rs#L805), [squeeze](src/desktop/game/render.rs#L8434)
- [st](src/desktop/game/render.rs#L8515), [stage355\_control](src/desktop/game/render.rs#L1341), [stage355\_on](src/desktop/game/render.rs#L1335), [stagger\_first\_use360\_on](src/desktop/game/render.rs#L371), [startup\_observe358](src/desktop/game/render.rs#L6557), [startup\_timing358](src/desktop/game/render.rs#L6914), [static\_warm382\_done](src/desktop/game/render.rs#L4846), [static\_warm382\_enabled](src/desktop/game/render.rs#L3777), [static\_warm382\_len](src/desktop/game/render.rs#L3631), [static\_warm382\_mirror589\_enabled](src/desktop/game/render.rs#L3578)
- [static\_warm382\_mirror589\_index](src/desktop/game/render.rs#L3582), [static\_warm382\_play\_enabled](src/desktop/game/render.rs#L3732), [static\_warm382\_status](src/desktop/game/render.rs#L4850), [static\_warm382\_tub\_enabled](src/desktop/game/render.rs#L3574), [static\_warm382\_view](src/desktop/game/render.rs#L3632), [stock\_link](src/desktop/game/render.rs#L11213), [stock\_or\_original](src/desktop/game/render.rs#L11657), [stream362\_fragment](src/desktop/game/render.rs#L6588), [stripe](src/desktop/game/render.rs#L840), [stroke](src/desktop/game/render.rs#L632)
- [studioZero361](src/desktop/game/render.rs#L8822), [surf](src/desktop/game/render.rs#L703), [swap\_night282](src/desktop/game/render.rs#L7563), [swirl](src/desktop/game/render.rs#L543), [synced](src/desktop/game/render.rs#L11294), [t](src/desktop/game/render.rs#L540), [take\_fatal](src/desktop/game/render.rs#L11472), [texelSpan](src/desktop/game/render.rs#L8707), [texture\_rgb8](src/desktop/game/render.rs#L8147), [throat](src/desktop/game/render.rs#L711)
- [tick](src/desktop/game/render.rs#L6931), [tide](src/desktop/game/render.rs#L730), [tier](src/desktop/game/render.rs#L8440), [tile\_region365\_certified](src/desktop/game/render.rs#L1904), [tile\_region365\_mode](src/desktop/game/render.rs#L1853), [tile\_region365\_source](src/desktop/game/render.rs#L1917), [tilt](src/desktop/game/render.rs#L8617), [time460](src/desktop/game/render.rs#L5742), [time\_call358](src/desktop/game/render.rs#L6918), [timing486\_mode](src/desktop/game/render.rs#L3696)
- [tint](src/desktop/game/render.rs#L8476), [tip](src/desktop/game/render.rs#L633), [travelling](src/desktop/game/render.rs#L720), [u](src/desktop/game/render.rs#L685), [uniform\_depth367\_mode](src/desktop/game/render.rs#L2854), [uniform\_depth367\_source](src/desktop/game/render.rs#L2874), [verify\_atlas\_rgb8\_mips](src/desktop/game/render.rs#L8212), [vertex\_ok351](src/desktop/game/render.rs#L2763), [w](src/desktop/game/render.rs#L689), [wall](src/desktop/game/render.rs#L650)
- [warm567](src/desktop/game/render.rs#L11462), [warm589\_eye](src/desktop/game/render.rs#L3620), [warm589\_matrix](src/desktop/game/render.rs#L3621), [warm598\_index](src/desktop/game/render.rs#L3627), [warm\_commit567](src/desktop/game/render.rs#L11464), [warm\_status](src/desktop/game/render.rs#L11044), [wash](src/desktop/game/render.rs#L8602), [wave](src/desktop/game/render.rs#L544), [wcHeightFetch371](src/desktop/game/render.rs#L2321), [wcRadiusFetch258](src/desktop/game/render.rs#L7673)
- [wcRadiusFetch371](src/desktop/game/render.rs#L2324), [wcRim258](src/desktop/game/render.rs#L684), [wc\_table371\_il](src/desktop/game/render.rs#L2345), [wc\_table371\_mode](src/desktop/game/render.rs#L2270), [wc\_table371\_source](src/desktop/game/render.rs#L2308), [wc\_table371\_uniforms](src/desktop/game/render.rs#L2373), [weak](src/desktop/game/render.rs#L700), [weave](src/desktop/game/render.rs#L8694), [wet258](src/desktop/game/render.rs#L794), [wet](src/desktop/game/render.rs#L822)
- [whole](src/desktop/game/render.rs#L3944), [witness354](src/desktop/game/render.rs#L7049), [wrist](src/desktop/game/render.rs#L8446), [wt](src/desktop/game/render.rs#L844), [yuzu](src/desktop/game/render.rs#L522)

**Edited region**

- [Frame](src/desktop/game/render.rs#L3793), [Lighting](src/desktop/game/render.rs#L62), [Mesh](src/desktop/game/render.rs#L3517), [Pipeline](src/desktop/game/render.rs#L408), [Renderer](src/desktop/game/render.rs#L196), [Update](src/desktop/game/render.rs#L242), [avatar\_transform](src/desktop/game/render.rs#L123), [bytes](src/desktop/game/render.rs#L4901), [create](src/desktop/game/render.rs#L5083), [destroy](src/desktop/game/render.rs#L4861)
- [draw\_opaque](src/desktop/game/render.rs#L5152), [draw\_player](src/desktop/game/render.rs#L10907), [draw](src/desktop/game/render.rs#L9243), [embedded](src/desktop/game/render.rs#L293), [hour](src/desktop/game/render.rs#L4866), [install](src/desktop/game/render.rs#L4856), [new](src/desktop/game/render.rs#L83), [paint](src/desktop/game/render.rs#L4065), [program](src/desktop/game/render.rs#L6477), [texture](src/desktop/game/render.rs#L250)
- [upload](src/desktop/game/render.rs#L9194)

</details>

<details>
<summary>src/desktop/game/rest.rs</summary>

**Edited region**

- [bath\_choices](src/desktop/game/rest.rs#L269), [resident\_available](src/desktop/game/rest.rs#L262), [soak\_eye](src/desktop/game/rest.rs#L460), [sofa\_blocker](src/desktop/game/rest.rs#L248), [sofa\_choices](src/desktop/game/rest.rs#L219)

**New name**

- [qa\_bed\_phone115](src/desktop/game/rest.rs#L474), [qa\_phone147](src/desktop/game/rest.rs#L511)

</details>

<details>
<summary>src/desktop/game/room.frag</summary>

**Edited region**

- [a](src/desktop/game/room.frag#L86), [aa](src/desktop/game/room.frag#L76), [adaptation](src/desktop/game/room.frag#L1555), [alpha](src/desktop/game/room.frag#L925), [amber](src/desktop/game/room.frag#L2840), [ambient](src/desktop/game/room.frag#L723), [b](src/desktop/game/room.frag#L101), [bag](src/desktop/game/room.frag#L2894), [band](src/desktop/game/room.frag#L734), [bands](src/desktop/game/room.frag#L2693)
- [base](src/desktop/game/room.frag#L561), [beam](src/desktop/game/room.frag#L2705), [binding](src/desktop/game/room.frag#L2217), [blocked](src/desktop/game/room.frag#L362), [bounceLight](src/desktop/game/room.frag#L3136), [bounce](src/desktop/game/room.frag#L744), [c](src/desktop/game/room.frag#L95), [cavity](src/desktop/game/room.frag#L3082), [cell](src/desktop/game/room.frag#L71), [coating](src/desktop/game/room.frag#L2536)
- [color](src/desktop/game/room.frag#L601), [cone](src/desktop/game/room.frag#L2831), [crown](src/desktop/game/room.frag#L1955), [d](src/desktop/game/room.frag#L96), [dark](src/desktop/game/room.frag#L1655), [deltaScreen](src/desktop/game/room.frag#L3073), [delta](src/desktop/game/room.frag#L275), [depth](src/desktop/game/room.frag#L367), [desk](src/desktop/game/room.frag#L1599), [detail](src/desktop/game/room.frag#L488)
- [directSun](src/desktop/game/room.frag#L759), [direct](src/desktop/game/room.frag#L728), [dotMask](src/desktop/game/room.frag#L3380), [dye](src/desktop/game/room.frag#L497), [edgeLight](src/desktop/game/room.frag#L1731), [edge](src/desktop/game/room.frag#L23), [energy](src/desktop/game/room.frag#L1809), [env](src/desktop/game/room.frag#L3290), [excess](src/desktop/game/room.frag#L3584), [exposed](src/desktop/game/room.frag#L2798)
- [f](src/desktop/game/room.frag#L72), [fabric](src/desktop/game/room.frag#L1628), [facing](src/desktop/game/room.frag#L452), [fade](src/desktop/game/room.frag#L417), [falloff](src/desktop/game/room.frag#L2069), [fill](src/desktop/game/room.frag#L2467), [film](src/desktop/game/room.frag#L2247), [floorFinish](src/desktop/game/room.frag#L560), [floorSurface](src/desktop/game/room.frag#L2565), [foamEdge](src/desktop/game/room.frag#L878)
- [footprint](src/desktop/game/room.frag#L524), [frame](src/desktop/game/room.frag#L18), [fresnel](src/desktop/game/room.frag#L866), [froth](src/desktop/game/room.frag#L2002), [galley](src/desktop/game/room.frag#L2101), [gap](src/desktop/game/room.frag#L368), [ghost](src/desktop/game/room.frag#L3327), [glass](src/desktop/game/room.frag#L1560), [glaze](src/desktop/game/room.frag#L586), [gleam](src/desktop/game/room.frag#L2013)
- [glint](src/desktop/game/room.frag#L689), [gloss](src/desktop/game/room.frag#L1147), [grain](src/desktop/game/room.frag#L575), [grout](src/desktop/game/room.frag#L2297), [h](src/desktop/game/room.frag#L73), [hash](src/desktop/game/room.frag#L94), [haze](src/desktop/game/room.frag#L2450), [height](src/desktop/game/room.frag#L773), [hem](src/desktop/game/room.frag#L504), [hi](src/desktop/game/room.frag#L158)
- [highlight](src/desktop/game/room.frag#L1768), [hit](src/desktop/game/room.frag#L476), [hole](src/desktop/game/room.frag#L919), [hood](src/desktop/game/room.frag#L939), [horizon](src/desktop/game/room.frag#L2361), [id](src/desktop/game/room.frag#L93), [illum](src/desktop/game/room.frag#L922), [join](src/desktop/game/room.frag#L2219), [key](src/desktop/game/room.frag#L725), [l](src/desktop/game/room.frag#L2762)
- [lamp](src/desktop/game/room.frag#L870), [led](src/desktop/game/room.frag#L1123), [legs](src/desktop/game/room.frag#L644), [line](src/desktop/game/room.frag#L486), [lo](src/desktop/game/room.frag#L157), [mottling](src/desktop/game/room.frag#L2386), [nd](src/desktop/game/room.frag#L730), [ndc](src/desktop/game/room.frag#L339), [night](src/desktop/game/room.frag#L2364), [offset](src/desktop/game/room.frag#L406)
- [opal](src/desktop/game/room.frag#L1574), [opening](src/desktop/game/room.frag#L718), [outline](src/desktop/game/room.frag#L3326), [outside](src/desktop/game/room.frag#L2447), [over](src/desktop/game/room.frag#L2446), [p](src/desktop/game/room.frag#L342), [painted](src/desktop/game/room.frag#L3224), [pane](src/desktop/game/room.frag#L479), [pictureOn](src/desktop/game/room.frag#L1678), [picture](src/desktop/game/room.frag#L1653)
- [pixel](src/desktop/game/room.frag#L27), [plaster](src/desktop/game/room.frag#L2338), [pleat](src/desktop/game/room.frag#L3393), [post](src/desktop/game/room.frag#L656), [power](src/desktop/game/room.frag#L721), [pulse](src/desktop/game/room.frag#L3328), [q](src/desktop/game/room.frag#L181), [r2](src/desktop/game/room.frag#L697), [r](src/desktop/game/room.frag#L708), [radius](src/desktop/game/room.frag#L98)
- [ray](src/desktop/game/room.frag#L81), [reach](src/desktop/game/room.frag#L841), [reflected](src/desktop/game/room.frag#L1552), [ribbon](src/desktop/game/room.frag#L2231), [rim](src/desktop/game/room.frag#L1542), [ring](src/desktop/game/room.frag#L710), [scale](src/desktop/game/room.frag#L2210), [sdf](src/desktop/game/room.frag#L625), [seam](src/desktop/game/room.frag#L579), [seat](src/desktop/game/room.frag#L683)
- [seed](src/desktop/game/room.frag#L1443), [shade](src/desktop/game/room.frag#L639), [shadowTile](src/desktop/game/room.frag#L335), [shadow](src/desktop/game/room.frag#L270), [shaft](src/desktop/game/room.frag#L2731), [shine](src/desktop/game/room.frag#L693), [side](src/desktop/game/room.frag#L182), [size](src/desktop/game/room.frag#L17), [sky](src/desktop/game/room.frag#L598), [slot](src/desktop/game/room.frag#L3318)
- [span](src/desktop/game/room.frag#L183), [spot](src/desktop/game/room.frag#L2838), [spread](src/desktop/game/room.frag#L454), [st](src/desktop/game/room.frag#L304), [stitch](src/desktop/game/room.frag#L2055), [streak](src/desktop/game/room.frag#L77), [strength](src/desktop/game/room.frag#L1423), [stripe](src/desktop/game/room.frag#L1530), [surface](src/desktop/game/room.frag#L923), [t](src/desktop/game/room.frag#L528)
- [table](src/desktop/game/room.frag#L643), [thread](src/desktop/game/room.frag#L2132), [threads](src/desktop/game/room.frag#L2183), [tile](src/desktop/game/room.frag#L302), [tintWater](src/desktop/game/room.frag#L875), [top](src/desktop/game/room.frag#L1495), [trim](src/desktop/game/room.frag#L1263), [twill](src/desktop/game/room.frag#L2047), [up](src/desktop/game/room.frag#L1839), [v](src/desktop/game/room.frag#L849)
- [view](src/desktop/game/room.frag#L1359), [wallEdge](src/desktop/game/room.frag#L2959), [wall](src/desktop/game/room.frag#L861), [warm](src/desktop/game/room.frag#L720), [weave](src/desktop/game/room.frag#L2046), [weight](src/desktop/game/room.frag#L3046), [width](src/desktop/game/room.frag#L635), [wrap](src/desktop/game/room.frag#L2834), [wx](src/desktop/game/room.frag#L347), [wy](src/desktop/game/room.frag#L348)
- [x](src/desktop/game/room.frag#L74), [y](src/desktop/game/room.frag#L151), [yarn](src/desktop/game/room.frag#L2411), [z](src/desktop/game/room.frag#L349)

**New name**

- [A](src/desktop/game/room.frag#L2302), [L](src/desktop/game/room.frag#L3484), [aaFade](src/desktop/game/room.frag#L1262), [aaf](src/desktop/game/room.frag#L1240), [ab](src/desktop/game/room.frag#L1073), [access](src/desktop/game/room.frag#L2881), [activeGlare](src/desktop/game/room.frag#L1692), [activity101](src/desktop/game/room.frag#L3253), [actorUsesSun](src/desktop/game/room.frag#L2735), [adapt](src/desktop/game/room.frag#L762)
- [adv](src/desktop/game/room.frag#L3630), [age](src/desktop/game/room.frag#L1331), [alongAA](src/desktop/game/room.frag#L565), [along](src/desktop/game/room.frag#L577), [amount](src/desktop/game/room.frag#L781), [ang](src/desktop/game/room.frag#L3554), [ao](src/desktop/game/room.frag#L2936), [arc](src/desktop/game/room.frag#L3625), [area](src/desktop/game/room.frag#L3103), [artArea](src/desktop/game/room.frag#L2622)
- [at](src/desktop/game/room.frag#L70), [average](src/desktop/game/room.frag#L551), [az](src/desktop/game/room.frag#L1365), [backHit](src/desktop/game/room.frag#L1643), [back](src/desktop/game/room.frag#L1645), [bars](src/desktop/game/room.frag#L1621), [basinWhite209](src/desktop/game/room.frag#L2506), [basket](src/desktop/game/room.frag#L2904), [bathCeil](src/desktop/game/room.frag#L2574), [bathEnergy](src/desktop/game/room.frag#L795)
- [bathInterior](src/desktop/game/room.frag#L2572), [bathTileHead](src/desktop/game/room.frag#L2621), [bathZone](src/desktop/game/room.frag#L2961), [bath](src/desktop/game/room.frag#L719), [batter](src/desktop/game/room.frag#L3249), [bay](src/desktop/game/room.frag#L2874), [bead](src/desktop/game/room.frag#L1264), [beads](src/desktop/game/room.frag#L1452), [beat](src/desktop/game/room.frag#L1988), [bedroomCeiling172](src/desktop/game/room.frag#L2591)
- [bedroomEdge172](src/desktop/game/room.frag#L2593), [bedroomRug](src/desktop/game/room.frag#L510), [bedroomToneZone172](src/desktop/game/room.frag#L3594), [bent](src/desktop/game/room.frag#L3627), [bindingAA](src/desktop/game/room.frag#L2216), [bleed](src/desktop/game/room.frag#L1018), [blend](src/desktop/game/room.frag#L1184), [blenderJug](src/desktop/game/room.frag#L1937), [blob](src/desktop/game/room.frag#L99), [blockerCount](src/desktop/game/room.frag#L401)
- [blur](src/desktop/game/room.frag#L1619), [body](src/desktop/game/room.frag#L1824), [border](src/desktop/game/room.frag#L2186), [bottleLocalDirection106](src/desktop/game/room.frag#L138), [bottlePower](src/desktop/game/room.frag#L1807), [bottleSky](src/desktop/game/room.frag#L1808), [bottom](src/desktop/game/room.frag#L1377), [boundary](src/desktop/game/room.frag#L553), [boundsX](src/desktop/game/room.frag#L2610), [boundsZ](src/desktop/game/room.frag#L2976)
- [boxes](src/desktop/game/room.frag#L2895), [breakup](src/desktop/game/room.frag#L1449), [brightMetal](src/desktop/game/room.frag#L3574), [broad](src/desktop/game/room.frag#L3543), [bubble](src/desktop/game/room.frag#L1994), [cameraAcross](src/desktop/game/room.frag#L1817), [cameraClose98](src/desktop/game/room.frag#L1227), [can103](src/desktop/game/room.frag#L1493), [can](src/desktop/game/room.frag#L1490), [canopy](src/desktop/game/room.frag#L743)
- [cap](src/desktop/game/room.frag#L2897), [captured](src/desktop/game/room.frag#L3071), [caramel](src/desktop/game/room.frag#L1180), [cavityDark105](src/desktop/game/room.frag#L1397), [cavityFill](src/desktop/game/room.frag#L3491), [cells](src/desktop/game/room.frag#L885), [center](src/desktop/game/room.frag#L1238), [centre](src/desktop/game/room.frag#L1062), [ceramic](src/desktop/game/room.frag#L1381), [chilled](src/desktop/game/room.frag#L1805)
- [chord](src/desktop/game/room.frag#L1854), [chosen](src/desktop/game/room.frag#L1410), [clearEdge](src/desktop/game/room.frag#L1910), [clear](src/desktop/game/room.frag#L972), [clipY](src/desktop/game/room.frag#L1741), [clip](src/desktop/game/room.frag#L159), [clipped](src/desktop/game/room.frag#L1740), [clock](src/desktop/game/room.frag#L1664), [close](src/desktop/game/room.frag#L3104), [closetStrip](src/desktop/game/room.frag#L931)
- [clothEdge](src/desktop/game/room.frag#L3203), [clothHit](src/desktop/game/room.frag#L1618), [cloth](src/desktop/game/room.frag#L848), [cloud](src/desktop/game/room.frag#L1321), [coXz](src/desktop/game/room.frag#L391), [coYz](src/desktop/game/room.frag#L392), [coarse](src/desktop/game/room.frag#L1451), [coat](src/desktop/game/room.frag#L3215), [col](src/desktop/game/room.frag#L1120), [coldDrops](src/desktop/game/room.frag#L1251)
- [compactCeil](src/desktop/game/room.frag#L2584), [compactContact](src/desktop/game/room.frag#L2983), [contact101](src/desktop/game/room.frag#L2034), [contactD](src/desktop/game/room.frag#L2603), [contact](src/desktop/game/room.frag#L3114), [cookBubble98](src/desktop/game/room.frag#L1233), [cool](src/desktop/game/room.frag#L1343), [core](src/desktop/game/room.frag#L1246), [cornerBlend](src/desktop/game/room.frag#L2619), [cornerCavity](src/desktop/game/room.frag#L2620)
- [cornerDistance](src/desktop/game/room.frag#L2607), [corner](src/desktop/game/room.frag#L2891), [cosTerm](src/desktop/game/room.frag#L938), [cov](src/desktop/game/room.frag#L1432), [cover](src/desktop/game/room.frag#L851), [craftBasinTap204](src/desktop/game/room.frag#L2478), [craftBrass204](src/desktop/game/room.frag#L2486), [craftGlaze204](src/desktop/game/room.frag#L2483), [craftMetal204](src/desktop/game/room.frag#L2482), [craftNickel204](src/desktop/game/room.frag#L2487)
- [craftPoint209](src/desktop/game/room.frag#L2474), [craftShower204](src/desktop/game/room.frag#L2475), [craftWaste204](src/desktop/game/room.frag#L2479), [craftWear204](src/desktop/game/room.frag#L2488), [current](src/desktop/game/room.frag#L1366), [curtainFabric](src/desktop/game/room.frag#L1408), [curtainFacing](src/desktop/game/room.frag#L1405), [curve](src/desktop/game/room.frag#L545), [cx](src/desktop/game/room.frag#L3182), [cycles](src/desktop/game/room.frag#L1445)
- [d2](src/desktop/game/room.frag#L1009), [d49](src/desktop/game/room.frag#L891), [darkLine](src/desktop/game/room.frag#L1894), [daylightTint](src/desktop/game/room.frag#L331), [dd](src/desktop/game/room.frag#L2295), [decalInk](src/desktop/game/room.frag#L3329), [deep](src/desktop/game/room.frag#L153), [denom](src/desktop/game/room.frag#L82), [dense](src/desktop/game/room.frag#L1739), [density](src/desktop/game/room.frag#L1453)
- [deriv](src/desktop/game/room.frag#L1777), [design](src/desktop/game/room.frag#L1183), [determinant](src/desktop/game/room.frag#L393), [diffusePortals](src/desktop/game/room.frag#L803), [diffuse](src/desktop/game/room.frag#L1749), [diffuser](src/desktop/game/room.frag#L2925), [digits](src/desktop/game/room.frag#L1112), [dims](src/desktop/game/room.frag#L3340), [dir](src/desktop/game/room.frag#L937), [displayLum](src/desktop/game/room.frag#L3603)
- [displayRgb](src/desktop/game/room.frag#L3604), [dist](src/desktop/game/room.frag#L84), [diverter](src/desktop/game/room.frag#L2490), [done](src/desktop/game/room.frag#L1103), [doorBeverage](src/desktop/game/room.frag#L3481), [doorLed105](src/desktop/game/room.frag#L1398), [doorSpill105](src/desktop/game/room.frag#L175), [doorZ](src/desktop/game/room.frag#L2759), [door](src/desktop/game/room.frag#L272), [dose](src/desktop/game/room.frag#L2887)
- [dotD](src/desktop/game/room.frag#L3447), [dots](src/desktop/game/room.frag#L1673), [down](src/desktop/game/room.frag#L1010), [drain](src/desktop/game/room.frag#L1378), [drawerTowel2](src/desktop/game/room.frag#L3166), [drift](src/desktop/game/room.frag#L881), [drink](src/desktop/game/room.frag#L1744), [drop](src/desktop/game/room.frag#L1441), [dryFoot](src/desktop/game/room.frag#L1858), [dryScatter](src/desktop/game/room.frag#L3218)
- [dryVisibility](src/desktop/game/room.frag#L2149), [dw](src/desktop/game/room.frag#L977), [dxContinuous](src/desktop/game/room.frag#L573), [dxOriginal](src/desktop/game/room.frag#L574), [dx](src/desktop/game/room.frag#L104), [dye2](src/desktop/game/room.frag#L3170), [e](src/desktop/game/room.frag#L1023), [ed](src/desktop/game/room.frag#L2294), [edge145](src/desktop/game/room.frag#L3351), [egg](src/desktop/game/room.frag#L3248)
- [emboss](src/desktop/game/room.frag#L3557), [emit](src/desktop/game/room.frag#L3072), [end258](src/desktop/game/room.frag#L2519), [endSpan](src/desktop/game/room.frag#L2640), [end](src/desktop/game/room.frag#L2977), [ends](src/desktop/game/room.frag#L935), [entryEnergy](src/desktop/game/room.frag#L792), [entryInterior](src/desktop/game/room.frag#L2573), [entryLevel](src/desktop/game/room.frag#L2981), [eveningWarmth](src/desktop/game/room.frag#L327)
- [evening](src/desktop/game/room.frag#L2792), [exact](src/desktop/game/room.frag#L1840), [exteriorPane](src/desktop/game/room.frag#L1969), [eye49](src/desktop/game/room.frag#L895), [eyeNormal](src/desktop/game/room.frag#L1943), [fLocal](src/desktop/game/room.frag#L1477), [fPixel](src/desktop/game/room.frag#L1478), [fTile](src/desktop/game/room.frag#L1475), [fabricLift](src/desktop/game/room.frag#L2890), [face](src/desktop/game/room.frag#L1803)
- [facingWet49](src/desktop/game/room.frag#L2525), [fall49](src/desktop/game/room.frag#L2235), [fall](src/desktop/game/room.frag#L1442), [farDepth](src/desktop/game/room.frag#L862), [farP](src/desktop/game/room.frag#L88), [feather](src/desktop/game/room.frag#L771), [feet](src/desktop/game/room.frag#L2903), [field](src/desktop/game/room.frag#L1391), [film49](src/desktop/game/room.frag#L2528), [filter](src/desktop/game/room.frag#L1446)
- [fine](src/desktop/game/room.frag#L3562), [first](src/desktop/game/room.frag#L423), [fixedLocalUp](src/desktop/game/room.frag#L1841), [fixedRight](src/desktop/game/room.frag#L779), [flash](src/desktop/game/room.frag#L2018), [flatBottle](src/desktop/game/room.frag#L1491), [fleck](src/desktop/game/room.frag#L1544), [floorTone](src/desktop/game/room.frag#L3306), [floorWeight](src/desktop/game/room.frag#L1011), [flow](src/desktop/game/room.frag#L1336)
- [foamDose](src/desktop/game/room.frag#L2252), [foam](src/desktop/game/room.frag#L1984), [fold](src/desktop/game/room.frag#L1319), [folded2](src/desktop/game/room.frag#L3165), [foldedLinen](src/desktop/game/room.frag#L2414), [foodContact107](src/desktop/game/room.frag#L202), [foodFoot107](src/desktop/game/room.frag#L198), [foodSoft107](src/desktop/game/room.frag#L194), [footprint2](src/desktop/game/room.frag#L2395), [fraction](src/desktop/game/room.frag#L1835)
- [frameSurface](src/desktop/game/room.frag#L2755), [frames](src/desktop/game/room.frag#L1034), [fres](src/desktop/game/room.frag#L1384), [fresh](src/desktop/game/room.frag#L2262), [fridgeContact101](src/desktop/game/room.frag#L260), [fridgeInnerDoor](src/desktop/game/room.frag#L3480), [fridgeInside](src/desktop/game/room.frag#L3479), [fridgeLevel](src/desktop/game/room.frag#L3476), [fridgeOpen](src/desktop/game/room.frag#L3477), [frontGate](src/desktop/game/room.frag#L3487)
- [frontPrint](src/desktop/game/room.frag#L1498), [g2](src/desktop/game/room.frag#L1607), [g](src/desktop/game/room.frag#L422), [galleyWeight](src/desktop/game/room.frag#L985), [gamut](src/desktop/game/room.frag#L3607), [gate](src/desktop/game/room.frag#L2873), [gauge](src/desktop/game/room.frag#L1426), [glassAlpha](src/desktop/game/room.frag#L1785), [glassColor](src/desktop/game/room.frag#L1771), [glassSky](src/desktop/game/room.frag#L1626)
- [glossy](src/desktop/game/room.frag#L1386), [glyph](src/desktop/game/room.frag#L1125), [grainF](src/desktop/game/room.frag#L3555), [grainST](src/desktop/game/room.frag#L572), [grainUV](src/desktop/game/room.frag#L570), [grate](src/desktop/game/room.frag#L1789), [gridAlpha](src/desktop/game/room.frag#L1784), [grid](src/desktop/game/room.frag#L1234), [grip209](src/desktop/game/room.frag#L2494), [grip](src/desktop/game/room.frag#L3560)
- [group](src/desktop/game/room.frag#L1450), [gx](src/desktop/game/room.frag#L357), [halfLine](src/desktop/game/room.frag#L1438), [hallEnergy](src/desktop/game/room.frag#L788), [hallFront](src/desktop/game/room.frag#L2567), [hallLintel](src/desktop/game/room.frag#L2568), [hallRoofEdge](src/desktop/game/room.frag#L2570), [hallSunTile](src/desktop/game/room.frag#L377), [hand49](src/desktop/game/room.frag#L1424), [head](src/desktop/game/room.frag#L2746)
- [heat](src/desktop/game/room.frag#L1329), [heel](src/desktop/game/room.frag#L1815), [held](src/desktop/game/room.frag#L139), [hem49](src/desktop/game/room.frag#L2526), [hemWeight](src/desktop/game/room.frag#L2127), [highballShell](src/desktop/game/room.frag#L1938), [hinge](src/desktop/game/room.frag#L180), [hitDoor](src/desktop/game/room.frag#L1061), [hotBand](src/desktop/game/room.frag#L3403), [hung2](src/desktop/game/room.frag#L3163)
- [i](src/desktop/game/room.frag#L1276), [index](src/desktop/game/room.frag#L3446), [influence](src/desktop/game/room.frag#L3430), [ink](src/desktop/game/room.frag#L3184), [inner](src/desktop/game/room.frag#L1799), [insideStock](src/desktop/game/room.frag#L3478), [inside](src/desktop/game/room.frag#L1745), [interior](src/desktop/game/room.frag#L1946), [inv](src/desktop/game/room.frag#L143), [inward](src/desktop/game/room.frag#L3623)
- [ior](src/desktop/game/room.frag#L1851), [item](src/desktop/game/room.frag#L1488), [ivory](src/desktop/game/room.frag#L1182), [jambDist](src/desktop/game/room.frag#L3100), [jamb](src/desktop/game/room.frag#L2745), [jn](src/desktop/game/room.frag#L1986), [junction](src/desktop/game/room.frag#L3500), [k](src/desktop/game/room.frag#L102), [key145](src/desktop/game/room.frag#L3356), [lace](src/desktop/game/room.frag#L2004)
- [lampIndex](src/desktop/game/room.frag#L3407), [lane49](src/desktop/game/room.frag#L2527), [lane](src/desktop/game/room.frag#L1328), [largeRoom](src/desktop/game/room.frag#L2586), [lateral](src/desktop/game/room.frag#L156), [latteFoam](src/desktop/game/room.frag#L1173), [latteHeart](src/desktop/game/room.frag#L1166), [latteInk](src/desktop/game/room.frag#L1162), [latteOval](src/desktop/game/room.frag#L1163), [leaf](src/desktop/game/room.frag#L2966)
- [ledPos](src/desktop/game/room.frag#L3408), [left](src/desktop/game/room.frag#L780), [legacy](src/desktop/game/room.frag#L3094), [lens](src/desktop/game/room.frag#L1149), [level](src/desktop/game/room.frag#L1373), [lever](src/desktop/game/room.frag#L2493), [life](src/desktop/game/room.frag#L1242), [light98](src/desktop/game/room.frag#L3231), [lightAt](src/desktop/game/room.frag#L3483), [lightDir](src/desktop/game/room.frag#L1385)
- [lightLine](src/desktop/game/room.frag#L1895), [light](src/desktop/game/room.frag#L996), [limit](src/desktop/game/room.frag#L380), [lineIntegral](src/desktop/game/room.frag#L936), [linenGrad](src/desktop/game/room.frag#L319), [linger](src/desktop/game/room.frag#L1248), [lint](src/desktop/game/room.frag#L1788), [lipDark](src/desktop/game/room.frag#L1896), [lip](src/desktop/game/room.frag#L1531), [liquidBase](src/desktop/game/room.frag#L1866)
- [liquidMeniscus](src/desktop/game/room.frag#L1757), [liquidPlane106](src/desktop/game/room.frag#L148), [liquidTone](src/desktop/game/room.frag#L1873), [liquid](src/desktop/game/room.frag#L1751), [lit](src/desktop/game/room.frag#L1247), [liveDisplay](src/desktop/game/room.frag#L3068), [live](src/desktop/game/room.frag#L2003), [lobe](src/desktop/game/room.frag#L997), [localBounce](src/desktop/game/room.frag#L2806), [localDisplay](src/desktop/game/room.frag#L3067)
- [localFalloff](src/desktop/game/room.frag#L3486), [localLight](src/desktop/game/room.frag#L3267), [localLivingLight](src/desktop/game/room.frag#L717), [longitudinal](src/desktop/game/room.frag#L3454), [lowLight](src/desktop/game/room.frag#L1909), [lower258](src/desktop/game/room.frag#L2532), [lower](src/desktop/game/room.frag#L206), [lum](src/desktop/game/room.frag#L3147), [luma](src/desktop/game/room.frag#L516), [luminance](src/desktop/game/room.frag#L2454)
- [ly](src/desktop/game/room.frag#L105), [m](src/desktop/game/room.frag#L436), [mainWindowShaft](src/desktop/game/room.frag#L839), [mark](src/desktop/game/room.frag#L1151), [masking](src/desktop/game/room.frag#L3632), [matContact](src/desktop/game/room.frag#L3140), [matEdge](src/desktop/game/room.frag#L3139), [meniscus](src/desktop/game/room.frag#L1387), [milk](src/desktop/game/room.frag#L1189), [minuteOfDay](src/desktop/game/room.frag#L1666)
- [modeAt](src/desktop/game/room.frag#L1143), [modePilot](src/desktop/game/room.frag#L1144), [monster102](src/desktop/game/room.frag#L1492), [monster](src/desktop/game/room.frag#L3537), [morningWarmth](src/desktop/game/room.frag#L323), [movingBathMetal209](src/desktop/game/room.frag#L2473), [nap](src/desktop/game/room.frag#L3279), [narrow](src/desktop/game/room.frag#L3126), [nearFade](src/desktop/game/room.frag#L3268), [nearP](src/desktop/game/room.frag#L87)
- [nearPane](src/desktop/game/room.frag#L754), [nearX](src/desktop/game/room.frag#L2614), [nearZ](src/desktop/game/room.frag#L2615), [near](src/desktop/game/room.frag#L1006), [neckReflection](src/desktop/game/room.frag#L1912), [neck](src/desktop/game/room.frag#L1908), [nn](src/desktop/game/room.frag#L2397), [norm](src/desktop/game/room.frag#L441), [oat](src/desktop/game/room.frag#L2185), [oil](src/desktop/game/room.frag#L3246)
- [oldPost](src/desktop/game/room.frag#L3093), [opacity](src/desktop/game/room.frag#L1295), [opalY](src/desktop/game/room.frag#L2924), [open](src/desktop/game/room.frag#L1027), [opened](src/desktop/game/room.frag#L176), [opticalAbsorb](src/desktop/game/room.frag#L1871), [outsideRain](src/desktop/game/room.frag#L80), [outward](src/desktop/game/room.frag#L1957), [oven79Bar](src/desktop/game/room.frag#L1072), [oven79Digit](src/desktop/game/room.frag#L1089)
- [oven79Mask](src/desktop/game/room.frag#L1077), [oven79Screen](src/desktop/game/room.frag#L1101), [overheadReceiver](src/desktop/game/room.frag#L2804), [palm](src/desktop/game/room.frag#L3201), [panScan](src/desktop/game/room.frag#L3244), [paneHit](src/desktop/game/room.frag#L1617), [paneRain](src/desktop/game/room.frag#L91), [panel](src/desktop/game/room.frag#L1821), [partitionEdge101](src/desktop/game/room.frag#L2973), [passage](src/desktop/game/room.frag#L2877)
- [pathWet](src/desktop/game/room.frag#L1856), [path](src/desktop/game/room.frag#L1857), [paused](src/desktop/game/room.frag#L1104), [peak](src/desktop/game/room.frag#L3606), [penumbra](src/desktop/game/room.frag#L845), [perimeterShade](src/desktop/game/room.frag#L2982), [phase](src/desktop/game/room.frag#L384), [pile222](src/desktop/game/room.frag#L2516), [plane](src/desktop/game/room.frag#L154), [plume](src/desktop/game/room.frag#L884)
- [pocketWindow](src/desktop/game/room.frag#L776), [pointLight](src/desktop/game/room.frag#L1814), [pool](src/desktop/game/room.frag#L722), [portalSurface](src/desktop/game/room.frag#L784), [portalWindow](src/desktop/game/room.frag#L768), [pos](src/desktop/game/room.frag#L382), [pot](src/desktop/game/room.frag#L3398), [pressure258](src/desktop/game/room.frag#L1425), [printed](src/desktop/game/room.frag#L3540), [probe](src/desktop/game/room.frag#L1051)
- [programSeconds](src/desktop/game/room.frag#L1106), [pulses](src/desktop/game/room.frag#L1367), [px](src/desktop/game/room.frag#L2053), [quartzWhite209](src/desktop/game/room.frag#L2509), [r49](src/desktop/game/room.frag#L892), [rack](src/desktop/game/room.frag#L267), [rad](src/desktop/game/room.frag#L3210), [rail](src/desktop/game/room.frag#L3495), [rainHash](src/desktop/game/room.frag#L68), [rainLayer](src/desktop/game/room.frag#L69)
- [rainy](src/desktop/game/room.frag#L2455), [rate](src/desktop/game/room.frag#L2499), [ratioStep](src/desktop/game/room.frag#L426), [ratio](src/desktop/game/room.frag#L425), [rawPeak](src/desktop/game/room.frag#L3581), [rayUp](src/desktop/game/room.frag#L1855), [rd](src/desktop/game/room.frag#L1042), [readable](src/desktop/game/room.frag#L1693), [rearFlat](src/desktop/game/room.frag#L1497), [receiver](src/desktop/game/room.frag#L2749)
- [refView](src/desktop/game/room.frag#L1372), [reference](src/desktop/game/room.frag#L3148), [reflectedMix](src/desktop/game/room.frag#L1878), [reflectedSun](src/desktop/game/room.frag#L2734), [remain](src/desktop/game/room.frag#L1107), [rest](src/desktop/game/room.frag#L2909), [result](src/desktop/game/room.frag#L804), [returnLight](src/desktop/game/room.frag#L1610), [revealPlaster](src/desktop/game/room.frag#L2757), [rfrac](src/desktop/game/room.frag#L1364)
- [rgb](src/desktop/game/room.frag#L1829), [ridges](src/desktop/game/room.frag#L3561), [right](src/desktop/game/room.frag#L1109), [ripple](src/desktop/game/room.frag#L1301), [roofInset](src/desktop/game/room.frag#L2587), [roomID](src/desktop/game/room.frag#L2286), [roomReflection](src/desktop/game/room.frag#L1390), [rough](src/desktop/game/room.frag#L3295), [rowA](src/desktop/game/room.frag#L536), [rowB](src/desktop/game/room.frag#L539)
- [rowC](src/desktop/game/room.frag#L542), [rowSum](src/desktop/game/room.frag#L437), [rowWeight](src/desktop/game/room.frag#L438), [rowX](src/desktop/game/room.frag#L388), [rowY](src/desktop/game/room.frag#L389), [rr](src/desktop/game/room.frag#L1176), [rstrip](src/desktop/game/room.frag#L3549), [rtc](src/desktop/game/room.frag#L1105), [rugContact](src/desktop/game/room.frag#L2634), [run](src/desktop/game/room.frag#L1102)
- [runner](src/desktop/game/room.frag#L3631), [rw](src/desktop/game/room.frag#L356), [rx](src/desktop/game/room.frag#L353), [ry](src/desktop/game/room.frag#L354), [rz](src/desktop/game/room.frag#L355), [s](src/desktop/game/room.frag#L209), [sampleTone](src/desktop/game/room.frag#L3145), [sampledUV](src/desktop/game/room.frag#L571), [satinPull](src/desktop/game/room.frag#L2539), [scan](src/desktop/game/room.frag#L3229)
- [screenBrightness](src/desktop/game/room.frag#L1663), [sd](src/desktop/game/room.frag#L3413), [seatHit](src/desktop/game/room.frag#L1642), [selected](src/desktop/game/room.frag#L958), [sensor](src/desktop/game/room.frag#L2864), [sewn](src/desktop/game/room.frag#L2182), [shadeFeet](src/desktop/game/room.frag#L2905), [shape](src/desktop/game/room.frag#L1322), [sheen](src/desktop/game/room.frag#L100), [shelfY](src/desktop/game/room.frag#L2902)
- [shelf](src/desktop/game/room.frag#L264), [shimmer](src/desktop/game/room.frag#L1454), [shoeZ](src/desktop/game/room.frag#L2911), [shortPath](src/desktop/game/room.frag#L1867), [shoulder](src/desktop/game/room.frag#L1816), [side222](src/desktop/game/room.frag#L2521), [sideBand](src/desktop/game/room.frag#L2645), [sideContact](src/desktop/game/room.frag#L2646), [sideGlare](src/desktop/game/room.frag#L1690), [sideNormal](src/desktop/game/room.frag#L1818)
- [sideSpan](src/desktop/game/room.frag#L2644), [sideThrough](src/desktop/game/room.frag#L1872), [sideseam](src/desktop/game/room.frag#L2126), [sigma](src/desktop/game/room.frag#L420), [silk](src/desktop/game/room.frag#L2500), [site](src/desktop/game/room.frag#L273), [skyLevel](src/desktop/game/room.frag#L334), [slopeLight](src/desktop/game/room.frag#L1380), [slope](src/desktop/game/room.frag#L359), [smoked](src/desktop/game/room.frag#L1787)
- [soaked](src/desktop/game/room.frag#L1382), [sofa](src/desktop/game/room.frag#L1646), [soft](src/desktop/game/room.frag#L278), [soles](src/desktop/game/room.frag#L2912), [sparkle](src/desktop/game/room.frag#L2014), [spec](src/desktop/game/room.frag#L1823), [spillThrough](src/desktop/game/room.frag#L2812), [spin49](src/desktop/game/room.frag#L894), [spiral49](src/desktop/game/room.frag#L893), [spots](src/desktop/game/room.frag#L3191)
- [spray](src/desktop/game/room.frag#L1421), [sq](src/desktop/game/room.frag#L3426), [square](src/desktop/game/room.frag#L3528), [stable](src/desktop/game/room.frag#L1241), [stepLight](src/desktop/game/room.frag#L3449), [stillTowel2](src/desktop/game/room.frag#L3168), [stitches](src/desktop/game/room.frag#L2220), [stone](src/desktop/game/room.frag#L1535), [strip](src/desktop/game/room.frag#L1813), [stroke](src/desktop/game/room.frag#L2258)
- [structureCavity](src/desktop/game/room.frag#L2604), [structure](src/desktop/game/room.frag#L2601), [studioEnergy](src/desktop/game/room.frag#L798), [studio](src/desktop/game/room.frag#L2801), [sumDistance](src/desktop/game/room.frag#L400), [support](src/desktop/game/room.frag#L3499), [surf](src/desktop/game/room.frag#L1371), [swish](src/desktop/game/room.frag#L1468), [t0](src/desktop/game/room.frag#L85), [tag](src/desktop/game/room.frag#L3519)
- [tail](src/desktop/game/room.frag#L2307), [taper](src/desktop/game/room.frag#L1457), [tc](src/desktop/game/room.frag#L1616), [temp](src/desktop/game/room.frag#L2491), [texelSpan](src/desktop/game/room.frag#L2223), [thick](src/desktop/game/room.frag#L1925), [thin](src/desktop/game/room.frag#L1223), [throat](src/desktop/game/room.frag#L1379), [throughColor](src/desktop/game/room.frag#L1885), [through](src/desktop/game/room.frag#L940)
- [tileSize](src/desktop/game/room.frag#L378), [tip](src/desktop/game/room.frag#L2259), [toiletWhite209](src/desktop/game/room.frag#L2507), [toneZone172](src/desktop/game/room.frag#L3596), [topTape](src/desktop/game/room.frag#L2125), [tp](src/desktop/game/room.frag#L1615), [track](src/desktop/game/room.frag#L1154), [trail](src/desktop/game/room.frag#L106), [transmissionBeer](src/desktop/game/room.frag#L1870), [transmission](src/desktop/game/room.frag#L1825)
- [transmitted](src/desktop/game/room.frag#L1755), [transportBounceLite](src/desktop/game/room.frag#L992), [transportBounce](src/desktop/game/room.frag#L1000), [transportBounds](src/desktop/game/room.frag#L951), [transportFloor](src/desktop/game/room.frag#L957), [transportHallPane](src/desktop/game/room.frag#L1026), [transportIncident](src/desktop/game/room.frag#L975), [transportProbe](src/desktop/game/room.frag#L1037), [transportRect](src/desktop/game/room.frag#L1022), [transportRoom](src/desktop/game/room.frag#L2821)
- [transportSky](src/desktop/game/room.frag#L971), [transportWall](src/desktop/game/room.frag#L964), [transportZone](src/desktop/game/room.frag#L948), [travel](src/desktop/game/room.frag#L1043), [travelling](src/desktop/game/room.frag#L1388), [trayY](src/desktop/game/room.frag#L2910), [tubWhite209](src/desktop/game/room.frag#L2505), [u](src/desktop/game/room.frag#L1194), [upperRoof](src/desktop/game/room.frag#L2594), [upperWall](src/desktop/game/room.frag#L2597)
- [upper](src/desktop/game/room.frag#L733), [uvArt](src/desktop/game/room.frag#L522), [uvCold](src/desktop/game/room.frag#L1255), [ux](src/desktop/game/room.frag#L1506), [verticalPlaster](src/desktop/game/room.frag#L2608), [vertical](src/desktop/game/room.frag#L184), [viewSpec](src/desktop/game/room.frag#L3575), [visibleLine](src/desktop/game/room.frag#L1893), [visibleNeck](src/desktop/game/room.frag#L1911), [w0](src/desktop/game/room.frag#L424)
- [w12](src/desktop/game/room.frag#L534), [w1](src/desktop/game/room.frag#L427), [w2](src/desktop/game/room.frag#L428), [w3](src/desktop/game/room.frag#L429), [w](src/desktop/game/room.frag#L1197), [wallDist](src/desktop/game/room.frag#L731), [wallDistance](src/desktop/game/room.frag#L3494), [wallMask](src/desktop/game/room.frag#L1859), [wallPlane](src/desktop/game/room.frag#L2596), [wallTone](src/desktop/game/room.frag#L3307)
- [wallTrimMask](src/desktop/game/room.frag#L2743), [wallWeight](src/desktop/game/room.frag#L1015), [wardrobeLocalZ](src/desktop/game/room.frag#L2865), [wardrobeRightBay](src/desktop/game/room.frag#L2862), [warmSet2](src/desktop/game/room.frag#L3162), [wave](src/desktop/game/room.frag#L905), [waves49](src/desktop/game/room.frag#L2236), [wcRim258](src/desktop/game/room.frag#L1274), [weak](src/desktop/game/room.frag#L1368), [weights](src/desktop/game/room.frag#L2398)
- [westBedroomPlaster172](src/desktop/game/room.frag#L3591), [wet258](src/desktop/game/room.frag#L2533), [wetAlpha](src/desktop/game/room.frag#L1877), [wetRayFraction106](src/desktop/game/room.frag#L166), [wetRgb](src/desktop/game/room.frag#L1879), [wet](src/desktop/game/room.frag#L1847), [wetted](src/desktop/game/room.frag#L1862), [windowGlare](src/desktop/game/room.frag#L1691), [wrapScale](src/desktop/game/room.frag#L1508), [wrinkles](src/desktop/game/room.frag#L1178)
- [writeEdge](src/desktop/game/room.frag#L1220), [wt](src/desktop/game/room.frag#L3633), [wtail](src/desktop/game/room.frag#L430), [x2](src/desktop/game/room.frag#L1168), [xy](src/desktop/game/room.frag#L1258), [yface](src/desktop/game/room.frag#L1046), [yy](src/desktop/game/room.frag#L75), [z0](src/desktop/game/room.frag#L2867), [zScale](src/desktop/game/room.frag#L390), [zenith](src/desktop/game/room.frag#L2362)

</details>

<details>
<summary>src/desktop/game/room.vert</summary>

**New name**

- [aa](src/desktop/game/room.vert#L608), [actualReach](src/desktop/game/room.vert#L895), [age](src/desktop/game/room.vert#L887), [agitation](src/desktop/game/room.vert#L2592), [air](src/desktop/game/room.vert#L517), [amount](src/desktop/game/room.vert#L838), [amplitude](src/desktop/game/room.vert#L458), [aperture](src/desktop/game/room.vert#L511), [arch](src/desktop/game/room.vert#L2508), [artFront](src/desktop/game/room.vert#L1375)
- [artTag](src/desktop/game/room.vert#L1374), [artTop](src/desktop/game/room.vert#L1376), [at](src/desktop/game/room.vert#L1160), [author](src/desktop/game/room.vert#L1399), [baseV](src/desktop/game/room.vert#L1395), [baseWorldY](src/desktop/game/room.vert#L1717), [base](src/desktop/game/room.vert#L528), [bathFixture192Widths](src/desktop/game/room.vert#L276), [bathHandSpot49](src/desktop/game/room.vert#L297), [bathPressure258](src/desktop/game/room.vert#L289)
- [bathRing49](src/desktop/game/room.vert#L303), [bathShower202Dry](src/desktop/game/room.vert#L362), [bathShower202Footprint](src/desktop/game/room.vert#L287), [bathShower202Landing](src/desktop/game/room.vert#L288), [bathSpoutSpot258](src/desktop/game/room.vert#L292), [beam](src/desktop/game/room.vert#L766), [bedroomCurtainBreeze](src/desktop/game/room.vert#L506), [bedroomCurtainPanel](src/desktop/game/room.vert#L527), [bedroomCurtainTangent](src/desktop/game/room.vert#L542), [bendArm](src/desktop/game/room.vert#L2762)
- [blade](src/desktop/game/room.vert#L794), [blend](src/desktop/game/room.vert#L1862), [board](src/desktop/game/room.vert#L1803), [bodyDepth](src/desktop/game/room.vert#L411), [bottom](src/desktop/game/room.vert#L398), [bounce](src/desktop/game/room.vert#L1471), [boundary](src/desktop/game/room.vert#L2512), [branch](src/desktop/game/room.vert#L1268), [breeze](src/desktop/game/room.vert#L536), [brew](src/desktop/game/room.vert#L2113)
- [budget](src/desktop/game/room.vert#L531), [buoyant](src/desktop/game/room.vert#L1422), [canScale](src/desktop/game/room.vert#L1756), [can](src/desktop/game/room.vert#L1572), [canonical](src/desktop/game/room.vert#L1693), [cap](src/desktop/game/room.vert#L1672), [carried](src/desktop/game/room.vert#L1325), [carryingBreakfast](src/desktop/game/room.vert#L1806), [carryingSoup](src/desktop/game/room.vert#L1805), [catchWater](src/desktop/game/room.vert#L1246)
- [clock](src/desktop/game/room.vert#L886), [closure](src/desktop/game/room.vert#L1011), [clothNormal](src/desktop/game/room.vert#L2496), [clothWave222](src/desktop/game/room.vert#L1196), [contact](src/desktop/game/room.vert#L2148), [corner](src/desktop/game/room.vert#L898), [crest](src/desktop/game/room.vert#L1396), [crown](src/desktop/game/room.vert#L457), [crushSlot](src/desktop/game/room.vert#L1688), [crush](src/desktop/game/room.vert#L1690)
- [crushed](src/desktop/game/room.vert#L1689), [cup](src/desktop/game/room.vert#L1874), [current](src/desktop/game/room.vert#L446), [curtainHem85](src/desktop/game/room.vert#L474), [curtainLegacyPanel](src/desktop/game/room.vert#L391), [curtainLegacyTangent](src/desktop/game/room.vert#L435), [curtainPanel](src/desktop/game/room.vert#L407), [curtainRailFollow](src/desktop/game/room.vert#L491), [curtainSpan](src/desktop/game/room.vert#L387), [curtainTangent](src/desktop/game/room.vert#L440)
- [curve](src/desktop/game/room.vert#L1100), [cutoff](src/desktop/game/room.vert#L1721), [cuts](src/desktop/game/room.vert#L2149), [cx](src/desktop/game/room.vert#L1180), [cy](src/desktop/game/room.vert#L821), [deep](src/desktop/game/room.vert#L1705), [depth](src/desktop/game/room.vert#L338), [dest](src/desktop/game/room.vert#L1865), [diff](src/desktop/game/room.vert#L1315), [digit](src/desktop/game/room.vert#L1440)
- [dir](src/desktop/game/room.vert#L1712), [distance](src/desktop/game/room.vert#L510), [doneness](src/desktop/game/room.vert#L2096), [dose](src/desktop/game/room.vert#L2597), [draw](src/desktop/game/room.vert#L1420), [drawer](src/desktop/game/room.vert#L830), [drift](src/desktop/game/room.vert#L923), [drop](src/desktop/game/room.vert#L1075), [dropping](src/desktop/game/room.vert#L1504), [dry](src/desktop/game/room.vert#L379)
- [dx](src/desktop/game/room.vert#L965), [e](src/desktop/game/room.vert#L305), [edge222](src/desktop/game/room.vert#L1195), [edgeDepth](src/desktop/game/room.vert#L414), [edge](src/desktop/game/room.vert#L462), [emission](src/desktop/game/room.vert#L1414), [envelope](src/desktop/game/room.vert#L942), [exposed49](src/desktop/game/room.vert#L1309), [extent](src/desktop/game/room.vert#L1400), [fabricLayer](src/desktop/game/room.vert#L951)
- [face](src/desktop/game/room.vert#L476), [facing](src/desktop/game/room.vert#L428), [fallTo](src/desktop/game/room.vert#L911), [farEdge](src/desktop/game/room.vert#L2087), [feed](src/desktop/game/room.vert#L2574), [fill](src/desktop/game/room.vert#L1610), [filled](src/desktop/game/room.vert#L1462), [first](src/desktop/game/room.vert#L1882), [flags](src/desktop/game/room.vert#L1901), [flip](src/desktop/game/room.vert#L2080)
- [floorY](src/desktop/game/room.vert#L892), [flow](src/desktop/game/room.vert#L1245), [flutter](src/desktop/game/room.vert#L516), [foamEdge](src/desktop/game/room.vert#L2589), [foodArtStockUv](src/desktop/game/room.vert#L670), [footprint](src/desktop/game/room.vert#L2570), [frac](src/desktop/game/room.vert#L1696), [fresh49](src/desktop/game/room.vert#L1311), [fresh](src/desktop/game/room.vert#L2608), [fringe](src/desktop/game/room.vert#L906)
- [from](src/desktop/game/room.vert#L1017), [fruitCode](src/desktop/game/room.vert#L1525), [full](src/desktop/game/room.vert#L736), [fullness](src/desktop/game/room.vert#L393), [g](src/desktop/game/room.vert#L1308), [hallCurtainPanel](src/desktop/game/room.vert#L445), [hallCurtainTangent](src/desktop/game/room.vert#L484), [hallPhysicsPanel](src/desktop/game/room.vert#L547), [hallPhysicsTangent](src/desktop/game/room.vert#L553), [handLanding](src/desktop/game/room.vert#L864)
- [handRing](src/desktop/game/room.vert#L868), [handShower](src/desktop/game/room.vert#L860), [hand](src/desktop/game/room.vert#L318), [hardware](src/desktop/game/room.vert#L1014), [head205](src/desktop/game/room.vert#L861), [heading](src/desktop/game/room.vert#L449), [height](src/desktop/game/room.vert#L479), [hem49](src/desktop/game/room.vert#L1310), [hemFall](src/desktop/game/room.vert#L413), [hem](src/desktop/game/room.vert#L113)
- [hi](src/desktop/game/room.vert#L1720), [hitTime](src/desktop/game/room.vert#L932), [hn](src/desktop/game/room.vert#L1034), [home](src/desktop/game/room.vert#L889), [hoseBend205](src/desktop/game/room.vert#L354), [hoseCubic205](src/desktop/game/room.vert#L346), [hoseRest205](src/desktop/game/room.vert#L349), [hoseRotate205](src/desktop/game/room.vert#L358), [id](src/desktop/game/room.vert#L1253), [impact258](src/desktop/game/room.vert#L922)
- [impact](src/desktop/game/room.vert#L878), [inAir](src/desktop/game/room.vert#L894), [inHand](src/desktop/game/room.vert#L1849), [inMix](src/desktop/game/room.vert#L1482), [inPot](src/desktop/game/room.vert#L2160), [inSupport](src/desktop/game/room.vert#L1850), [index](src/desktop/game/room.vert#L873), [inlet](src/desktop/game/room.vert#L1419), [inner258](src/desktop/game/room.vert#L1305), [inner](src/desktop/game/room.vert#L1640)
- [intake](src/desktop/game/room.vert#L1430), [interior](src/desktop/game/room.vert#L750), [into](src/desktop/game/room.vert#L1627), [j](src/desktop/game/room.vert#L2047), [jet](src/desktop/game/room.vert#L299), [job](src/desktop/game/room.vert#L2003), [kettleOrigin](src/desktop/game/room.vert#L1813), [kettleSite](src/desktop/game/room.vert#L1814), [kettleTilt](src/desktop/game/room.vert#L1830), [kettleYaw](src/desktop/game/room.vert#L1829)
- [knees](src/desktop/game/room.vert#L110), [knife](src/desktop/game/room.vert#L2136), [label](src/desktop/game/room.vert#L1438), [lane](src/desktop/game/room.vert#L1397), [lap](src/desktop/game/room.vert#L425), [lateral](src/desktop/game/room.vert#L1718), [launch](src/desktop/game/room.vert#L891), [lead](src/desktop/game/room.vert#L400), [leading](src/desktop/game/room.vert#L424), [len](src/desktop/game/room.vert#L1711)
- [lever](src/desktop/game/room.vert#L493), [lid](src/desktop/game/room.vert#L727), [liftBreakfast](src/desktop/game/room.vert#L2069), [lip](src/desktop/game/room.vert#L1624), [liquid105Count](src/desktop/game/room.vert#L591), [liquid105Place](src/desktop/game/room.vert#L624), [liquid105RowZ](src/desktop/game/room.vert#L596), [liquid105Row](src/desktop/game/room.vert#L592), [liquid105Shape](src/desktop/game/room.vert#L600), [liquidCurve103](src/desktop/game/room.vert#L568)
- [liquidRadius103](src/desktop/game/room.vert#L575), [lo](src/desktop/game/room.vert#L364), [localRipple](src/desktop/game/room.vert#L2593), [localUp](src/desktop/game/room.vert#L1701), [localY](src/desktop/game/room.vert#L764), [local](src/desktop/game/room.vert#L1499), [locality](src/desktop/game/room.vert#L512), [lodTagged](src/desktop/game/room.vert#L1681), [matching](src/desktop/game/room.vert#L2109), [midRail](src/desktop/game/room.vert#L1935)
- [mid](src/desktop/game/room.vert#L1739), [mixed](src/desktop/game/room.vert#L1528), [modeDial](src/desktop/game/room.vert#L837), [monster](src/desktop/game/room.vert#L1680), [motionCode](src/desktop/game/room.vert#L2008), [motion](src/desktop/game/room.vert#L2009), [mouth](src/desktop/game/room.vert#L1887), [movingPart](src/desktop/game/room.vert#L1687), [movingVessel](src/desktop/game/room.vert#L1463), [moving](src/desktop/game/room.vert#L1158)
- [narrow](src/desktop/game/room.vert#L2129), [neck](src/desktop/game/room.vert#L960), [nose](src/desktop/game/room.vert#L1625), [nozzle205](src/desktop/game/room.vert#L915), [nozzleTravel](src/desktop/game/room.vert#L863), [nozzle](src/desktop/game/room.vert#L298), [o](src/desktop/game/room.vert#L621), [opacity](src/desktop/game/room.vert#L1257), [opened](src/desktop/game/room.vert#L1332), [openingZ](src/desktop/game/room.vert#L509)
- [outward](src/desktop/game/room.vert#L2495), [packetHeld](src/desktop/game/room.vert#L815), [pairSin](src/desktop/game/room.vert#L454), [paired](src/desktop/game/room.vert#L396), [pan](src/desktop/game/room.vert#L1916), [pass](src/desktop/game/room.vert#L1071), [peel](src/desktop/game/room.vert#L2086), [phi](src/desktop/game/room.vert#L875), [pin](src/desktop/game/room.vert#L1478), [placed](src/desktop/game/room.vert#L1878)
- [plate](src/desktop/game/room.vert#L2013), [plated](src/desktop/game/room.vert#L2064), [plumb](src/desktop/game/room.vert#L466), [pose](src/desktop/game/room.vert#L1459), [pourTea](src/desktop/game/room.vert#L2016), [power](src/desktop/game/room.vert#L319), [pp](src/desktop/game/room.vert#L671), [prepPizza](src/desktop/game/room.vert#L1949), [prep](src/desktop/game/room.vert#L1555), [pressure258](src/desktop/game/room.vert#L865)
- [produce](src/desktop/game/room.vert#L2158), [pry](src/desktop/game/room.vert#L1765), [pullUp](src/desktop/game/room.vert#L958), [pulse](src/desktop/game/room.vert#L1574), [push](src/desktop/game/room.vert#L518), [quiltHeight](src/desktop/game/room.vert#L106), [ra](src/desktop/game/room.vert#L853), [rack](src/desktop/game/room.vert#L1324), [rad](src/desktop/game/room.vert#L1866), [rails](src/desktop/game/room.vert#L1947)
- [ray](src/desktop/game/room.vert#L1977), [rb](src/desktop/game/room.vert#L854), [reach](src/desktop/game/room.vert#L293), [recipe](src/desktop/game/room.vert#L1551), [recoil](src/desktop/game/room.vert#L1275), [redistribution](src/desktop/game/room.vert#L465), [remaining](src/desktop/game/room.vert#L1154), [rfrac](src/desktop/game/room.vert#L748), [rho](src/desktop/game/room.vert#L629), [ribbon](src/desktop/game/room.vert#L1401)
- [rig](src/desktop/game/room.vert#L2772), [ringU](src/desktop/game/room.vert#L1023), [rock](src/desktop/game/room.vert#L2051), [role](src/desktop/game/room.vert#L1331), [roll](src/desktop/game/room.vert#L460), [rot](src/desktop/game/room.vert#L818), [rr](src/desktop/game/room.vert#L337), [rs](src/desktop/game/room.vert#L1581), [rz](src/desktop/game/room.vert#L1353), [s](src/desktop/game/room.vert#L347)
- [safePush](src/desktop/game/room.vert#L522), [safeUp](src/desktop/game/room.vert#L1706), [sag](src/desktop/game/room.vert#L467), [screw](src/desktop/game/room.vert#L1355), [scrubTravel](src/desktop/game/room.vert#L2010), [scrub](src/desktop/game/room.vert#L2007), [sea](src/desktop/game/room.vert#L710), [seatMicrowaveBowl](src/desktop/game/room.vert#L559), [second](src/desktop/game/room.vert#L1439), [section](src/desktop/game/room.vert#L2147)
- [seed](src/desktop/game/room.vert#L884), [segment](src/desktop/game/room.vert#L1441), [served](src/desktop/game/room.vert#L1804), [set](src/desktop/game/room.vert#L1347), [shape](src/desktop/game/room.vert#L1179), [shaped](src/desktop/game/room.vert#L1713), [shift](src/desktop/game/room.vert#L496), [show](src/desktop/game/room.vert#L1553), [shown](src/desktop/game/room.vert#L1444), [sideLag](src/desktop/game/room.vert#L423)
- [sideScrub](src/desktop/game/room.vert#L2011), [sinkBits](src/desktop/game/room.vert#L2002), [sink](src/desktop/game/room.vert#L1491), [site](src/desktop/game/room.vert#L1604), [sliced](src/desktop/game/room.vert#L1807), [slide](src/desktop/game/room.vert#L1146), [slope](src/desktop/game/room.vert#L966), [slot](src/desktop/game/room.vert#L982), [slow](src/desktop/game/room.vert#L515), [smallPhase](src/desktop/game/room.vert#L751)
- [soaked49](src/desktop/game/room.vert#L1312), [soakedHem258](src/desktop/game/room.vert#L767), [softFan222](src/desktop/game/room.vert#L1197), [source](src/desktop/game/room.vert#L1704), [space](src/desktop/game/room.vert#L521), [spatula](src/desktop/game/room.vert#L790), [speed](src/desktop/game/room.vert#L885), [squeeze](src/desktop/game/room.vert#L1784), [srcLen](src/desktop/game/room.vert#L628), [src](src/desktop/game/room.vert#L813)
- [stack](src/desktop/game/room.vert#L447), [start](src/desktop/game/room.vert#L916), [state](src/desktop/game/room.vert#L1550), [station](src/desktop/game/room.vert#L746), [status](src/desktop/game/room.vert#L1153), [steep](src/desktop/game/room.vert#L2110), [stepT](src/desktop/game/room.vert#L1461), [stir](src/desktop/game/room.vert#L1915), [stockFluid](src/desktop/game/room.vert#L1671), [stream205](src/desktop/game/room.vert#L862)
- [strength](src/desktop/game/room.vert#L1031), [stroke](src/desktop/game/room.vert#L2604), [surface](src/desktop/game/room.vert#L2030), [swing](src/desktop/game/room.vert#L1137), [swirl](src/desktop/game/room.vert#L752), [tag](src/desktop/game/room.vert#L1436), [tang](src/desktop/game/room.vert#L2520), [tap108](src/desktop/game/room.vert#L1812), [tapScrub](src/desktop/game/room.vert#L2012), [tape](src/desktop/game/room.vert#L461)
- [taper](src/desktop/game/room.vert#L1740), [teaMove](src/desktop/game/room.vert#L1811), [th](src/desktop/game/room.vert#L2479), [theta](src/desktop/game/room.vert#L631), [thin](src/desktop/game/room.vert#L477), [tk](src/desktop/game/room.vert#L811), [toEye](src/desktop/game/room.vert#L896), [toe](src/desktop/game/room.vert#L2023), [tool115](src/desktop/game/room.vert#L787), [tool](src/desktop/game/room.vert#L1458)
- [top](src/desktop/game/room.vert#L397), [travel](src/desktop/game/room.vert#L507), [trayPacked](src/desktop/game/room.vert#L829), [tray](src/desktop/game/room.vert#L1946), [trimNormal](src/desktop/game/room.vert#L2524), [trim](src/desktop/game/room.vert#L2521), [turn108](src/desktop/game/room.vert#L1815), [twist](src/desktop/game/room.vert#L1356), [uAxis](src/desktop/game/room.vert#L1042), [used](src/desktop/game/room.vert#L1333)
- [vAxis](src/desktop/game/room.vert#L1043), [value](src/desktop/game/room.vert#L1443), [variation](src/desktop/game/room.vert#L1552), [vertical](src/desktop/game/room.vert#L469), [visible](src/desktop/game/room.vert#L2161), [vol](src/desktop/game/room.vert#L1616), [vortex](src/desktop/game/room.vert#L1490), [w](src/desktop/game/room.vert#L279), [waterCatch](src/desktop/game/room.vert#L2022), [water](src/desktop/game/room.vert#L1890)
- [waterfall](src/desktop/game/room.vert#L2024), [waveFade](src/desktop/game/room.vert#L2586), [weightedHem258](src/desktop/game/room.vert#L1198), [weighted](src/desktop/game/room.vert#L468), [wide](src/desktop/game/room.vert#L2130), [wood](src/desktop/game/room.vert#L793), [y0](src/desktop/game/room.vert#L627), [y](src/desktop/game/room.vert#L366), [yaw](src/desktop/game/room.vert#L564), [yogurtFlow](src/desktop/game/room.vert#L2017)
- [yogurt](src/desktop/game/room.vert#L2018), [yuzu](src/desktop/game/room.vert#L711), [z](src/desktop/game/room.vert#L535)

**Edited region**

- [a](src/desktop/game/room.vert#L209), [across](src/desktop/game/room.vert#L108), [angle](src/desktop/game/room.vert#L141), [arc](src/desktop/game/room.vert#L215), [b](src/desktop/game/room.vert#L260), [binding](src/desktop/game/room.vert#L147), [c](src/desktop/game/room.vert#L128), [carrying](src/desktop/game/room.vert#L2159), [center](src/desktop/game/room.vert#L741), [centre](src/desktop/game/room.vert#L791)
- [chest](src/desktop/game/room.vert#L109), [close](src/desktop/game/room.vert#L1682), [cloth](src/desktop/game/room.vert#L2493), [d](src/desktop/game/room.vert#L239), [delta](src/desktop/game/room.vert#L742), [f](src/desktop/game/room.vert#L262), [fade](src/desktop/game/room.vert#L330), [fall](src/desktop/game/room.vert#L264), [fold](src/desktop/game/room.vert#L421), [folds](src/desktop/game/room.vert#L111)
- [gathering](src/desktop/game/room.vert#L2533), [gesture](src/desktop/game/room.vert#L2211), [grip](src/desktop/game/room.vert#L1854), [guard](src/desktop/game/room.vert#L240), [gust](src/desktop/game/room.vert#L907), [h](src/desktop/game/room.vert#L331), [held](src/desktop/game/room.vert#L1605), [high](src/desktop/game/room.vert#L1683), [hinge](src/desktop/game/room.vert#L730), [hit](src/desktop/game/room.vert#L314)
- [i](src/desktop/game/room.vert#L248), [item](src/desktop/game/room.vert#L2146), [k](src/desktop/game/room.vert#L159), [knee](src/desktop/game/room.vert#L166), [lag](src/desktop/game/room.vert#L144), [level](src/desktop/game/room.vert#L745), [lift](src/desktop/game/room.vert#L207), [loft](src/desktop/game/room.vert#L2591), [loose](src/desktop/game/room.vert#L211), [m](src/desktop/game/room.vert#L261)
- [middle](src/desktop/game/room.vert#L744), [occupied](src/desktop/game/room.vert#L2647), [off](src/desktop/game/room.vert#L1052), [offset](src/desktop/game/room.vert#L1655), [outer](src/desktop/game/room.vert#L2252), [p](src/desktop/game/room.vert#L148), [pair](src/desktop/game/room.vert#L416), [part](src/desktop/game/room.vert#L681), [phase](src/desktop/game/room.vert#L418), [pivot](src/desktop/game/room.vert#L807)
- [pouring](src/desktop/game/room.vert#L2557), [press](src/desktop/game/room.vert#L191), [pressed](src/desktop/game/room.vert#L2463), [q](src/desktop/game/room.vert#L203), [r](src/desktop/game/room.vert#L304), [radial](src/desktop/game/room.vert#L142), [radius](src/desktop/game/room.vert#L237), [release](src/desktop/game/room.vert#L1470), [right](src/desktop/game/room.vert#L2335), [rim](src/desktop/game/room.vert#L216)
- [ring](src/desktop/game/room.vert#L238), [ripple](src/desktop/game/room.vert#L256), [rise](src/desktop/game/room.vert#L182), [row](src/desktop/game/room.vert#L2429), [scale](src/desktop/game/room.vert#L1218), [seat](src/desktop/game/room.vert#L1125), [settle](src/desktop/game/room.vert#L1148), [side](src/desktop/game/room.vert#L1010), [slack](src/desktop/game/room.vert#L422), [slip](src/desktop/game/room.vert#L984)
- [spin](src/desktop/game/room.vert#L732), [spread](src/desktop/game/room.vert#L205), [t](src/desktop/game/room.vert#L155), [target](src/desktop/game/room.vert#L1613), [tilt](src/desktop/game/room.vert#L1978), [tip](src/desktop/game/room.vert#L2085), [turn](src/desktop/game/room.vert#L806), [u](src/desktop/game/room.vert#L138), [up](src/desktop/game/room.vert#L1147), [v](src/desktop/game/room.vert#L329)
- [wave](src/desktop/game/room.vert#L312), [weight](src/desktop/game/room.vert#L420), [width](src/desktop/game/room.vert#L2565), [x](src/desktop/game/room.vert#L107)

**Removed or renamed**

- `hanger`, `span`

</details>

<details>
<summary>src/desktop/game/route_perf115.rs</summary>

**New name**

- [Bucket281](src/desktop/game/route_perf115.rs#L55), [Mode281](src/desktop/game/route_perf115.rs#L6), [Run](src/desktop/game/route_perf115.rs#L78), [action](src/desktop/game/route_perf115.rs#L136), [legs281](src/desktop/game/route_perf115.rs#L29), [mark\_painted281](src/desktop/game/route_perf115.rs#L21), [mark\_preview\_painted380](src/desktop/game/route_perf115.rs#L20), [mode281](src/desktop/game/route_perf115.rs#L7), [nearest](src/desktop/game/route_perf115.rs#L85), [paths](src/desktop/game/route_perf115.rs#L88)
- [point](src/desktop/game/route_perf115.rs#L84), [stats](src/desktop/game/route_perf115.rs#L127), [take\_painted380](src/desktop/game/route_perf115.rs#L19), [verify](src/desktop/game/route_perf115.rs#L158), [view](src/desktop/game/route_perf115.rs#L170)

</details>

<details>
<summary>src/desktop/game/screens.rs</summary>

**Edited region**

- [Displays](src/desktop/game/screens.rs#L54), [Feed](src/desktop/game/screens.rs#L70), [Pump](src/desktop/game/screens.rs#L436), [clear\_monitors](src/desktop/game/screens.rs#L140), [content](src/desktop/game/screens.rs#L47), [geometry](src/desktop/game/screens.rs#L185), [local](src/desktop/game/screens.rs#L169), [mirror](src/desktop/game/screens.rs#L243), [new](src/desktop/game/screens.rs#L440), [notice](src/desktop/game/screens.rs#L161)
- [select\_system](src/desktop/game/screens.rs#L173), [start](src/desktop/game/screens.rs#L302), [textures](src/desktop/game/screens.rs#L267), [update](src/desktop/game/screens.rs#L326)

**New name**

- [clear\_notice258](src/desktop/game/screens.rs#L159), [clock](src/desktop/game/screens.rs#L105), [default](src/desktop/game/screens.rs#L84), [desk\_glow](src/desktop/game/screens.rs#L262), [desktop\_rect](src/desktop/game/screens.rs#L190), [mirroring](src/desktop/game/screens.rs#L276), [near\_monitor](src/desktop/game/screens.rs#L257), [new\_source](src/desktop/game/screens.rs#L443), [pause\_portal](src/desktop/game/screens.rs#L283), [portal\_source](src/desktop/game/screens.rs#L285)
- [portal\_sources](src/desktop/game/screens.rs#L287), [private](src/desktop/game/screens.rs#L91), [role](src/desktop/game/screens.rs#L106), [set\_private](src/desktop/game/screens.rs#L92), [set\_role](src/desktop/game/screens.rs#L110), [start\_portal](src/desktop/game/screens.rs#L291), [status\_notice116](src/desktop/game/screens.rs#L399), [stop\_portal](src/desktop/game/screens.rs#L278), [swap\_roles](src/desktop/game/screens.rs#L119), [updated\_since](src/desktop/game/screens.rs#L252)

</details>

<details>
<summary>src/desktop/game/snacks.rs</summary>

**New name**

- [Cooking](src/desktop/game/snacks.rs#L89), [Ingredient](src/desktop/game/snacks.rs#L37), [RecipeId](src/desktop/game/snacks.rs#L12), [Recipe](src/desktop/game/snacks.rs#L50), [Season](src/desktop/game/snacks.rs#L64), [Snack](src/desktop/game/snacks.rs#L83), [Snacks](src/desktop/game/snacks.rs#L90), [appliance\_ingredients](src/desktop/game/snacks.rs#L181), [busy](src/desktop/game/snacks.rs#L105), [default](src/desktop/game/snacks.rs#L99)
- [dessert](src/desktop/game/snacks.rs#L28), [do\_snack](src/desktop/game/snacks.rs#L367), [eat](src/desktop/game/snacks.rs#L206), [finish\_frothed\_milk](src/desktop/game/snacks.rs#L196), [finish\_smoothie](src/desktop/game/snacks.rs#L195), [from\_idx](src/desktop/game/snacks.rs#L23), [from\_table](src/desktop/game/snacks.rs#L25), [ingredient\_parcel112](src/desktop/game/snacks.rs#L114), [ingredient](src/desktop/game/snacks.rs#L75), [label](src/desktop/game/snacks.rs#L70)
- [load\_pref](src/desktop/game/snacks.rs#L159), [local](src/desktop/game/snacks.rs#L33), [name](src/desktop/game/snacks.rs#L29), [next](src/desktop/game/snacks.rs#L69), [package\_count112](src/desktop/game/snacks.rs#L121), [phone\_book](src/desktop/game/snacks.rs#L278), [plate\_appliance\_toast](src/desktop/game/snacks.rs#L188), [pref](src/desktop/game/snacks.rs#L158), [qa\_catalog](src/desktop/game/snacks.rs#L224), [recipe\_book\_ingredients](src/desktop/game/snacks.rs#L129)
- [recipe\_hud\_qa\_ramen](src/desktop/game/snacks.rs#L146), [recipe\_hud\_snapshot](src/desktop/game/snacks.rs#L132), [seconds112](src/desktop/game/snacks.rs#L26), [set\_snack\_preferences](src/desktop/game/snacks.rs#L329), [snack\_choices](src/desktop/game/snacks.rs#L332), [snack\_label](src/desktop/game/snacks.rs#L345), [snack\_preferences](src/desktop/game/snacks.rs#L328), [spec](src/desktop/game/snacks.rs#L27), [start](src/desktop/game/snacks.rs#L164), [step](src/desktop/game/snacks.rs#L197)
- [stock\_fridge\_parcel](src/desktop/game/snacks.rs#L106), [stock\_qa\_count](src/desktop/game/snacks.rs#L125), [verify122](src/desktop/game/snacks.rs#L398), [visual](src/desktop/game/snacks.rs#L211)

</details>

<details>
<summary>src/desktop/game/static_diag280.rs</summary>

**New name**

- [circuitzero\_ok](src/desktop/game/static_diag280.rs#L90), [circuitzero\_prelude](src/desktop/game/static_diag280.rs#L93), [eligibility](src/desktop/game/static_diag280.rs#L17), [flavor](src/desktop/game/static_diag280.rs#L11), [indirect\_target](src/desktop/game/static_diag280.rs#L7), [inject\_target](src/desktop/game/static_diag280.rs#L28), [inject](src/desktop/game/static_diag280.rs#L25)

</details>

<details>
<summary>src/desktop/game/tea108.rs</summary>

**New name**

- [Input108](src/desktop/game/tea108.rs#L10), [accepts](src/desktop/game/tea108.rs#L30), [actionable](src/desktop/game/tea108.rs#L34), [brew\_point](src/desktop/game/tea108.rs#L35), [brew\_target](src/desktop/game/tea108.rs#L20), [contains\_brew\_object](src/desktop/game/tea108.rs#L17), [prep\_aim108](src/desktop/game/tea108.rs#L67), [prep\_brew\_grasp108](src/desktop/game/tea108.rs#L154), [prep\_brew\_hands109](src/desktop/game/tea108.rs#L189), [prep\_drink\_cargo108](src/desktop/game/tea108.rs#L123)
- [prep\_drink\_input](src/desktop/game/tea108.rs#L244), [prep\_drink\_pose](src/desktop/game/tea108.rs#L102), [prep\_drink\_step](src/desktop/game/tea108.rs#L256), [prep\_drink\_view](src/desktop/game/tea108.rs#L367), [prep\_tea\_packet108](src/desktop/game/tea108.rs#L140), [spatial\_drink](src/desktop/game/tea108.rs#L16), [spatial\_prep\_active](src/desktop/game/tea108.rs#L59), [spatial\_prep\_hint](src/desktop/game/tea108.rs#L85), [spatial\_prep\_owns\_primary](src/desktop/game/tea108.rs#L82), [tea\_carry\_anchor108](src/desktop/game/tea108.rs#L89)
- [tea\_carry\_offset108](src/desktop/game/tea108.rs#L99), [tea\_carry\_yaw108](src/desktop/game/tea108.rs#L92), [tea\_ray108](src/desktop/game/tea108.rs#L62)

</details>

<details>
<summary>src/desktop/game/toilet202.rs</summary>

**New name**

- [Hit254](src/desktop/game/toilet202.rs#L163), [State](src/desktop/game/toilet202.rs#L4), [Surface254](src/desktop/game/toilet202.rs#L161), [approach](src/desktop/game/toilet202.rs#L12), [choices](src/desktop/game/toilet202.rs#L76), [duration](src/desktop/game/toilet202.rs#L26), [eased](src/desktop/game/toilet202.rs#L11), [float254](src/desktop/game/toilet202.rs#L165), [flow258](src/desktop/game/toilet202.rs#L45), [flush](src/desktop/game/toilet202.rs#L29)
- [key](src/desktop/game/toilet202.rs#L264), [look](src/desktop/game/toilet202.rs#L259), [pad49](src/desktop/game/toilet202.rs#L15), [pad\_hit254](src/desktop/game/toilet202.rs#L182), [pick254](src/desktop/game/toilet202.rs#L194), [pose](src/desktop/game/toilet202.rs#L54), [prepare\_sit](src/desktop/game/toilet202.rs#L65), [ready](src/desktop/game/toilet202.rs#L28), [tick](src/desktop/game/toilet202.rs#L30), [toggle](src/desktop/game/toilet202.rs#L66)
- [tri254](src/desktop/game/toilet202.rs#L171), [verify254](src/desktop/game/toilet202.rs#L257), [verify](src/desktop/game/toilet202.rs#L101), [visual](src/desktop/game/toilet202.rs#L85), [wc\_actions254](src/desktop/game/toilet202.rs#L231), [wc\_hit254](src/desktop/game/toilet202.rs#L228), [wc\_refill254](src/desktop/game/toilet202.rs#L246), [word254](src/desktop/game/toilet202.rs#L168)

</details>

<details>
<summary>src/desktop/game/touch.rs</summary>

**New name**

- [resident510\_quiet](src/desktop/game/touch.rs#L423)

**Edited region**

- [room\_pick](src/desktop/game/touch.rs#L443), [room\_touch\_input](src/desktop/game/touch.rs#L640)

</details>

<details>
<summary>src/desktop/game/tv/accept_phone_input.rs</summary>

**New name**

- [qa\_accept\_input147](src/desktop/game/tv/accept_phone_input.rs#L2)

</details>

<details>
<summary>src/desktop/game/tv/lampa.cjs</summary>

**Edited region**

- [control](src/desktop/game/tv/lampa.cjs#L89), [pointerFeedback](src/desktop/game/tv/lampa.cjs#L39), [publish](src/desktop/game/tv/lampa.cjs#L168), [volume](src/desktop/game/tv/lampa.cjs#L76)

**New name**

- [mediaLayer154](src/desktop/game/tv/lampa.cjs#L56), [phoneMedia154](src/desktop/game/tv/lampa.cjs#L73)

</details>

<details>
<summary>src/desktop/game/tv/lampa.rs</summary>

**Edited region**

- [Pointer](src/desktop/game/tv/lampa.rs#L16), [frames](src/desktop/game/tv/lampa.rs#L212), [hover](src/desktop/game/tv/lampa.rs#L86), [mouse](src/desktop/game/tv/lampa.rs#L78), [play](src/desktop/game/tv/lampa.rs#L256), [remote](src/desktop/game/tv/lampa.rs#L99)

**New name**

- [surface](src/desktop/game/tv/lampa.rs#L260)

</details>

<details>
<summary>src/desktop/game/tv/mod.rs</summary>

**Edited region**

- [Tv](src/desktop/game/tv/mod.rs#L48), [begin](src/desktop/game/tv/mod.rs#L126), [default](src/desktop/game/tv/mod.rs#L61), [leave](src/desktop/game/tv/mod.rs#L111), [panel](src/desktop/game/tv/mod.rs#L217), [playing](src/desktop/game/tv/mod.rs#L92)

**New name**

- [idle](src/desktop/game/tv/mod.rs#L74), [phone\_layer154](src/desktop/game/tv/mod.rs#L98), [qa\_start\_video](src/desktop/game/tv/mod.rs#L330), [qa\_tea\_video](src/desktop/game/tv/mod.rs#L76), [start\_surface](src/desktop/game/tv/mod.rs#L129), [tea\_song](src/desktop/game/tv/mod.rs#L80), [video\_id](src/desktop/game/tv/mod.rs#L315), [video\_screen](src/desktop/game/tv/mod.rs#L335)

</details>

<details>
<summary>src/desktop/game/verify164.rs</summary>

**New name**

- [camera164](src/desktop/game/verify164.rs#L175), [click](src/desktop/game/verify164.rs#L15), [expanded](src/desktop/game/verify164.rs#L144), [found](src/desktop/game/verify164.rs#L32), [frame](src/desktop/game/verify164.rs#L18), [freezer171](src/desktop/game/verify164.rs#L82), [seed](src/desktop/game/verify164.rs#L22), [turn](src/desktop/game/verify164.rs#L67)

</details>

<details>
<summary>src/desktop/game/verify165.rs</summary>

**New name**

- [button](src/desktop/game/verify165.rs#L4), [cabinet](src/desktop/game/verify165.rs#L19), [curtain](src/desktop/game/verify165.rs#L27), [input](src/desktop/game/verify165.rs#L8), [intermittent](src/desktop/game/verify165.rs#L37), [key](src/desktop/game/verify165.rs#L7), [look](src/desktop/game/verify165.rs#L15), [ticks](src/desktop/game/verify165.rs#L14)

</details>

<details>
<summary>src/desktop/game/verify167.rs</summary>

**New name**

- [aim](src/desktop/game/verify167.rs#L15), [audit167](src/desktop/game/verify167.rs#L215), [audit\_layout175](src/desktop/game/verify167.rs#L138), [draw](src/desktop/game/verify167.rs#L147), [establish](src/desktop/game/verify167.rs#L100), [fixture](src/desktop/game/verify167.rs#L22), [frame](src/desktop/game/verify167.rs#L127), [key](src/desktop/game/verify167.rs#L19), [log\_list](src/desktop/game/verify167.rs#L118), [normalize](src/desktop/game/verify167.rs#L146)
- [preview167](src/desktop/game/verify167.rs#L269), [text\_shapes](src/desktop/game/verify167.rs#L139)

</details>

<details>
<summary>src/desktop/game/walk.rs</summary>

**Edited region**

- [Resident](src/desktop/game/walk.rs#L17), [advance\_resident](src/desktop/game/walk.rs#L574), [centre](src/desktop/game/walk.rs#L190), [chess\_seat](src/desktop/game/walk.rs#L351), [default](src/desktop/game/walk.rs#L52), [depart](src/desktop/game/walk.rs#L535), [follow\_gaze](src/desktop/game/walk.rs#L865), [lay\_on\_bed](src/desktop/game/walk.rs#L239), [look\_at\_player](src/desktop/game/walk.rs#L922), [pose](src/desktop/game/walk.rs#L162)
- [rug](src/desktop/game/walk.rs#L62), [serve](src/desktop/game/walk.rs#L484), [service\_route](src/desktop/game/walk.rs#L470), [start\_chess](src/desktop/game/walk.rs#L322), [step\_resident](src/desktop/game/walk.rs#L660), [volume](src/desktop/game/walk.rs#L199)

**New name**

- [advance\_dinner\_guest](src/desktop/game/walk.rs#L253), [qa\_broth](src/desktop/game/walk.rs#L401), [seat\_support](src/desktop/game/walk.rs#L232), [towel\_pause204](src/desktop/game/walk.rs#L69)

</details>

<details>
<summary>src/desktop/game/wardrobe153.glsl</summary>

**New name**

- [a157](src/desktop/game/wardrobe153.glsl#L51), [badgeFace](src/desktop/game/wardrobe153.glsl#L11), [band](src/desktop/game/wardrobe153.glsl#L36), [checkFace](src/desktop/game/wardrobe153.glsl#L24), [cord](src/desktop/game/wardrobe153.glsl#L43), [disc](src/desktop/game/wardrobe153.glsl#L16), [face](src/desktop/game/wardrobe153.glsl#L10), [fiber157](src/desktop/game/wardrobe153.glsl#L61), [grain157](src/desktop/game/wardrobe153.glsl#L65), [plaid](src/desktop/game/wardrobe153.glsl#L27)
- [q](src/desktop/game/wardrobe153.glsl#L14), [r](src/desktop/game/wardrobe153.glsl#L15), [rib](src/desktop/game/wardrobe153.glsl#L32), [row](src/desktop/game/wardrobe153.glsl#L5), [shoe157](src/desktop/game/wardrobe153.glsl#L57), [sole](src/desktop/game/wardrobe153.glsl#L42), [thread](src/desktop/game/wardrobe153.glsl#L17), [twill157](src/desktop/game/wardrobe153.glsl#L53), [w](src/desktop/game/wardrobe153.glsl#L4), [warp](src/desktop/game/wardrobe153.glsl#L28)
- [yarn153](src/desktop/game/wardrobe153.glsl#L8)

</details>

<details>
<summary>src/desktop/game/wardrobe_controls155.rs</summary>

**New name**

- [Target](src/desktop/game/wardrobe_controls155.rs#L4), [caption](src/desktop/game/wardrobe_controls155.rs#L10), [goal](src/desktop/game/wardrobe_controls155.rs#L7), [hit](src/desktop/game/wardrobe_controls155.rs#L36), [local\_targets\_do\_not\_steal\_closed\_far\_right\_or\_occupied\_controls](src/desktop/game/wardrobe_controls155.rs#L132), [rejects\_parallel\_miss\_and\_hit\_outside\_reach](src/desktop/game/wardrobe_controls155.rs#L167), [visual\_fixture](src/desktop/game/wardrobe_controls155.rs#L89), [wardrobe\_controls155](src/desktop/game/wardrobe_controls155.rs#L52), [wardrobe\_target155](src/desktop/game/wardrobe_controls155.rs#L60), [wardrobe\_toggle155](src/desktop/game/wardrobe_controls155.rs#L82)

</details>

<details>
<summary>src/desktop/game/wardrobe_doors.rs</summary>

**New name**

- [Part](src/desktop/game/wardrobe_doors.rs#L3), [Positions](src/desktop/game/wardrobe_doors.rs#L7), [accessories\_retract\_before\_switching\_or\_closing\_left](src/desktop/game/wardrobe_doors.rs#L47), [opposite\_leaf\_waits\_until\_current\_leaf\_is\_shut](src/desktop/game/wardrobe_doors.rs#L32), [position](src/desktop/game/wardrobe_doors.rs#L21), [prerequisite](src/desktop/game/wardrobe_doors.rs#L10), [shoe\_retracts\_before\_switching\_or\_closing\_right](src/desktop/game/wardrobe_doors.rs#L39), [soft\_close\_and\_open\_are\_monotonic\_and\_land\_exactly](src/desktop/game/wardrobe_doors.rs#L55)

</details>

<details>
<summary>src/desktop/game/wardrobe_occlusion273.rs</summary>

**New name**

- [hidden](src/desktop/game/wardrobe_occlusion273.rs#L2)

</details>

<details>
<summary>src/desktop/game/wheel.rs</summary>

**New name**

- [ActionLayout115](src/desktop/game/wheel.rs#L986), [FadingWorld110](src/desktop/game/wheel.rs#L1590), [GoalIcon119](src/desktop/game/wheel.rs#L1339), [Objective115](src/desktop/game/wheel.rs#L1274), [ObjectiveFrame115](src/desktop/game/wheel.rs#L1276), [ObjectiveRank115](src/desktop/game/wheel.rs#L1272), [Palette113](src/desktop/game/wheel.rs#L866), [PromptMemory115](src/desktop/game/wheel.rs#L983), [PromptSide115](src/desktop/game/wheel.rs#L980), [action\_frame114](src/desktop/game/wheel.rs#L1092)
- [action](src/desktop/game/wheel.rs#L317), [aim](src/desktop/game/wheel.rs#L302), [ambient\_objective115](src/desktop/game/wheel.rs#L1335), [appliance\_caption146](src/desktop/game/wheel.rs#L2489), [begin\_objective115](src/desktop/game/wheel.rs#L1279), [blender\_anchor113](src/desktop/game/wheel.rs#L973), [command\_strip121](src/desktop/game/wheel.rs#L676), [compact\_default](src/desktop/game/wheel.rs#L1864), [compact\_interaction\_input](src/desktop/game/wheel.rs#L1897), [compact\_qa108](src/desktop/game/wheel.rs#L292)
- [crosshair\_frame114](src/desktop/game/wheel.rs#L1445), [desk\_lamp\_qa117](src/desktop/game/wheel.rs#L132), [dimensions113](src/desktop/game/wheel.rs#L882), [direct\_single167](src/desktop/game/wheel.rs#L96), [drag\_arrow110](src/desktop/game/wheel.rs#L820), [drag\_arrow\_points110](src/desktop/game/wheel.rs#L801), [draw\_crosshair\_progress](src/desktop/game/wheel.rs#L1771), [draw\_crosshair](src/desktop/game/wheel.rs#L1767), [enamel\_badge110](src/desktop/game/wheel.rs#L852), [end\_objective115](src/desktop/game/wheel.rs#L1284)
- [fridge\_notice\_key125](src/desktop/game/wheel.rs#L1193), [fridge\_swing\_notice125](src/desktop/game/wheel.rs#L1162), [gaze\_target](src/desktop/game/wheel.rs#L106), [grip\_chevron\_points155](src/desktop/game/wheel.rs#L742), [grip\_marker155](src/desktop/game/wheel.rs#L768), [guide112](src/desktop/game/wheel.rs#L917), [held\_guide111](src/desktop/game/wheel.rs#L706), [hud\_fade110](src/desktop/game/wheel.rs#L838), [hud\_style112](src/desktop/game/wheel.rs#L908), [ingredient\_objective119](src/desktop/game/wheel.rs#L1341)
- [interaction\_hint108](src/desktop/game/wheel.rs#L657), [interaction\_preview114](src/desktop/game/wheel.rs#L1780), [lettering113](src/desktop/game/wheel.rs#L903), [local\_fridge\_notice125](src/desktop/game/wheel.rs#L1195), [native\_wheel167](src/desktop/game/wheel.rs#L2636), [objective\_frame114](src/desktop/game/wheel.rs#L1362), [objective\_hint108](src/desktop/game/wheel.rs#L1329), [objective\_key115](src/desktop/game/wheel.rs#L1278), [objective\_qa115](src/desktop/game/wheel.rs#L226), [paint\_objective115](src/desktop/game/wheel.rs#L1353)
- [paired\_chevrons\_keep\_direction\_and\_stay\_near\_centered\_control](src/desktop/game/wheel.rs#L785), [palette113](src/desktop/game/wheel.rs#L867), [palette\_for113](src/desktop/game/wheel.rs#L874), [physical\_affordance115](src/desktop/game/wheel.rs#L993), [place\_world115](src/desktop/game/wheel.rs#L1025), [placement\_tints122](src/desktop/game/wheel.rs#L871), [preview\_wheel](src/desktop/game/wheel.rs#L2638), [prompt\_choices](src/desktop/game/wheel.rs#L1851), [qa\_action\_wheel167](src/desktop/game/wheel.rs#L2649), [recipe\_goal\_visible115](src/desktop/game/wheel.rs#L1311)
- [recipe\_objective115](src/desktop/game/wheel.rs#L1332), [reconcile167](src/desktop/game/wheel.rs#L1618), [requires\_wheel108](src/desktop/game/wheel.rs#L1475), [reset\_compact](src/desktop/game/wheel.rs#L1641), [resolved\_glyph167](src/desktop/game/wheel.rs#L13), [reticle\_active](src/desktop/game/wheel.rs#L109), [reticle\_qa107](src/desktop/game/wheel.rs#L114), [ribbon113](src/desktop/game/wheel.rs#L888), [room\_face](src/desktop/game/wheel.rs#L860), [sector\_short175](src/desktop/game/wheel.rs#L57)
- [sector\_text167](src/desktop/game/wheel.rs#L20), [set\_style112](src/desktop/game/wheel.rs#L911), [short\_action108](src/desktop/game/wheel.rs#L1476), [status\_bounds116](src/desktop/game/wheel.rs#L1242), [status\_duplicates\_qa125](src/desktop/game/wheel.rs#L1167), [status\_notice116](src/desktop/game/wheel.rs#L1210), [status\_qa116](src/desktop/game/wheel.rs#L196), [status\_repeats\_local125](src/desktop/game/wheel.rs#L1203), [strip\_qa121](src/desktop/game/wheel.rs#L713), [submit\_objective115](src/desktop/game/wheel.rs#L1315)
- [verify\_mixer\_hud254](src/desktop/game/wheel.rs#L2671), [vessel\_progress119](src/desktop/game/wheel.rs#L954), [wheel\_choices254](src/desktop/game/wheel.rs#L1842), [wheel\_needed111](src/desktop/game/wheel.rs#L1956), [words108](src/desktop/game/wheel.rs#L1474), [world\_action115](src/desktop/game/wheel.rs#L1151), [world\_focus108](src/desktop/game/wheel.rs#L1635), [world\_frame110](src/desktop/game/wheel.rs#L1077), [world\_hint108](src/desktop/game/wheel.rs#L1145), [world\_point108](src/desktop/game/wheel.rs#L733)
- [world\_prompt\_visible108](src/desktop/game/wheel.rs#L1974), [world\_prompt\_visible\_from108](src/desktop/game/wheel.rs#L1967), [world\_target\_anchor108](src/desktop/game/wheel.rs#L1977)

**Edited region**

- [Selection](src/desktop/game/wheel.rs#L1600), [direction](src/desktop/game/wheel.rs#L654), [glyph](src/desktop/game/wheel.rs#L548), [hud](src/desktop/game/wheel.rs#L2515), [input](src/desktop/game/wheel.rs#L308), [notches](src/desktop/game/wheel.rs#L1580), [open\_wheel](src/desktop/game/wheel.rs#L1703), [pitch](src/desktop/game/wheel.rs#L1566), [prompt](src/desktop/game/wheel.rs#L2046), [sector](src/desktop/game/wheel.rs#L1539)
- [title](src/desktop/game/wheel.rs#L467)

**Removed or renamed**

- `caption`, `keycap`

</details>

<details>
<summary>src/desktop/game/wheel167_home.rs</summary>

**New name**

- [home167](src/desktop/game/wheel167_home.rs#L5)

</details>

<details>
<summary>src/desktop/game/wheel167_kitchen.rs</summary>

**New name**

- [drinks\_can](src/desktop/game/wheel167_kitchen.rs#L137), [kitchen167](src/desktop/game/wheel167_kitchen.rs#L16), [same\_action\_different\_wheel\_semantics](src/desktop/game/wheel167_kitchen.rs#L143), [snack](src/desktop/game/wheel167_kitchen.rs#L6)

</details>

<details>
<summary>src/desktop/game/wheel175_labels.rs</summary>

**New name**

- [Cached](src/desktop/game/wheel175_labels.rs#L19), [Placed](src/desktop/game/wheel175_labels.rs#L7), [Slice](src/desktop/game/wheel175_labels.rs#L48), [cached](src/desktop/game/wheel175_labels.rs#L26), [center](src/desktop/game/wheel175_labels.rs#L169), [centered](src/desktop/game/wheel175_labels.rs#L152), [circle\_contains](src/desktop/game/wheel175_labels.rs#L43), [contains](src/desktop/game/wheel175_labels.rs#L57), [corners](src/desktop/game/wheel175_labels.rs#L39), [ink](src/desktop/game/wheel175_labels.rs#L14)
- [intersect](src/desktop/game/wheel175_labels.rs#L84), [layout](src/desktop/game/wheel175_labels.rs#L70), [new](src/desktop/game/wheel175_labels.rs#L52), [place](src/desktop/game/wheel175_labels.rs#L80), [rect\_valid](src/desktop/game/wheel175_labels.rs#L35), [sector](src/desktop/game/wheel175_labels.rs#L121), [show](src/desktop/game/wheel175_labels.rs#L15), [try\_caption](src/desktop/game/wheel175_labels.rs#L86), [verify175](src/desktop/game/wheel175_labels.rs#L180), [wheel175\_glyphs\_fit\_annular\_sectors](src/desktop/game/wheel175_labels.rs#L230)

</details>

<details>
<summary>src/desktop/garment_fit.rs</summary>

**Edited region**

- [GarmentPart](src/desktop/garment_fit.rs#L97), [PosedTorso](src/desktop/garment_fit.rs#L542), [acceptance\_real\_mita\_and\_miyabi\_garment\_fit](src/desktop/garment_fit.rs#L3258), [apply\_shell\_guard](src/desktop/garment_fit.rs#L2040), [apply\_skirt\_skin\_guard](src/desktop/garment_fit.rs#L2046), [apply](src/desktop/garment_fit.rs#L785), [build\_posed\_torso](src/desktop/garment_fit.rs#L1435), [closest\_body\_triangle](src/desktop/garment_fit.rs#L1629), [contact](src/desktop/garment_fit.rs#L2025), [fit\_vertices](src/desktop/garment_fit.rs#L2518)
- [make\_cylinder](src/desktop/garment_fit.rs#L2799), [prepare](src/desktop/garment_fit.rs#L1356), [resolve](src/desktop/garment_fit.rs#L134), [weld\_positions](src/desktop/garment_fit.rs#L796)

**New name**

- [Batch](src/desktop/garment_fit.rs#L3510), [CellBlock372](src/desktop/garment_fit.rs#L441), [CellBlocks372](src/desktop/garment_fit.rs#L443), [ContactJob359](src/desktop/garment_fit.rs#L3452), [ContactWorker359](src/desktop/garment_fit.rs#L3457), [OrderedCandidates322](src/desktop/garment_fit.rs#L433), [Pose](src/desktop/garment_fit.rs#L3504), [Scope495](src/desktop/garment_fit.rs#L272), [Scope](src/desktop/garment_fit.rs#L313), [SparseRows373](src/desktop/garment_fit.rs#L508)
- [State](src/desktop/garment_fit.rs#L3516), [Stats](src/desktop/garment_fit.rs#L3413), [active](src/desktop/garment_fit.rs#L3531), [allocate](src/desktop/garment_fit.rs#L450), [apply\_with\_contact\_worker359](src/desktop/garment_fit.rs#L2464), [approve495](src/desktop/garment_fit.rs#L277), [approve](src/desktop/garment_fit.rs#L306), [approved495](src/desktop/garment_fit.rs#L278), [approved](src/desktop/garment_fit.rs#L307), [attest495](src/desktop/garment_fit.rs#L282)
- [begin](src/desktop/garment_fit.rs#L314), [bits](src/desktop/garment_fit.rs#L336), [cached\_blocks322](src/desktop/garment_fit.rs#L422), [cached\_bounds320](src/desktop/garment_fit.rs#L395), [cached\_candidates317](src/desktop/garment_fit.rs#L252), [cached\_contacts318](src/desktop/garment_fit.rs#L383), [cached\_normals315](src/desktop/garment_fit.rs#L232), [cell](src/desktop/garment_fit.rs#L475), [closest\_body\_triangle\_seed361](src/desktop/garment_fit.rs#L1643), [contact\_bits](src/desktop/garment_fit.rs#L3500)
- [drop](src/desktop/garment_fit.rs#L364), [finish](src/desktop/garment_fit.rs#L3417), [fit315\_test](src/desktop/garment_fit.rs#L231), [fit317\_counts](src/desktop/garment_fit.rs#L251), [fit317\_test](src/desktop/garment_fit.rs#L249), [fit318\_reused](src/desktop/garment_fit.rs#L268), [fit318\_test](src/desktop/garment_fit.rs#L266), [fit320\_test](src/desktop/garment_fit.rs#L394), [fit322\_test](src/desktop/garment_fit.rs#L406), [fit331\_batches](src/desktop/garment_fit.rs#L413)
- [fit331\_test](src/desktop/garment_fit.rs#L410), [fit354\_census](src/desktop/garment_fit.rs#L3442), [fit354\_test](src/desktop/garment_fit.rs#L3440), [fit359\_test](src/desktop/garment_fit.rs#L3461), [fit361\_counts](src/desktop/garment_fit.rs#L3471), [fit361\_mode](src/desktop/garment_fit.rs#L3469), [fit372\_add](src/desktop/garment_fit.rs#L496), [fit372\_bits](src/desktop/garment_fit.rs#L500), [fit372\_mode](src/desktop/garment_fit.rs#L492), [fit372\_stats](src/desktop/garment_fit.rs#L494)
- [fit373\_add](src/desktop/garment_fit.rs#L539), [fit373\_mode](src/desktop/garment_fit.rs#L535), [fit373\_stats](src/desktop/garment_fit.rs#L537), [fit\_vertices495](src/desktop/garment_fit.rs#L2529), [garment\_cell372\_duplicate\_tie\_boundaries](src/desktop/garment_fit.rs#L2884), [include](src/desktop/garment_fit.rs#L468), [index](src/desktop/garment_fit.rs#L330), [key](src/desktop/garment_fit.rs#L327), [mode495](src/desktop/garment_fit.rs#L275), [new\_torso](src/desktop/garment_fit.rs#L323)
- [new](src/desktop/garment_fit.rs#L514), [on](src/desktop/garment_fit.rs#L3480), [parallel\_contacts331](src/desktop/garment_fit.rs#L414), [part](src/desktop/garment_fit.rs#L322), [prefix](src/desktop/garment_fit.rs#L3560), [ptr](src/desktop/garment_fit.rs#L3495), [query](src/desktop/garment_fit.rs#L337), [range](src/desktop/garment_fit.rs#L521), [same495](src/desktop/garment_fit.rs#L279), [same](src/desktop/garment_fit.rs#L3496)
- [scope495](src/desktop/garment_fit.rs#L274), [scope](src/desktop/garment_fit.rs#L3421), [skirt\_guard495](src/desktop/garment_fit.rs#L2211), [skirt\_guard\_stock495](src/desktop/garment_fit.rs#L2057), [sparse\_row373\_exact\_masks\_and\_intersections](src/desktop/garment_fit.rs#L2840), [torso](src/desktop/garment_fit.rs#L3534), [weld\_seed361\_duplicate\_triangle\_tie\_keeps\_earliest\_id](src/desktop/garment_fit.rs#L2931), [with\_contact\_worker359](src/desktop/garment_fit.rs#L2429)

</details>

<details>
<summary>src/desktop/gpu_skin.rs</summary>

**Edited region**

- [Draw](src/desktop/gpu_skin.rs#L17), [Part](src/desktop/gpu_skin.rs#L25), [Plan](src/desktop/gpu_skin.rs#L35), [Pose](src/desktop/gpu_skin.rs#L37), [build](src/desktop/gpu_skin.rs#L94), [contains](src/desktop/gpu_skin.rs#L88), [pose](src/desktop/gpu_skin.rs#L174)

**New name**

- [certify\_full\_cpu502](src/desktop/gpu_skin.rs#L51), [source510](src/desktop/gpu_skin.rs#L85)

</details>

<details>
<summary>src/desktop/i18n.rs</summary>

**Edited region**

- [lookup\_exact](src/desktop/i18n.rs#L95)

</details>

<details>
<summary>src/desktop/icons.rs</summary>

**Edited region**

- [Icon](src/desktop/icons.rs#L9), [drawing](src/desktop/icons.rs#L235)

</details>

<details>
<summary>src/desktop/leg.rs</summary>

**Edited region**

- [beanbag\_pose](src/desktop/leg.rs#L364)

</details>

<details>
<summary>src/desktop/main.rs</summary>

**New name**

- [qa\_passive361](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/main.rs#L23), [route\_passive360](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/main.rs#L81)

**Edited region**

- [main](https://github.com/CLOSETTTY/OpenANImates/blob/2852def3cc2b1411e7e6d9efa656c88a8cfe86fd/apartment-596/src/desktop/main.rs#L125)

</details>

<details>
<summary>src/desktop/rig.rs</summary>

**New name**

- [Batch](src/desktop/rig.rs#L12203), [PackBatch](src/desktop/rig.rs#L12290), [PartAgg](src/desktop/rig.rs#L12197), [PartStart](src/desktop/rig.rs#L12187), [Part](src/desktop/rig.rs#L12192), [Probe](src/desktop/rig.rs#L12206), [ResidentContext510](src/desktop/rig.rs#L12459), [ResidentDeferred510](src/desktop/rig.rs#L12463), [ResidentSource510](src/desktop/rig.rs#L12435), [Span](src/desktop/rig.rs#L10967)
- [approve\_garment495](src/desktop/rig.rs#L48), [approve\_garment532](src/desktop/rig.rs#L327), [approve\_nearest496](src/desktop/rig.rs#L50), [approve\_rear\_standing](src/desktop/rig.rs#L318), [approve\_resident502](src/desktop/rig.rs#L311), [approve\_resident510](src/desktop/rig.rs#L315), [approve\_resident526](src/desktop/rig.rs#L321), [approve\_resident531](src/desktop/rig.rs#L324), [avatar\_start357\_mark](src/desktop/rig.rs#L518), [avatar\_start357\_miyabi\_decode\_cpu\_bench](src/desktop/rig.rs#L11749)
- [avatar\_start357\_probe](src/desktop/rig.rs#L513), [begin](src/desktop/rig.rs#L10969), [bits](src/desktop/rig.rs#L11011), [certified](src/desktop/rig.rs#L12576), [classify](src/desktop/rig.rs#L12174), [commit](src/desktop/rig.rs#L12236), [cpu532\_take](src/desktop/rig.rs#L332), [emit\_into531](src/desktop/rig.rs#L12524), [emit](src/desktop/rig.rs#L12471), [exact](src/desktop/rig.rs#L11012)
- [face\_emit378\_mode](src/desktop/rig.rs#L12343), [face\_emit378\_record](src/desktop/rig.rs#L12391), [face\_emit378\_witness](src/desktop/rig.rs#L12359), [face\_stage374\_enabled](src/desktop/rig.rs#L12155), [face\_stage374\_pack](src/desktop/rig.rs#L12160), [faceemit362\_miyabi\_census](src/desktop/rig.rs#L11845), [fallback\_faces510](src/desktop/rig.rs#L12631), [finish\_face](src/desktop/rig.rs#L12213), [finish](src/desktop/rig.rs#L10975), [frame\_interactive\_recycled339](src/desktop/rig.rs#L5922)
- [garment532\_enabled](src/desktop/rig.rs#L328), [garment\_cell372\_miyabi\_cpu\_bench](src/desktop/rig.rs#L11893), [mark](src/desktop/rig.rs#L10970), [matches](src/desktop/rig.rs#L12454), [materialize\_resident510](src/desktop/rig.rs#L12588), [matrices](src/desktop/rig.rs#L10909), [new](src/desktop/rig.rs#L12208), [normal\_face\_request386](src/desktop/rig.rs#L12319), [normal\_face\_scene386](src/desktop/rig.rs#L12312), [pack494\_actor\_mode](src/desktop/rig.rs#L12408)
- [partpack\_normal\_mode385](src/desktop/rig.rs#L12415), [percent](src/desktop/rig.rs#L12183), [pose310\_miyabi\_cpu\_bench](src/desktop/rig.rs#L10899), [pose314\_detail\_cpu\_bench](src/desktop/rig.rs#L10980), [pose315\_cached\_garment\_cpu\_bench](src/desktop/rig.rs#L11010), [pose316\_garment\_detail\_bench](src/desktop/rig.rs#L11059), [pose317\_cached\_candidates\_cpu\_bench](src/desktop/rig.rs#L11084), [pose318\_cached\_contacts\_cpu\_bench](src/desktop/rig.rs#L11134), [pose319\_combined\_fit\_cpu\_bench](src/desktop/rig.rs#L11184), [pose320\_simd\_bounds\_cpu\_bench](src/desktop/rig.rs#L11234)
- [pose322\_ordered\_blocks\_cpu\_bench](src/desktop/rig.rs#L11284), [pose331\_parallel\_contacts\_cpu\_bench](src/desktop/rig.rs#L11334), [pose354\_final\_contacts\_cpu\_bench](src/desktop/rig.rs#L11385), [pose354\_miyabi\_interaction\_matrix](src/desktop/rig.rs#L11549), [pose359\_contact\_worker\_cpu\_bench](src/desktop/rig.rs#L11439), [pose359\_miyabi\_interaction\_matrix](src/desktop/rig.rs#L11645), [pose361\_weld\_seed\_cpu\_bench](src/desktop/rig.rs#L11493), [probe\_overhead](src/desktop/rig.rs#L12212), [rear\_standing\_enabled](src/desktop/rig.rs#L319), [record\_pack](src/desktop/rig.rs#L12291)
- [resident502\_enabled](src/desktop/rig.rs#L312), [resident510\_enabled](src/desktop/rig.rs#L316), [resident526\_enabled](src/desktop/rig.rs#L322), [resident531\_enabled](src/desktop/rig.rs#L325), [rig491\_enabled](src/desktop/rig.rs#L12153), [sparse\_row373\_miyabi\_cpu\_bench](src/desktop/rig.rs#L12016), [vectors](src/desktop/rig.rs#L11752)

**Edited region**

- [BeanbagPose](src/desktop/rig.rs#L201), [Rig](src/desktop/rig.rs#L333), [decode\_for\_window](src/desktop/rig.rs#L2124), [decode\_pixels](src/desktop/rig.rs#L524), [evaluate\_inner](src/desktop/rig.rs#L6081), [evaluate\_mesh](src/desktop/rig.rs#L6095), [frame\_interactive](src/desktop/rig.rs#L5909), [open\_for\_window](src/desktop/rig.rs#L2111), [prop\_weight](src/desktop/rig.rs#L274), [universal\_vrm\_full\_audit](src/desktop/rig.rs#L10693)

</details>

<details>
<summary>src/desktop/rig_cloth_acceptance.rs</summary>

**Edited region**

- [acceptance\_ani\_dress\_pointer\_foot\_hold\_and\_release](src/desktop/rig_cloth_acceptance.rs#L1214), [acceptance\_miyabi\_and\_ryuko\_shoulders\_and\_coat\_physics](src/desktop/rig_cloth_acceptance.rs#L1472), [acceptance\_press\_hem\_keeps\_displayed\_pose](src/desktop/rig_cloth_acceptance.rs#L1396), [covers](src/desktop/rig_cloth_acceptance.rs#L1257), [repro\_idle\_cloth\_twitch](src/desktop/rig_cloth_acceptance.rs#L1574)

</details>

<details>
<summary>src/desktop/scene.rs</summary>

**Edited region**

- [Model](src/desktop/scene.rs#L18), [speaking](src/desktop/scene.rs#L587)

**New name**

- [recycle\_room\_storage339](src/desktop/scene.rs#L74)

**Removed or renamed**

- `room_mannequin`

</details>

<details>
<summary>src/desktop/speech.rs</summary>

**Edited region**

- [Speech](src/desktop/speech.rs#L57), [advance](src/desktop/speech.rs#L479), [start\_capture](src/desktop/speech.rs#L467)

**New name**

- [isolated\_visual\_qa312](src/desktop/speech.rs#L86)

</details>

<details>
<summary>src/desktop/surface.vert</summary>

**Edited region**

- [roomShadow](src/desktop/surface.vert#L61)

</details>

<details>
<summary>src/desktop/surface_gl.rs</summary>

**Edited region**

- [Assets](src/desktop/surface_gl.rs#L714), [Catcher](src/desktop/surface_gl.rs#L1409), [Face](src/desktop/surface_gl.rs#L1397), [Geometry](src/desktop/surface_gl.rs#L1464), [Renderer](src/desktop/surface_gl.rs#L2759), [RoomAtlas](src/desktop/surface_gl.rs#L1422), [draw](src/desktop/surface_gl.rs#L2948), [indexed\_geometry\_reuses\_equal\_corners\_and\_preserves\_a\_normal\_seam](src/desktop/surface_gl.rs#L1667), [install\_into](src/desktop/surface_gl.rs#L2887), [new](src/desktop/surface_gl.rs#L754)
- [with\_room](src/desktop/surface_gl.rs#L2000)

**New name**

- [Actor529Scope](src/desktop/surface_gl.rs#L1436), [AvatarPacket271](src/desktop/surface_gl.rs#L1456), [Caster529](src/desktop/surface_gl.rs#L1432), [Pack494Scope](src/desktop/surface_gl.rs#L1554), [PackRun368](src/desktop/surface_gl.rs#L1509), [PartPlan368](src/desktop/surface_gl.rs#L1527), [Slot368](src/desktop/surface_gl.rs#L1523), [actor529\_admitted](src/desktop/surface_gl.rs#L1443), [begin](src/desktop/surface_gl.rs#L1559), [bounds289\_miyabi\_cpu\_bench](src/desktop/surface_gl.rs#L1747)
- [build](src/desktop/surface_gl.rs#L1605), [deref](src/desktop/surface_gl.rs#L1484), [enter](src/desktop/surface_gl.rs#L1438), [face\_stage374\_counts](src/desktop/surface_gl.rs#L1491), [meta368\_enabled](src/desktop/surface_gl.rs#L1544), [meta368\_record](src/desktop/surface_gl.rs#L1546), [pack302\_miyabi\_cpu\_bench](src/desktop/surface_gl.rs#L1804), [pack344\_miyabi\_cpu\_bench](src/desktop/surface_gl.rs#L1839), [pack355\_miyabi\_cpu\_bench](src/desktop/surface_gl.rs#L1901), [pack363\_opaque\_structure\_census](src/desktop/surface_gl.rs#L3358)
- [pack494\_exact](src/desktop/surface_gl.rs#L1586), [pack494\_proof\_done](src/desktop/surface_gl.rs#L1575), [pack494\_proof\_note](src/desktop/surface_gl.rs#L1569), [packed\_uv344](src/desktop/surface_gl.rs#L735), [packfast\_mode281](src/desktop/surface_gl.rs#L1973), [packfast\_proof281](src/desktop/surface_gl.rs#L1980), [partpack368\_miyabi\_cpu\_bench](src/desktop/surface_gl.rs#L3510), [partpack368\_rejects\_normal\_seam\_and\_split](src/desktop/surface_gl.rs#L3472), [plan368](src/desktop/surface_gl.rs#L1653), [record\_avatar\_packfast281](src/desktop/surface_gl.rs#L1984)
- [record\_partpack370](src/desktop/surface_gl.rs#L3454), [same\_source](src/desktop/surface_gl.rs#L1515), [stat368](src/desktop/surface_gl.rs#L1600), [with\_pack\_variant281](src/desktop/surface_gl.rs#L2046), [with\_room\_reuse](src/desktop/surface_gl.rs#L2004)

</details>

<details>
<summary>src/desktop/surface_skin.rs</summary>

**Edited region**

- [Buffers](src/desktop/surface_skin.rs#L6), [destroy](src/desktop/surface_skin.rs#L125), [new](src/desktop/surface_skin.rs#L17)

**New name**

- [make526](src/desktop/surface_skin.rs#L92), [upload526](src/desktop/surface_skin.rs#L116), [vao526](src/desktop/surface_skin.rs#L115)

</details>

<details>
<summary>src/desktop/windows_surfaces.rs</summary>

**New name**

- [CaptionGuard](src/desktop/windows_surfaces.rs#L23), [caption\_recovery](src/desktop/windows_surfaces.rs#L126), [keep\_reachable](src/desktop/windows_surfaces.rs#L28), [recovers\_a\_caption\_above\_the\_desktop\_or\_behind\_the\_taskbar](src/desktop/windows_surfaces.rs#L159), [recovers\_at\_the\_side\_and\_bottom\_without\_recentring](src/desktop/windows_surfaces.rs#L174), [rect](src/desktop/windows_surfaces.rs#L154), [respects\_a\_grabbable\_caption\_or\_an\_upper\_monitor](src/desktop/windows_surfaces.rs#L166), [work\_area](src/desktop/windows_surfaces.rs#L106)

</details>

<details>
<summary>src/profile.rs</summary>

**Edited region**

- [DecorSettings](src/profile.rs#L163), [Profile](src/profile.rs#L327), [catalog\_asset](src/profile.rs#L1227), [default](src/profile.rs#L95)

**New name**

- [DesktopTransition](src/profile.rs#L1298), [RoomBathComfort2](src/profile.rs#L306), [RoomDrinkSite](src/profile.rs#L186), [RoomKitchenSettings](src/profile.rs#L198), [RoomPlacedDrink](src/profile.rs#L188), [RoomTime](src/profile.rs#L264), [bath\_textiles\_original2](src/profile.rs#L321), [deserialize](src/profile.rs#L226), [empty\_note](src/profile.rs#L222), [full\_shelf](src/profile.rs#L219)
- [hands\_on](src/profile.rs#L221), [hint\_switch\_round\_trips\_independently\_from\_crosshair](src/profile.rs#L1282), [is\_auto](src/profile.rs#L274), [is\_default](src/profile.rs#L218), [mint\_is\_default\_and\_saved\_choices\_round\_trip](src/profile.rs#L1277), [monitor\_brightness140](src/profile.rs#L1311), [no\_placements](src/profile.rs#L223), [no\_stars](src/profile.rs#L220), [normalize\_bath\_textiles2](src/profile.rs#L320), [not\_crushed](src/profile.rs#L193)
- [not\_custom](src/profile.rs#L323), [older\_profiles\_default\_to\_hints\_on\_without\_changing\_crosshair](src/profile.rs#L1265), [read\_hint\_theme](src/profile.rs#L145), [read\_room\_contact\_shadows158](src/profile.rs#L298), [read\_room\_kitchen\_effects](src/profile.rs#L287), [resolve](src/profile.rs#L276), [room\_contact\_shadows158\_profile\_migration\_and\_normalization](src/profile.rs#L1315), [verify\_hint\_theme114](src/profile.rs#L1238)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/epi.rs</summary>

**New name**

- [App](vendor/eframe-present-trace361/src/epi.rs#L137), [CreationContext](vendor/eframe-present-trace361/src/epi.rs#L53), [Frame](vendor/eframe-present-trace361/src/epi.rs#L624), [HardwareAcceleration](vendor/eframe-present-trace361/src/epi.rs#L252), [IntegrationInfo](vendor/eframe-present-trace361/src/epi.rs#L824), [Location](vendor/eframe-present-trace361/src/epi.rs#L772), [NativeOptions](vendor/eframe-present-trace361/src/epi.rs#L279), [Renderer](vendor/eframe-present-trace361/src/epi.rs#L555), [Storage](vendor/eframe-present-trace361/src/epi.rs#L870), [WebGlContextOption](vendor/eframe-present-trace361/src/epi.rs#L532)
- [WebInfo](vendor/eframe-present-trace361/src/epi.rs#L759), [WebOptions](vendor/eframe-present-trace361/src/epi.rs#L473), [\_new\_kittest](vendor/eframe-present-trace361/src/epi.rs#L115), [as\_any\_mut](vendor/eframe-present-trace361/src/epi.rs#L167), [auto\_save\_interval](vendor/eframe-present-trace361/src/epi.rs#L201), [clear\_color](vendor/eframe-present-trace361/src/epi.rs#L215), [clone](vendor/eframe-present-trace361/src/epi.rs#L403), [default](vendor/eframe-present-trace361/src/epi.rs#L428), [display\_handle](vendor/eframe-present-trace361/src/epi.rs#L106), [flush](vendor/eframe-present-trace361/src/epi.rs#L878)
- [fmt](vendor/eframe-present-trace361/src/epi.rs#L590), [from\_str](vendor/eframe-present-trace361/src/epi.rs#L605), [get\_string](vendor/eframe-present-trace361/src/epi.rs#L872), [get\_value](vendor/eframe-present-trace361/src/epi.rs#L883), [gl](vendor/eframe-present-trace361/src/epi.rs#L732), [info](vendor/eframe-present-trace361/src/epi.rs#L705), [is\_web](vendor/eframe-present-trace361/src/epi.rs#L700), [mock](vendor/eframe-present-trace361/src/epi.rs#L840), [on\_exit](vendor/eframe-present-trace361/src/epi.rs#L189), [persist\_egui\_memory](vendor/eframe-present-trace361/src/epi.rs#L226)
- [raw\_input\_hook](vendor/eframe-present-trace361/src/epi.rs#L246), [register\_native\_glow\_texture](vendor/eframe-present-trace361/src/epi.rs#L741), [save](vendor/eframe-present-trace361/src/epi.rs#L179), [set\_string](vendor/eframe-present-trace361/src/epi.rs#L875), [set\_value](vendor/eframe-present-trace361/src/epi.rs#L899), [storage\_mut](vendor/eframe-present-trace361/src/epi.rs#L715), [storage](vendor/eframe-present-trace361/src/epi.rs#L710), [update](vendor/eframe-present-trace361/src/epi.rs#L149), [wgpu\_render\_state](vendor/eframe-present-trace361/src/epi.rs#L751), [window\_handle](vendor/eframe-present-trace361/src/epi.rs#L97)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/icon_data.rs</summary>

**New name**

- [IconDataExt](vendor/eframe-present-trace361/src/icon_data.rs#L6), [from\_image](vendor/eframe-present-trace361/src/icon_data.rs#L30), [from\_png\_bytes](vendor/eframe-present-trace361/src/icon_data.rs#L24), [to\_image](vendor/eframe-present-trace361/src/icon_data.rs#L11), [to\_png\_bytes](vendor/eframe-present-trace361/src/icon_data.rs#L17)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/lib.rs</summary>

**New name**

- [Error](vendor/eframe-present-trace361/src/lib.rs#L345), [SimpleApp](vendor/eframe-present-trace361/src/lib.rs#L324), [fmt](vendor/eframe-present-trace361/src/lib.rs#L417), [from](vendor/eframe-present-trace361/src/lib.rs#L379), [run\_native](vendor/eframe-present-trace361/src/lib.rs#L240), [run\_simple\_native](vendor/eframe-present-trace361/src/lib.rs#L319), [update](vendor/eframe-present-trace361/src/lib.rs#L329)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/app_icon.rs</summary>

**New name**

- [AppIconStatus](vendor/eframe-present-trace361/src/native/app_icon.rs#L40), [AppTitleIconSetter](vendor/eframe-present-trace361/src/native/app_icon.rs#L9), [create\_hicon\_with\_scale](vendor/eframe-present-trace361/src/native/app_icon.rs#L101), [new](vendor/eframe-present-trace361/src/native/app_icon.rs#L16), [set\_app\_icon\_windows](vendor/eframe-present-trace361/src/native/app_icon.rs#L81), [set\_title\_and\_icon\_mac](vendor/eframe-present-trace361/src/native/app_icon.rs#L202), [set\_title\_and\_icon](vendor/eframe-present-trace361/src/native/app_icon.rs#L61), [update](vendor/eframe-present-trace361/src/native/app_icon.rs#L31)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/doortrace565.rs</summary>

**New name**

- [Sample](vendor/eframe-present-trace361/src/native/doortrace565.rs#L11), [Scope](vendor/eframe-present-trace361/src/native/doortrace565.rs#L60), [Trace](vendor/eframe-present-trace361/src/native/doortrace565.rs#L12), [event](vendor/eframe-present-trace361/src/native/doortrace565.rs#L36), [frequency](vendor/eframe-present-trace361/src/native/doortrace565.rs#L10), [init](vendor/eframe-present-trace361/src/native/doortrace565.rs#L14), [opt](vendor/eframe-present-trace361/src/native/doortrace565.rs#L42), [outcome](vendor/eframe-present-trace361/src/native/doortrace565.rs#L67), [pose](vendor/eframe-present-trace361/src/native/doortrace565.rs#L44), [qpc](vendor/eframe-present-trace361/src/native/doortrace565.rs#L8)
- [scope](vendor/eframe-present-trace361/src/native/doortrace565.rs#L62), [shader\_scope](vendor/eframe-present-trace361/src/native/doortrace565.rs#L63), [tri](vendor/eframe-present-trace361/src/native/doortrace565.rs#L41)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/epi_integration.rs</summary>

**New name**

- [EpiIntegration](vendor/eframe-present-trace361/src/native/epi_integration.rs#L154), [apply\_window\_settings](vendor/eframe-present-trace361/src/native/epi_integration.rs#L93), [create\_storage\_with\_file](vendor/eframe-present-trace361/src/native/epi_integration.rs#L140), [create\_storage](vendor/eframe-present-trace361/src/native/epi_integration.rs#L131), [largest\_monitor\_point\_size](vendor/eframe-present-trace361/src/native/epi_integration.rs#L104), [load\_default\_egui\_icon](vendor/eframe-present-trace361/src/native/epi_integration.rs#L377), [load\_egui\_memory](vendor/eframe-present-trace361/src/native/epi_integration.rs#L398), [load\_window\_settings](vendor/eframe-present-trace361/src/native/epi_integration.rs#L388), [maybe\_autosave](vendor/eframe-present-trace361/src/native/epi_integration.rs#L333), [new](vendor/eframe-present-trace361/src/native/epi_integration.rs#L173)
- [on\_window\_event](vendor/eframe-present-trace361/src/native/epi_integration.rs#L233), [post\_rendering](vendor/eframe-present-trace361/src/native/epi_integration.rs#L322), [pre\_update](vendor/eframe-present-trace361/src/native/epi_integration.rs#L255), [prelude368\_end](vendor/eframe-present-trace361/src/native/epi_integration.rs#L408), [report\_frame\_time](vendor/eframe-present-trace361/src/native/epi_integration.rs#L318), [save](vendor/eframe-present-trace361/src/native/epi_integration.rs#L346), [should\_close](vendor/eframe-present-trace361/src/native/epi_integration.rs#L229), [update\_traced368](vendor/eframe-present-trace361/src/native/epi_integration.rs#L270), [update](vendor/eframe-present-trace361/src/native/epi_integration.rs#L262), [viewport\_builder](vendor/eframe-present-trace361/src/native/epi_integration.rs#L16)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/event_loop_context.rs</summary>

**New name**

- [EventLoopGuard](vendor/eframe-present-trace361/src/native/event_loop_context.rs#L8), [drop](vendor/eframe-present-trace361/src/native/event_loop_context.rs#L24), [new](vendor/eframe-present-trace361/src/native/event_loop_context.rs#L11), [with\_current\_event\_loop](vendor/eframe-present-trace361/src/native/event_loop_context.rs#L31), [with\_event\_loop\_context](vendor/eframe-present-trace361/src/native/event_loop_context.rs#L50)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/file_storage.rs</summary>

**New name**

- [FileStorage](vendor/eframe-present-trace361/src/native/file_storage.rs#L100), [directories\_storage\_dir](vendor/eframe-present-trace361/src/native/file_storage.rs#L253), [drop](vendor/eframe-present-trace361/src/native/file_storage.rs#L108), [flush](vendor/eframe-present-trace361/src/native/file_storage.rs#L163), [from\_app\_id](vendor/eframe-present-trace361/src/native/file_storage.rs#L131), [from\_ron\_filepath](vendor/eframe-present-trace361/src/native/file_storage.rs#L118), [get\_string](vendor/eframe-present-trace361/src/native/file_storage.rs#L152), [read\_ron](vendor/eframe-present-trace361/src/native/file_storage.rs#L226), [roaming\_appdata](vendor/eframe-present-trace361/src/native/file_storage.rs#L46), [save\_to\_disk](vendor/eframe-present-trace361/src/native/file_storage.rs#L193)
- [set\_string](vendor/eframe-present-trace361/src/native/file_storage.rs#L156), [storage\_dir](vendor/eframe-present-trace361/src/native/file_storage.rs#L17), [storage\_path\_matches\_directories](vendor/eframe-present-trace361/src/native/file_storage.rs#L259), [wcslen](vendor/eframe-present-trace361/src/native/file_storage.rs#L59)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/glow_integration.rs</summary>

**New name**

- [GlowWinitApp](vendor/eframe-present-trace361/src/native/glow_integration.rs#L48), [GlowWinitRunning](vendor/eframe-present-trace361/src/native/glow_integration.rs#L63), [GlutinWindowContext](vendor/eframe-present-trace361/src/native/glow_integration.rs#L288), [Pace488](vendor/eframe-present-trace361/src/native/glow_integration.rs#L722), [Pack494Batch](vendor/eframe-present-trace361/src/native/glow_integration.rs#L815), [RigPack491](vendor/eframe-present-trace361/src/native/glow_integration.rs#L781), [StartupFence377](vendor/eframe-present-trace361/src/native/glow_integration.rs#L88), [Ui489](vendor/eframe-present-trace361/src/native/glow_integration.rs#L750), [Viewport](vendor/eframe-present-trace361/src/native/glow_integration.rs#L307), [adjacent](vendor/eframe-present-trace361/src/native/glow_integration.rs#L109)
- [cancel\_play\_warm382](vendor/eframe-present-trace361/src/native/glow_integration.rs#L876), [change\_gl\_context368](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1498), [change\_gl\_context](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1489), [create\_glutin\_windowed\_context](vendor/eframe-present-trace361/src/native/glow_integration.rs#L346), [device\_event](vendor/eframe-present-trace361/src/native/glow_integration.rs#L651), [egui\_ctx](vendor/eframe-present-trace361/src/native/glow_integration.rs#L552), [get\_proc\_address](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1922), [handle\_viewport\_output](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1940), [init\_run\_state](vendor/eframe-present-trace361/src/native/glow_integration.rs#L396), [initialize\_all\_windows](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1737)
- [initialize\_or\_update\_viewport](vendor/eframe-present-trace361/src/native/glow_integration.rs#L2001), [initialize\_window](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1751), [new](vendor/eframe-present-trace361/src/native/glow_integration.rs#L329), [on\_accesskit\_event](vendor/eframe-present-trace361/src/native/glow_integration.rs#L693), [on\_suspend](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1867), [on\_window\_event](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1310), [ordinary478\_fence\_slot](vendor/eframe-present-trace361/src/native/glow_integration.rs#L100), [pacing488\_enabled](vendor/eframe-present-trace361/src/native/glow_integration.rs#L717), [pacing488\_mark](vendor/eframe-present-trace361/src/native/glow_integration.rs#L721), [pacing488\_record](vendor/eframe-present-trace361/src/native/glow_integration.rs#L724)
- [pack494\_record](vendor/eframe-present-trace361/src/native/glow_integration.rs#L817), [plain](vendor/eframe-present-trace361/src/native/glow_integration.rs#L106), [play\_warm382\_abort](vendor/eframe-present-trace361/src/native/glow_integration.rs#L864), [play\_warm382\_blocked](vendor/eframe-present-trace361/src/native/glow_integration.rs#L861), [prelude368\_enabled](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1467), [prelude368\_end](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1471), [present\_trace361\_done](vendor/eframe-present-trace361/src/native/glow_integration.rs#L852), [present\_trace361\_frame](vendor/eframe-present-trace361/src/native/glow_integration.rs#L836), [quant](vendor/eframe-present-trace361/src/native/glow_integration.rs#L805), [remove\_viewports\_not\_in](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1926)
- [render\_immediate\_viewport](vendor/eframe-present-trace361/src/native/glow_integration.rs#L2067), [report\_viewport369](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1482), [resize](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1898), [resumed](vendor/eframe-present-trace361/src/native/glow_integration.rs#L625), [rig\_pack491\_record](vendor/eframe-present-trace361/src/native/glow_integration.rs#L783), [run\_ui\_and\_paint](vendor/eframe-present-trace361/src/native/glow_integration.rs#L613), [save\_and\_destroy](vendor/eframe-present-trace361/src/native/glow_integration.rs#L587), [save\_screenshot\_and\_exit](vendor/eframe-present-trace361/src/native/glow_integration.rs#L2214), [save](vendor/eframe-present-trace361/src/native/glow_integration.rs#L573), [startup\_fence377\_enabled](vendor/eframe-present-trace361/src/native/glow_integration.rs#L280)
- [static\_warm382\_play\_enabled](vendor/eframe-present-trace361/src/native/glow_integration.rs#L261), [suspended](vendor/eframe-present-trace361/src/native/glow_integration.rs#L643), [ui489\_record](vendor/eframe-present-trace361/src/native/glow_integration.rs#L752), [viewport369\_enabled](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1474), [viewport](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1883), [window\_event](vendor/eframe-present-trace361/src/native/glow_integration.rs#L679), [window\_id\_from\_viewport\_id](vendor/eframe-present-trace361/src/native/glow_integration.rs#L567), [window\_opt](vendor/eframe-present-trace361/src/native/glow_integration.rs#L1889), [window](vendor/eframe-present-trace361/src/native/glow_integration.rs#L556)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/run.rs</summary>

**New name**

- [WinitAppWrapper](vendor/eframe-present-trace361/src/native/run.rs#L69), [check\_redraw\_requests](vendor/eframe-present-trace361/src/native/run.rs#L170), [create\_event\_loop](vendor/eframe-present-trace361/src/native/run.rs#L19), [device\_event](vendor/eframe-present-trace361/src/native/run.rs#L226), [exiting](vendor/eframe-present-trace361/src/native/run.rs#L217), [handle\_event\_result](vendor/eframe-present-trace361/src/native/run.rs#L86), [new\_events](vendor/eframe-present-trace361/src/native/run.rs#L284), [new](vendor/eframe-present-trace361/src/native/run.rs#L77), [resumed](vendor/eframe-present-trace361/src/native/run.rs#L207), [run\_and\_exit](vendor/eframe-present-trace361/src/native/run.rs#L326)
- [run\_and\_return](vendor/eframe-present-trace361/src/native/run.rs#L315), [run\_glow](vendor/eframe-present-trace361/src/native/run.rs#L340), [run\_wgpu](vendor/eframe-present-trace361/src/native/run.rs#L365), [suspended](vendor/eframe-present-trace361/src/native/run.rs#L198), [user\_event](vendor/eframe-present-trace361/src/native/run.rs#L241), [window\_event](vendor/eframe-present-trace361/src/native/run.rs#L292), [with\_event\_loop](vendor/eframe-present-trace361/src/native/run.rs#L47)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/wgpu_integration.rs</summary>

**New name**

- [SharedState](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L67), [Viewport](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L77), [WgpuWinitApp](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L37), [WgpuWinitRunning](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L52), [create\_window](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L900), [device\_event](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L428), [drop\_window](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L167), [egui\_ctx](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L327), [handle\_viewport\_output](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L1052), [init\_run\_state](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L176)
- [initialize\_or\_update\_viewport](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L1107), [initialize\_window](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L854), [initialized\_all\_windows](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L123), [new](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L99), [on\_accesskit\_event](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L471), [on\_window\_event](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L750), [recreate\_window](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L146), [remove\_viewports\_not\_in](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L1037), [render\_immediate\_viewport](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L922), [resumed](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L385)
- [run\_ui\_and\_paint](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L371), [save\_and\_destroy](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L365), [save](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L358), [suspended](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L422), [window\_event](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L455), [window\_id\_from\_viewport\_id](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L344), [window](vendor/eframe-present-trace361/src/native/wgpu_integration.rs#L331)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/native/winit_integration.rs</summary>

**New name**

- [EventResult](vendor/eframe-present-trace361/src/native/winit_integration.rs#L106), [UserEvent](vendor/eframe-present-trace361/src/native/winit_integration.rs#L41), [WinitApp](vendor/eframe-present-trace361/src/native/winit_integration.rs#L66), [create\_egui\_context](vendor/eframe-present-trace361/src/native/winit_integration.rs#L13), [device\_event](vendor/eframe-present-trace361/src/native/winit_integration.rs#L87), [egui\_ctx](vendor/eframe-present-trace361/src/native/winit_integration.rs#L67), [from](vendor/eframe-present-trace361/src/native/winit_integration.rs#L61), [on\_accesskit\_event](vendor/eframe-present-trace361/src/native/winit_integration.rs#L102), [on\_accesskit\_window\_event](vendor/eframe-present-trace361/src/native/winit_integration.rs#L131), [resumed](vendor/eframe-present-trace361/src/native/winit_integration.rs#L85)
- [run\_ui\_and\_paint](vendor/eframe-present-trace361/src/native/winit_integration.rs#L77), [save\_and\_destroy](vendor/eframe-present-trace361/src/native/winit_integration.rs#L75), [save](vendor/eframe-present-trace361/src/native/winit_integration.rs#L73), [suspended](vendor/eframe-present-trace361/src/native/winit_integration.rs#L83), [window\_event](vendor/eframe-present-trace361/src/native/winit_integration.rs#L94), [window\_id\_from\_viewport\_id](vendor/eframe-present-trace361/src/native/winit_integration.rs#L71), [window](vendor/eframe-present-trace361/src/native/winit_integration.rs#L69)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/stopwatch.rs</summary>

**New name**

- [Stopwatch](vendor/eframe-present-trace361/src/stopwatch.rs#L5), [new](vendor/eframe-present-trace361/src/stopwatch.rs#L13), [pause](vendor/eframe-present-trace361/src/stopwatch.rs#L25), [resume](vendor/eframe-present-trace361/src/stopwatch.rs#L31), [start](vendor/eframe-present-trace361/src/stopwatch.rs#L20), [total\_time\_ns](vendor/eframe-present-trace361/src/stopwatch.rs#L36), [total\_time\_sec](vendor/eframe-present-trace361/src/stopwatch.rs#L47)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/app_runner.rs</summary>

**New name**

- [AppRunner](vendor/eframe-present-trace361/src/web/app_runner.rs#L7), [LocalStorage](vendor/eframe-present-trace361/src/web/app_runner.rs#L379), [app\_mut](vendor/eframe-present-trace361/src/web/app_runner.rs#L142), [auto\_save\_if\_needed](vendor/eframe-present-trace361/src/web/app_runner.rs#L150), [canvas](vendor/eframe-present-trace361/src/web/app_runner.rs#L167), [destroy](vendor/eframe-present-trace361/src/web/app_runner.rs#L171), [drop](vendor/eframe-present-trace361/src/web/app_runner.rs#L29), [egui\_ctx](vendor/eframe-present-trace361/src/web/app_runner.rs#L135), [flush](vendor/eframe-present-trace361/src/web/app_runner.rs#L390), [get\_string](vendor/eframe-present-trace361/src/web/app_runner.rs#L382)
- [handle\_platform\_output](vendor/eframe-present-trace361/src/web/app_runner.rs#L306), [has\_focus](vendor/eframe-present-trace361/src/web/app_runner.rs#L183), [has\_outstanding\_paint\_data](vendor/eframe-present-trace361/src/web/app_runner.rs#L176), [logic](vendor/eframe-present-trace361/src/web/app_runner.rs#L210), [new](vendor/eframe-present-trace361/src/web/app_runner.rs#L37), [paint](vendor/eframe-present-trace361/src/web/app_runner.rs#L270), [report\_frame\_time](vendor/eframe-present-trace361/src/web/app_runner.rs#L302), [save](vendor/eframe-present-trace361/src/web/app_runner.rs#L157), [set\_string](vendor/eframe-present-trace361/src/web/app_runner.rs#L386), [update\_focus](vendor/eframe-present-trace361/src/web/app_runner.rs#L193)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/backend.rs</summary>

**New name**

- [NeedRepaint](vendor/eframe-present-trace361/src/web/backend.rs#L53), [WebInput](vendor/eframe-present-trace361/src/web/backend.rs#L13), [clear](vendor/eframe-present-trace361/src/web/backend.rs#L69), [default](vendor/eframe-present-trace361/src/web/backend.rs#L56), [needs\_repaint](vendor/eframe-present-trace361/src/web/backend.rs#L78), [new\_frame](vendor/eframe-present-trace361/src/web/backend.rs#L22), [parse\_query\_map](vendor/eframe-present-trace361/src/web/backend.rs#L122), [repaint\_after](vendor/eframe-present-trace361/src/web/backend.rs#L73), [repaint\_asap](vendor/eframe-present-trace361/src/web/backend.rs#L82), [set\_focus](vendor/eframe-present-trace361/src/web/backend.rs#L37)
- [test\_parse\_query](vendor/eframe-present-trace361/src/web/backend.rs#L144), [user\_agent](vendor/eframe-present-trace361/src/web/backend.rs#L90), [web\_location](vendor/eframe-present-trace361/src/web/backend.rs#L95), [when\_to\_repaint](vendor/eframe-present-trace361/src/web/backend.rs#L64)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/events.rs</summary>

**New name**

- [ResizeObserverContext](vendor/eframe-present-trace361/src/web/events.rs#L881), [drop](vendor/eframe-present-trace361/src/web/events.rs#L889), [get\_display\_size](vendor/eframe-present-trace361/src/web/events.rs#L955), [install\_blur\_focus](vendor/eframe-present-trace361/src/web/events.rs#L111), [install\_color\_scheme\_change\_event](vendor/eframe-present-trace361/src/web/events.rs#L443), [install\_copy\_cut\_paste](vendor/eframe-present-trace361/src/web/events.rs#L307), [install\_dpr\_change\_event](vendor/eframe-present-trace361/src/web/events.rs#L401), [install\_drag\_and\_drop](vendor/eframe-present-trace361/src/web/events.rs#L778), [install\_event\_handlers](vendor/eframe-present-trace361/src/web/events.rs#L63), [install\_keydown](vendor/eframe-present-trace361/src/web/events.rs#L125)
- [install\_keyup](vendor/eframe-present-trace361/src/web/events.rs#L255), [install\_mouseleave](vendor/eframe-present-trace361/src/web/events.rs#L609), [install\_mousemove](vendor/eframe-present-trace361/src/web/events.rs#L584), [install\_pointerdown](vendor/eframe-present-trace361/src/web/events.rs#L480), [install\_pointerup](vendor/eframe-present-trace361/src/web/events.rs#L517), [install\_touchcancel](vendor/eframe-present-trace361/src/web/events.rs#L722), [install\_touchend](vendor/eframe-present-trace361/src/web/events.rs#L679), [install\_touchmove](vendor/eframe-present-trace361/src/web/events.rs#L655), [install\_touchstart](vendor/eframe-present-trace361/src/web/events.rs#L626), [install\_wheel](vendor/eframe-present-trace361/src/web/events.rs#L736)
- [install\_window\_events](vendor/eframe-present-trace361/src/web/events.rs#L371), [is\_interested\_in\_pointer\_event](vendor/eframe-present-trace361/src/web/events.rs#L572), [new](vendor/eframe-present-trace361/src/web/events.rs#L895), [observe](vendor/eframe-present-trace361/src/web/events.rs#L943), [on\_keydown](vendor/eframe-present-trace361/src/web/events.rs#L162), [on\_keyup](vendor/eframe-present-trace361/src/web/events.rs#L260), [paint\_and\_schedule](vendor/eframe-present-trace361/src/web/events.rs#L21), [paint\_if\_needed](vendor/eframe-present-trace361/src/web/events.rs#L31), [prevent\_default\_and\_stop\_propagation](vendor/eframe-present-trace361/src/web/events.rs#L462), [should\_prevent\_default\_for\_key](vendor/eframe-present-trace361/src/web/events.rs#L212)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/input.rs</summary>

**New name**

- [button\_from\_mouse\_event](vendor/eframe-present-trace361/src/web/input.rs#L16), [modifiers\_from\_kb\_event](vendor/eframe-present-trace361/src/web/input.rs#L152), [modifiers\_from\_mouse\_event](vendor/eframe-present-trace361/src/web/input.rs#L168), [modifiers\_from\_wheel\_event](vendor/eframe-present-trace361/src/web/input.rs#L184), [pos\_from\_mouse\_event](vendor/eframe-present-trace361/src/web/input.rs#L3), [pos\_from\_touch](vendor/eframe-present-trace361/src/web/input.rs#L73), [primary\_touch\_pos](vendor/eframe-present-trace361/src/web/input.rs#L30), [push\_touches](vendor/eframe-present-trace361/src/web/input.rs#L85), [text\_from\_keyboard\_event](vendor/eframe-present-trace361/src/web/input.rs#L101), [translate\_key](vendor/eframe-present-trace361/src/web/input.rs#L148)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/mod.rs</summary>

**New name**

- [canvas\_content\_rect](vendor/eframe-present-trace361/src/web/mod.rs#L131), [canvas\_size\_in\_points](vendor/eframe-present-trace361/src/web/mod.rs#L157), [create\_clipboard\_item](vendor/eframe-present-trace361/src/web/mod.rs#L267), [cursor\_web\_name](vendor/eframe-present-trace361/src/web/mod.rs#L290), [focused\_element](vendor/eframe-present-trace361/src/web/mod.rs#L67), [has\_focus](vendor/eframe-present-trace361/src/web/mod.rs#L75), [is\_safari\_browser](vendor/eframe-present-trace361/src/web/mod.rs#L363), [location\_hash](vendor/eframe-present-trace361/src/web/mod.rs#L345), [native\_pixels\_per\_point](vendor/eframe-present-trace361/src/web/mod.rs#L99), [now\_sec](vendor/eframe-present-trace361/src/web/mod.rs#L87)
- [open\_url](vendor/eframe-present-trace361/src/web/mod.rs#L333), [percent\_decode](vendor/eframe-present-trace361/src/web/mod.rs#L356), [prefers\_color\_scheme\_dark](vendor/eframe-present-trace361/src/web/mod.rs#L118), [set\_clipboard\_image](vendor/eframe-present-trace361/src/web/mod.rs#L202), [set\_clipboard\_text](vendor/eframe-present-trace361/src/web/mod.rs#L181), [set\_cursor\_icon](vendor/eframe-present-trace361/src/web/mod.rs#L171), [string\_from\_js\_value](vendor/eframe-present-trace361/src/web/mod.rs#L57), [system\_theme](vendor/eframe-present-trace361/src/web/mod.rs#L111), [theme\_from\_dark\_mode](vendor/eframe-present-trace361/src/web/mod.rs#L122), [to\_image](vendor/eframe-present-trace361/src/web/mod.rs#L245)
- [to\_png\_bytes](vendor/eframe-present-trace361/src/web/mod.rs#L255), [try\_has\_focus](vendor/eframe-present-trace361/src/web/mod.rs#L76)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/panic_handler.rs</summary>

**New name**

- [PanicHandlerInner](vendor/eframe-present-trace361/src/web/panic_handler.rs#L53), [PanicHandler](vendor/eframe-present-trace361/src/web/panic_handler.rs#L12), [PanicSummary](vendor/eframe-present-trace361/src/web/panic_handler.rs#L62), [callstack](vendor/eframe-present-trace361/src/web/panic_handler.rs#L81), [error](vendor/eframe-present-trace361/src/web/panic_handler.rs#L89), [has\_panicked](vendor/eframe-present-trace361/src/web/panic_handler.rs#L42), [install](vendor/eframe-present-trace361/src/web/panic_handler.rs#L16), [message](vendor/eframe-present-trace361/src/web/panic_handler.rs#L76), [new](vendor/eframe-present-trace361/src/web/panic_handler.rs#L69), [panic\_summary](vendor/eframe-present-trace361/src/web/panic_handler.rs#L47)
- [stack](vendor/eframe-present-trace361/src/web/panic_handler.rs#L97)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/screen_reader.rs</summary>

**New name**

- [speak](vendor/eframe-present-trace361/src/web/screen_reader.rs#L2)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/storage.rs</summary>

**New name**

- [load\_memory](vendor/eframe-present-trace361/src/web/storage.rs#L16), [local\_storage\_get](vendor/eframe-present-trace361/src/web/storage.rs#L6), [local\_storage\_set](vendor/eframe-present-trace361/src/web/storage.rs#L11), [local\_storage](vendor/eframe-present-trace361/src/web/storage.rs#L1), [save\_memory](vendor/eframe-present-trace361/src/web/storage.rs#L33)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/text_agent.rs</summary>

**New name**

- [TextAgent](vendor/eframe-present-trace361/src/web/text_agent.rs#L10), [attach](vendor/eframe-present-trace361/src/web/text_agent.rs#L17), [blur](vendor/eframe-present-trace361/src/web/text_agent.rs#L174), [drop](vendor/eframe-present-trace361/src/web/text_agent.rs#L188), [focus](vendor/eframe-present-trace361/src/web/text_agent.rs#L162), [has\_focus](vendor/eframe-present-trace361/src/web/text_agent.rs#L158), [is\_mobile\_safari](vendor/eframe-present-trace361/src/web/text_agent.rs#L194), [move\_to](vendor/eframe-present-trace361/src/web/text_agent.rs#L114), [set\_focus](vendor/eframe-present-trace361/src/web/text_agent.rs#L150)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/web_logger.rs</summary>

**New name**

- [WebLogger](vendor/eframe-present-trace361/src/web/web_logger.rs#L2), [debug](vendor/eframe-present-trace361/src/web/web_logger.rs#L84), [enabled](vendor/eframe-present-trace361/src/web/web_logger.rs#L21), [flush](vendor/eframe-present-trace361/src/web/web_logger.rs#L69), [info](vendor/eframe-present-trace361/src/web/web_logger.rs#L88), [init](vendor/eframe-present-trace361/src/web/web_logger.rs#L8), [log](vendor/eframe-present-trace361/src/web/web_logger.rs#L40), [new](vendor/eframe-present-trace361/src/web/web_logger.rs#L15), [shorten\_file\_path](vendor/eframe-present-trace361/src/web/web_logger.rs#L114), [test\_shorten\_file\_path](vendor/eframe-present-trace361/src/web/web_logger.rs#L127)
- [trace](vendor/eframe-present-trace361/src/web/web_logger.rs#L80), [warn](vendor/eframe-present-trace361/src/web/web_logger.rs#L92)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/web_painter.rs</summary>

**New name**

- [WebPainter](vendor/eframe-present-trace361/src/web/web_painter.rs#L7), [canvas](vendor/eframe-present-trace361/src/web/web_painter.rs#L14), [destroy](vendor/eframe-present-trace361/src/web/web_painter.rs#L34), [handle\_screenshots](vendor/eframe-present-trace361/src/web/web_painter.rs#L31), [max\_texture\_side](vendor/eframe-present-trace361/src/web/web_painter.rs#L17), [paint\_and\_update\_textures](vendor/eframe-present-trace361/src/web/web_painter.rs#L22)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/web_painter_glow.rs</summary>

**New name**

- [WebPainterGlow](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L12), [canvas](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L49), [destroy](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L83), [gl](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L19), [handle\_screenshots](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L87), [init\_glow\_context\_from\_canvas](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L102), [init\_webgl1](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L126), [init\_webgl2](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L150), [is\_safari\_and\_webkit\_gtk](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L186), [max\_texture\_side](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L45)
- [new](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L23), [paint\_and\_update\_textures](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L53), [webgl1\_requires\_brightening](vendor/eframe-present-trace361/src/web/web_painter_glow.rs#L167)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs</summary>

**New name**

- [WebPainterWgpu](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L11), [canvas](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L116), [destroy](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L326), [generate\_depth\_texture\_view](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L31), [handle\_screenshots](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L313), [max\_texture\_side](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L120), [new](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L59), [paint\_and\_update\_textures](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L126), [render\_state](vendor/eframe-present-trace361/src/web/web_painter_wgpu.rs#L27)

</details>

<details>
<summary>vendor/eframe-present-trace361/src/web/web_runner.rs</summary>

**New name**

- [AnimationFrameRequest](vendor/eframe-present-trace361/src/web/web_runner.rs#L268), [EventToUnsubscribe](vendor/eframe-present-trace361/src/web/web_runner.rs#L289), [IntervalHandle](vendor/eframe-present-trace361/src/web/web_runner.rs#L284), [TargetEvent](vendor/eframe-present-trace361/src/web/web_runner.rs#L277), [WebRunner](vendor/eframe-present-trace361/src/web/web_runner.rs#L19), [add\_event\_listener\_ex](vendor/eframe-present-trace361/src/web/web_runner.rs#L192), [add\_event\_listener](vendor/eframe-present-trace361/src/web/web_runner.rs#L172), [app\_mut](vendor/eframe-present-trace361/src/web/web_runner.rs#L160), [destroy](vendor/eframe-present-trace361/src/web/web_runner.rs#L128), [has\_panicked](vendor/eframe-present-trace361/src/web/web_runner.rs#L99)
- [new](vendor/eframe-present-trace361/src/web/web_runner.rs#L41), [panic\_summary](vendor/eframe-present-trace361/src/web/web_runner.rs#L104), [request\_animation\_frame](vendor/eframe-present-trace361/src/web/web_runner.rs#L237), [start](vendor/eframe-present-trace361/src/web/web_runner.rs#L57), [try\_lock](vendor/eframe-present-trace361/src/web/web_runner.rs#L143), [unsubscribe\_from\_all\_events](vendor/eframe-present-trace361/src/web/web_runner.rs#L108), [unsubscribe](vendor/eframe-present-trace361/src/web/web_runner.rs#L297)

</details>

