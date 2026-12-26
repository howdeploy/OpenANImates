# Historical builds 74–150: kitchen, interaction and digital surfaces

[Build index](HISTORY.md) · [Room walkthrough](CHANGES.md) · [Performance and limitations](PERFORMANCE.md) · [Asset provenance](CREDITS.md)

This chapter records historical Windows development packages and separate experiments, not 77 independent public releases. The links identify corresponding areas in the **596 source tree** for review, not immutable copies of the older binaries. Old notes, retained snapshots, predecessor comparisons and test results have different evidentiary weight. Where a result was carried forward in later work, that does not prove the old implementation survived byte-for-byte. Native action tests and sampled views are not complete manual playthroughs.

## Kitchen foundation and recipes (74–87)

### 74 — Tea and preparation state

The initial kitchen pass extended the existing 73 kitchen interactions: the retained source has the tea interaction points, ingredient preparation, door clearance and a state machine for carrying, loading, cooking and serving. A dedicated tea-scene generator and Windows executable survive. **Verification:** historical source and build record; no isolated matched gameplay result was recovered for 74. The next package rewrote the cooking states. Review [kitchen actions](src/desktop/game/kitchen.rs) and [tea flow](src/desktop/game/tea108.rs).

### 75 — Timed egg and pancake actions

The transition from 74 added the Fry state, separate completion times (six seconds for eggs, eight for pancakes), and a pancake turn condition at four seconds. Changes in the pose and vertex paths support the staged cooked/held food rather than replacing the apartment. Earlier tea/media assistance also changed. **Verification:** the retained 75 snapshot and executable establish implementation, not visual or timing acceptance. The cooking flow continued through 76 and the later physical cooking passes. See [kitchen actions](src/desktop/game/kitchen.rs) and [vertex transforms](src/desktop/game/room.vert).

### 76 — Coffee stations, soup preparation and helper route

Added the galley subsystem alongside the kitchen, improved the kettle/coffee actions, drawer and ingredient workflow, soup helper route and the handheld knife/teapot transforms. The historical handoff confirmed tea, espresso/latte, frying, dishes, and selection of tomato, cheese, basil and mushroom from storage. The hands were made visible in sampled board and pouring phases. **Verification:** native kitchen checks and sample frames; live compatible companion and full motion from the reverse side were not confirmed. The helper route required a dedicated correction in 77. See [galley](src/desktop/game/galley.rs), [companion service](src/desktop/game/drink.rs) and [navigation](src/desktop/game/navigation.rs).

### 77 — Physical cookware and independent broth

The new cup, hollow spout, teapot, saucer, board, knife, pan, lid, bowls, sliced produce, pizza and utensils were modeled with functional edges and attachment points. The helper pours water into the cooking pot, not the player's ordinary mug, with a separate level and a cancellation path before heating. Invisible fixed kitchen ranges were excluded without changing the draw ordering or shadow pass.

**Verification:** six meshes changed; node tree and mesh count remained identical (157 meshes), with 13,638 extra triangles. At 1100×710, MSAA2, AF16, 2048 shadows and full scale on NVIDIA, kitchen GPU p90 was 9.167→9.399 ms versus 76. In the same 77 executable, bedroom culling removed 40,632 triangles (449,133→408,501), retained an identical sampled image and changed p90 5.891→5.855 ms. Native broth tests exercised cancellation, open drawer and a subsequent tea request; only final IK completion was simulated. Live rig contact remains open. The coffee, cookware, fixtures, food, hands, broth QA and optimization work packages were integrated into 77, not independent releases. Review [drink service](src/desktop/game/drink.rs), [interior](src/desktop/game/interior.rs), [renderer](src/desktop/game/render.rs).

### 78 — Stocked refrigerator, drink lifecycle and meal carry

Added separate drawers, real shelf/door hardware and interior LEDs; nine interactive drinks can be taken, opened, sipped, returned and replenished after the door closes. Added utensil shapes and separate meal carry, table placement, retrieval and washing while retaining quick serving. Inactive drinks were omitted when the door was closed and no drink was held.

**Verification:** native kitchen/drink and meal transfer checks; images for opening states, drawers, carry and utensils. Matched fixed-camera GPU p90 closed 7.778→7.720 ms and open 7.462→7.322 ms versus 77; these small changes are not a global speedup. Spatial audio synthesis was checked in software, not on physical speakers. The beverage, cabinet, dinner, fridge, drinks and utensil packages are represented in this integration. See [beverages](src/desktop/game/beverages.rs), [dinner](src/desktop/game/dinner.rs), [shadow scheduling](src/desktop/game/render/shadows.rs).

### 79 — Snack recipes, storage and saved preferences

Introduced ramen, sandwich and toast, one/two portions, seasoning, quick serving and nine valid drink landing positions. The new cabinet geometry exposes three more interiors; under-sink plumbing no longer intersects the basin. Added oven display logic and profile persistence for drink quantity and cooking preferences; active appliances safely reset off.

**Verification:** kitchen and cabinet native checks passed. Small oven digit clipping remained and was revised in 80. Cabinets, details, persistence, placement, recipes and snacks were separate work packages for this candidate. See [snacks](src/desktop/game/snacks.rs), [cabinet actions](src/desktop/game/kitchen_cabinets.rs), [profile](src/profile.rs).

### 80 — Counter appliances, desserts and fridge note

Introduced selectable toaster, blender and frother, timed operations and six snack/dessert choices; the minibar mixes sources with ice and citrus and retains the physical glass. The fridge checklist became interactive and the oven digits were corrected. **Verification:** native appliances, kitchen/cabinet, notes, beverages and profile checks. A microwave was intentionally omitted because no safe space had yet been measured. Appliance model/runtime, bar, dessert and note packages contributed to this build. See [appliances](src/desktop/game/appliances.rs), [fridge note](src/desktop/game/fridge_note.rs), [beverages](src/desktop/game/beverages.rs).

### 81 — Kitchen palettes, latte art and guest dining

Five independent cabinet mechanisms and actual contents, three Atelier palettes plus Custom and separate heart, rosetta and tulip latte designs. Added a dinner invitation, navigation to an actual reserved chair, drink/meal offers and return behavior. **Verification:** native kitchen and cabinet suite, profile and 41 groups/492 swatches, latte tests and synthetic resident movement. No live guest rig: chewing, grip and other character animation were not established. Microwave remained deferred. Separate Atelier, cabinet, dinner guest and latte work packages were integrated. See [guest](src/desktop/game/guest.rs), [decor](src/desktop/game/decor.rs), [galley](src/desktop/game/galley.rs).

### 82 — Local curtain motion and materials

Refined 24 rings/hooks, collars, heading and side seams, removing 1,120 triangles. Damped follow-through responds to the rail, with local breeze only when the bedroom sash is open; both panels settle at rest and reverse without a rail jump. Four opaque fabric options preserve independent color customization per room. **Verification:** 30/60/144 Hz motion tests, 16 fabric combinations and profile/cancel checks. Hall window does not open. Curtain detail, fabric and motion packages contributed to the integration. See [curtain motion](src/desktop/game/curtain_motion.rs), [decor](src/desktop/game/decor.rs).

### 83 — Optional recipe objective

Added the contextual recipe HUD and 13-entry quick picker on J; Shift+J hides/restores the pin, the objective follows actual cooking progress and hides outside the kitchen. The phone and free cooking remain usable. **Verification:** native recipe and existing regression checks plus sampled images; no full manual mouse walkthrough. With identical night settings and fixed cameras, GPU p90 kitchen 8.404→9.615 ms and hall 6.783→7.470 ms from 77 to 83 (81 intermediate 9.275 and 7.136 ms). More functionality and geometry raised cost. The recipe HUD package is represented by this build. See [recipe HUD](src/desktop/game/recipe_hud.rs).

### 84 — Illustrated physical cookbook

Reworked the recipe presentation around category navigation, artwork atlas, actual ingredient list and mix/cooking progress instead of the original compact picker alone. **Verification:** the retained snapshot adds the illustrated asset and cookbook functions; 85's native cookbook checks provide evidence for the subsequent iteration, not an isolated 84 acceptance. Recipe book and art packages were integrated. See [recipe HUD](src/desktop/game/recipe_hud.rs).

### 85 — Curtain adjustment and 15 recipes

Four cookbook categories, 15 recipe/drink entries and transparent thumbnail renders from the apartment scene; available actions and portions track actual reach and ingredients. The curtain editor adds a physical quick action on E and manual adjustment on Shift+E with Apply/Cancel, without changing the closed silhouette. **Verification:** native motion at 30/60/144 Hz, undo and existing regression suite. An unsupported arrow glyph in the footer was corrected in 86. Curtain control and geometry packages were integrated. See [curtain control](src/desktop/game/curtain_control.rs), [recipe HUD](src/desktop/game/recipe_hud.rs).

### 86 — Refrigerator relocation and real reach

Moved the refrigerator 350 mm along the counter, extended the worktop and created an open niche. The source adjusts the action volumes and light/contact calculation along with geometry rather than moving the mesh alone. **Verification:** layout and reach acceptance carried into the 87 tests for doors, sweep, note and stock targets; this did not show every surrounding collision. Layout audit and runtime packages accompany this candidate. See [kitchen layout](src/desktop/game/kitchen.rs), [beverages](src/desktop/game/beverages.rs).

### 87 — Microwave, freezer and physical stock

Introduced a compact microwave after the space correction, seven additional physical packages, three independently sliding freezer trays, revised bottle shapes and caps, and stock-to-meal actions. **Verification:** native fridge layout, microwave and stock checks; neck illumination and stocking density remained incomplete. The appliance layout, beverage art, microwave runtime and stock audit packages were integrated. See [stock](src/desktop/game/fridge_stock.rs), [microwave](src/desktop/game/microwave.rs).

## Effects, placement and packaging (88–107)

### 88 — Heat, condensation and cold effects

Added separate cold and heat state modules; beverage cooling and liquid/neck lighting were refined. Visible heat, steam, condensation and cooling now track actual appliance and door state instead of unconditional effects. **Verification:** subsequent native heat/cold checks and final 100 audit cover the retained functionality; the 88 snapshot identifies the implementation, not a global GPU saving. Bottle light and heat effects were the specialist packages. See [cold](src/desktop/game/kitchen_cold88.rs), [heat](src/desktop/game/kitchen_heat88.rs).

### 89 — Independent appliance controls

Reworked appliance focus, control, volumes and run/preview functions, with modeling and food-art passes. The endpoint actions must agree with the actual model even while another kitchen operation is pending. **Verification:** retained 89 appliance action report and integrated later kitchen tests. The appliance runtime, food art and model polish packages were integrated. See [appliances](src/desktop/game/appliances.rs).

### 90 — Stock preparation and flavor sources

Added physical preparation state, parked lids, board occupancy, available storage slots and flavor additions with source access, origin and pose. A detachable lid no longer implies a second available ingredient. **Verification:** source comparison and later 100 stock/minibar tests; no independently measured 90 GPU result. The Stock Prep work package was the companion candidate. See [stock](src/desktop/game/fridge_stock.rs), [beverages](src/desktop/game/beverages.rs).

### 91 — Cooking flow and coffee timing

Introduced the cooking-flow module to encode staged cooking actions and coffee duration. The goal was repeatable physical preparation rather than a disconnected progress indicator. **Verification:** retained source and build; the later native cooking and 100 recipe audit check the integrated behavior. Cook Flow was a separate source package, not another public build. See [cooking flow](src/desktop/game/cookflow91.rs), [galley](src/desktop/game/galley.rs).

### 92 — Bar-flow specialist patch

The surviving Bar Flow work package contains a source transform, an artwork fragment and a verifier for beverage flavor selection and rendering. It extends source-based ice/citrus/mix behavior. **Disposition:** specialist source experiment; no standalone 92 executable or isolated full snapshot was established. The numeric comparison from 91 to 93 and later integrated bar tests document the resulting functionality, not a separate release. See [beverages](src/desktop/game/beverages.rs).

### 93 — Kitchen effect settings

Introduced the dedicated kitchen effects path and state-driven sink/rack helpers. Off, Steam and Full preserve the cooking timer while controlling rendered effects. **Verification:** source and the subsequent integrated 100 checklist confirm the modes; the later sink specialist patch provides geometry evidence for the washing motion. Kitchen Settings was the separate work package. See [effects](src/desktop/game/kitchen_fx.rs), [profile](src/profile.rs).

### 94 — Culling specialist patch

Culling was isolated as a source transform rather than a standalone runnable release. The final kitchen phase recorded an inactive/hidden geometry reduction of 29,921 triangles in the tested pasta state, with only a small GPU effect. **Disposition:** source experiment, incorporated only to the extent the later integrated renderer and tests demonstrate; no 94 executable or independent measurement was recovered. See [renderer](src/desktop/game/render.rs).

### 95 — Free landing and recipe expansion

Added free placement, including source-derived permitted drink/dish surfaces, a landing origin, footprint checks and a revised recipe artwork asset. The distinction between an occupied surface and an available destination was retained. **Verification:** historical integrated placement-action report; no independent universal rigid-body claim. Placement and Recipe Expansion were specialist packages. See [free placement](src/desktop/game/free_placement.rs), [dinner](src/desktop/game/dinner.rs).

### 96 — Optional washing and stable cutting

A sink-preparation patch changed the old all-at-once wash into one visible plate per 1.24-second rinse, with separate produce rinse and an empty sink rinse. The knife now lifts and traverses, descends at a fixed cut plane and releases six segmented pieces. **Verification:** standalone CPU geometry sweep with 181 poses × three stack slots and × six cutting planes; spout base 1.087 m, highest plate 1.051499 m; board 0.954 m, blade edge 0.955 m. The work package explicitly did not build or run the game. Later integrated sink reports cover native actions. See [galley](src/desktop/game/galley.rs), [preparation](src/desktop/game/prep101.rs).

### 97 — Better stock and rack details

Refined storage rack geometry/access and the stock test camera/view helpers. The retained stage includes the sink-action and placement reports from preceding integration; it is not proof of a newly recorded result for every inherited action. **Disposition:** integrated storage revision; later product redesigns changed the visible stock. Better Stock was the specialist work package. See [stock](src/desktop/game/fridge_stock.rs).

### 98 — Saved placement, boil polish and enamel

Added saved landing restoration for placed source drinks, appliance enamel preview and revised placement, lid, fridge-fill and boiling behavior. Visual comparison used a 20-frame day/night matrix. **Verification:** the 100 audit records 83→98 fixed-camera GPU p90 kitchen 9.631→10.583 ms, hall 7.448→7.965 ms; geometry culling helped only a particular state. Placement Persistence, Lid Park, Fridge Fill, Boil Polish, Atelier Extras and Final Audit were separate packages; not six releases. See [beverages](src/desktop/game/beverages.rs), [free placement](src/desktop/game/free_placement.rs), [decor](src/desktop/game/decor.rs).

### 99 — Lid parking

Refined the lid's countertop destination and retained the preceding scene mesh. The 100 integration record explicitly identifies the 99 lid-parking view and the shared 98–100 GLB; this is evidence of the local pose correction rather than a new appliance model. **Verification:** historical image and native integrated kitchen checks. See [preparation](src/desktop/game/prep101.rs), [kitchen](src/desktop/game/kitchen.rs).

### 100 — Hood lamp, niche and 56-point audit

Three hood speeds and independently switched worktop lighting, physical niche shelf and two usable beverage positions. The resulting kitchen included nine drinks, ten interactive stock packages, three freezer trays, 16 recipes and effect settings.

**Verification:** the contemporary audit classified 42 requirements complete in their stated game scope, 13 partial and one blocked (live companion). Native action suite plus four day/night viewpoints and separate hood-lamp views. GPU p90 kitchen 11.163 ms and hall 8.431 ms versus 83's 9.631/7.448 ms, with RTX, 1100×710, MSAA2, AF16, 2048 shadows, VSync off. This was more costly, not a performance milestone. Hood Lamp and Niche Storage were integrated specialist packages. See [galley](src/desktop/game/galley.rs), [beverages](src/desktop/game/beverages.rs), [lighting](src/desktop/game/lighting.rs).

### 101 — Ingredient-led preparation and beverage atlas

Introduced the dedicated prep module, gin recipe and label atlas, cookbook stock counts, shortages and ingredient locations. Manual ramen preparation and quick two-portion flow required separate assertions. The relocation initially made a rear drink's ray hit a front can; the source adjusted the two anchors rather than removing the test. **Verification:** snapshot and handoff identify completed source changes, but the handoff explicitly lacked the final 101 capture set and warned that earlier images did not prove the latest executable. Later native tests identify PREP101 and GIN101 coverage. The distributed drink art is intentionally substituted; see [credits](CREDITS.md), [preparation](src/desktop/game/prep101.rs), [recipe HUD](src/desktop/game/recipe_hud.rs).

### 102 — Can construction and inspection

Expanded the energy-drink stock with separate opening geometry, an actual can inspection state and preserved old profile compatibility. Historical model comparisons and opening/neck geometry checks exist. **Verification:** the later 106 regression suite reported MONSTER102_OK; this does not claim the public texture art matches the historical private raster inserts. The package geometry and behavior are separate from artwork. See [beverages](src/desktop/game/beverages.rs), [credits](CREDITS.md).

### 103 — Expanded drink stock and empty-state progress

The source introduces package-specific geometry/selection definitions and crushing-state bits. Earlier nine drink types grew toward the fourteen-item inventory, with distinct cans and bottles rather than one generic mesh. **Verification:** retained drink result and geometry report; the more complete opening, recycling and mix coverage was recorded in 104. See [beverages](src/desktop/game/beverages.rs).

### 104 — Fourteen drink lifecycle and native LOD

Fourteen inspection/open/recycle routes; nine aluminum cans crush when empty, while plastic bottles retain their form. New cans participate in actual mix pours. **Verification:** DRINK104_OK, earlier kitchen tests and nine final-image checks. GPU p90 closed kitchen 28.570→29.703 ms and hall 21.590→22.564 ms from 103; medians improved, so the sample did not establish a uniform speedup or slowdown. Open-fridge LOD reduced 41,688 triangles; p90 25.399→24.726 ms in that test. See [beverages](src/desktop/game/beverages.rs), [renderer](src/desktop/game/render.rs).

### 105 — Door shelf arrangement, angular UV seam and liquid shape

An aluminum-can rear seam came from the discontinuity in atan-derived UV derivatives. Cyclic derivatives with textureGrad corrected it without changing the earlier five can geometries. A three-row door arrangement (five cans, four cans, five bottles) moved butter/chocolate inside and adjusted label placement. Coke/Fanta liquid geometry follows measured inner rings and a horizontal gravity plane, not a full fluid simulation. Pickup/return matches the door angle without a late orientation jump.

**Verification:** 181 door angles, no conservative drink/rail/shelf intersections (minimum tested clearance 1 mm to rail, 9 mm to shelf), native DRINK105_POSE_OK and earlier checks. Same settings GPU p90 kitchen/hall 29.703/22.564→28.280/22.249 ms from 104. Door Audit and Label Audit were specialist records; nocturnal shelf lighting and the PET bottom optical approximation were finalized in the candidate. See [beverages](src/desktop/game/beverages.rs), [fragment shader](src/desktop/game/room.frag).

### 106 — Bottle neck contact and transparent optics

Rebuilt five neck/cap assemblies, replacing a 6.2 mm accidental gap with a 0.15 mm clearance. The Fanta PET interior follows a genuine five-lobed base; one source reported 40,500 wall samples, minimum 1.377 mm and 13,500 liquid gap samples, minimum 0.420 mm. Local Snell-ray and Beer-Lambert-style absorption approximations improve the level, meniscus and empty-state appearance without refracting the actual background image. Nine cans retain their geometry and 105's label arrangement.

**Verification:** 181 door positions, native DRINK104/105, GIN101 and MONSTER102 checks, full/partial/empty and day/night views. Matched GPU p90 kitchen 28.280→28.784 ms, hall 22.249→21.996 ms; close door 16.651→16.918 ms. No blanket performance claim. The later 127 liquid work revisited a distinct high-tilt problem. See [beverages](src/desktop/game/beverages.rs), [fragment shader](src/desktop/game/room.frag).

### 107 — Cold-food stock and adaptive reticle

Added 22 decorative refrigerator groups, 12 freezer packages/containers and ten interactive food items with closed/open/empty states. Twenty-four original packaging graphics and three licensed diffuse scans occupy a separate atlas; the 14 drink models and prior drink atlas remained unchanged in that historical build. Adapted Poly Haven lemon, apple and lime and Grab3D tomato geometry; the food atlas documentation distinguishes original procedural prints and imported scans. Added a hollow white reticle filling in 105 ms only when an action is valid.

**Verification:** 159 of 163 meshes unchanged; 17,516 added triangles (+0.68%). Native stock cycles, 181 door and 37 drawer positions, 17 recipe entries and reticle sample (unavailable center equals hidden, available center white). GPU p90 open fridge 27.565→27.702 ms in a comparable run; different-run kitchen/hall measurements are not causal. The local work copy was not a separate release. See [stock](src/desktop/game/fridge_stock.rs), [wheel](src/desktop/game/wheel.rs), [credits](CREDITS.md).

## Contextual interaction and physical food (108–128)

### 108 — World-anchored actions

Replace the large menu for simple actions with a compact projected prompt anchored beside the actual object or grip, independent reticle and optional objective. Alt+E retains advanced actions; Shift+E curtain control. Kettle, tea package, coffee cup, drawers, oven tray, toppings, freezer glass, 60 mL pour and return actions operate on real props. No body/forearms were added. Profile flags for reticle and incidental hints are independent.

**Verification:** COOKING108_OK, BAR108_OK and INTERACTION108_OK (projection/occlusion) plus earlier suites. Near-final 107→108 p90 GPU kitchen 14.197→14.341 ms, hall 10.962→11.058 ms; only 565 added triangles and median 20 opaque draws. Last grip/goal change was not included in that timing. The work-copy settings patch and integration differ; use the final source. See [tea](src/desktop/game/tea108.rs), [cooking](src/desktop/game/cooking108.rs), [wheel](src/desktop/game/wheel.rs).

### 109 — Deliberate pull, two-hand contact and placement

Added drag on real handles for doors, seven drawers, bedroom sash and curtain grips; travel/collision, reversible release, optional subtle camera assist. Two contacts coordinate the kettle/lever, kettle/teapot and knife/sink where applicable; a candidate placement is revalidated and keeps the item in hand if blocked. Seated guests accept supported food, opened nonempty drinks and mugs without inventing autonomous eating.

**Verification:** DRAG109_OK, PLACEMENT109_CONTACT_OK, COOK109_OK, GUEST109_OK both seats, earlier actions; sampled hand-held kettle, pouring, rinsing and placement. No compatible live guest in visual test. Same-session 108→109 p90 kitchen 27.106→27.239 ms, hall 21.297→21.414 ms; triangles/draw counts unchanged, only 115 UV marker floats adjusted. Separate guest fixture and work patch fed this build. See [drag](src/desktop/game/drag109.rs), [placement](src/desktop/game/placement.rs), [guest](src/desktop/game/guest.rs).

### 110 — Cookbook and specialized HUD design

Introduced the panel design subsystem, revised world-frame/key tiles and objective fade, retained specialized remote behavior as a review target. The cookbook became a readable spread with section navigation, artwork, favorites, portions and manual/quick paths instead of a constant recipe badge. **Verification:** source and design notes; the 111 handoff confirms the new book but identifies regressions in original specialized controls. The Recipe110 work package is not a distinct installed version. See [recipe HUD](src/desktop/game/recipe_hud.rs), [wheel](src/desktop/game/wheel.rs).

### 111 — Restore old landing anchors and remote controls

The new compact UI had obscured legitimate mug/remote landing targets. Restored the original 107 world sockets, old raycast and action wheel, contour/arrow visible even without exact aiming, full RGB remote controls (colors, brightness, mouse, wheel, Shift+wheel, R) and held-item hints. **Verification:** the handoff identifies 111 as the checked and played replacement for 110; earlier coordinates remained unchanged. See [placement](src/desktop/game/placement.rs), [wheel](src/desktop/game/wheel.rs).

### 112 — Physical blender loading and produce identity

Added active produce data, stock alternatives, ice requirement, manual blender steps, source pour/volume and ingredient-location guidance. A pending load must respect the actual package and not silently replace it. **Verification:** retained executable and source; later 115/120/123 flow tests establish the evolved workflow. No independent 112 continuous manual playthrough was recovered. See [preparation](src/desktop/game/prep101.rs), [stock](src/desktop/game/fridge_stock.rs).

### 113 — Contextual palette and objective

Revised palette, text dimensions, ribbon and blender anchor to unify the contextual prompt and objective. The next handoff reports that mint should be the default and preview behavior remained wrong. **Disposition:** previous design revised in 114; do not present the 113 preview as final. Source evidence: [wheel](src/desktop/game/wheel.rs), [profile](src/profile.rs).

### 114 — Mint default and independent preview

Settings changes set mint by default and verify theme/profile round-tripping, while preview respects independent reticle, action and objective switches. **Verification:** historical matched GPU captures for door states and settings (including hidden crosshair, action, goal and key controls); the subsequent 115 checklist still had broader recipe/motion work outstanding. The Perf Lab was a separate measurement stream. See [wheel](src/desktop/game/wheel.rs), [profile](src/profile.rs).

### 115 — Single objective, ingredient route and utensils

Introduced ranked objective state, real ingredient source paths and cancellation, portable tea transfer and associated mug checks, stirring and frying motion, preparation cancellation and route instrumentation. The objective gives the real action priority and restores the pinned recipe afterward. **Verification:** the surviving acceptance list is a plan, not all checked; the later 123/128 records cite BLEND115_GUIDE_ROUTE_OK, UTENSILS115_OK, COOKING115_MOTION_OK and COOKBOOK115_CATALOG_OK. Apartment, bedside and cooking labs were separate work packages. See [wheel](src/desktop/game/wheel.rs), [preparation](src/desktop/game/prep101.rs).

### 116 — Status feedback and utensil contact

Added contextual status bounds/notices and blocked-fridge feedback, motion during soup stirring and pan contact preservation. Sample evidence includes hall/bedside light, pan spatula, soup spoon and fridge toast states, not a complete manual session. The Rod Lab belongs to this historical component stream. **Disposition:** refined further by 118/125/126 feedback and action work. See [wheel](src/desktop/game/wheel.rs), [kitchen](src/desktop/game/kitchen.rs).

### 117 — Restore desk-lamp gestures and exact renderer path

Added explicit desk-lamp drag/release availability and its test. A subsequent workfront records the exact 117 depth-prepass/spatial visibility optimization being retained under matching shader conditions in 123. **Verification:** later control and exact shader gate evidence; do not attribute the whole-apartment FPS of a later build to 117. Review [room actions](src/desktop/game/mod.rs), [renderer](src/desktop/game/render.rs).

### 118 — Input parity across old actions

Reintroduced fixture-specific drag and curtain Shift+E handling, preparation keys, blocking hints and digital/home action matrices. The documented 34 basic checks and two narrow modes were important because the compact UI must not remove old actions. **Verification:** native input matrix includes restored lamps, windows, curtains, stove/toaster and fridge interactions; independent manual human operation across all targets still remains. See [drag](src/desktop/game/drag109.rs), [curtain control](src/desktop/game/curtain_control.rs).

### 119 — Ingredient finder, held props and physical cookbook

Added source-aware guidance with delayed offscreen indication, chosen ingredient target, e.g. handle then available fruit then blender, and explicit cancellation. Reworked the cookbook into a physical book accessible at its prop and by J. A held-object progress indicator appears near the real vessel. **Verification:** GUIDE119_RENDER_RULES_OK, COOKBOOK119 and day/night fruit guidance images; more viewport combinations remained for testing. The cookbook, UX, held HUD and kitchen guide packages were separately developed. See [guide](src/desktop/game/guide119.rs), [held props](src/desktop/game/held119.rs).

### 120 — Destination workflow and bathroom reflection

Integrated real meal/drink placement destinations, blender flow work and a separate bath-mirror renderer. Reflection uses a viewpoint-dependent scene, not a static decal; no player body was introduced. **Verification:** later workfronts identify SMOOTHIE120_FLOW_OK and exact renderer gate tests; do not assume the mirror is cheap from these correctness tests. The Kitchen Flow, Models and Placement packages contributed to this stage. See [mirror renderer](src/desktop/game/render/bath_mirror.rs), [free placement](src/desktop/game/free_placement.rs).

### 121 — Mug transfer and held-command strip

Mug transfer tracks source, remaining quantity, target, pose and progress; the held command strip makes available actions visible without overwriting the original remote controls. The pepper model work package adapted licensed geometry. **Verification:** MUG_POUR120_OK and theme/command strip checks are recorded in the later workfront; isolated all-item transfer acceptance was not established. See [drink transfer](src/desktop/game/drink.rs), [wheel](src/desktop/game/wheel.rs), [credits](CREDITS.md).

### 122 — Recipe routes, glass lip and mirror batching

Expanded snack-route verification, refined the blender lip contact and consolidated mirror batch visibility. Adapted pepper, cucumber and broccoli geometry from licensed sources. **Verification:** 14 actual snack route variants in the later suite, depth comparison records at two/four samples and 122 lip views. These do not demonstrate continuous play or every combination. Recipe Flow and Models Lab had separate records. See [snacks](src/desktop/game/snacks.rs), [mirror renderer](src/desktop/game/render/bath_mirror.rs).

### 123 — Cooking and beverage suites, appliance pane and truthful destinations

Native beverage and cooking QA modules cover pizza, soup with microwave, eggs, pancakes, three teas, espresso/latte and held package acceptance. The microwave fine perforation replaced the coarse pane grid, while the underlying glass and actions remained. Adapted three freezer pouch models and produce, with preserved runtime IDs.

**Verification:** COOK123_SUITE_OK, TEA123_NATIVE_OK, COFFEE123_NATIVE_OK, BOOK123_TRUTH_OK, DESTINATION123_OK; 14 snack variants and distinct routes, not equal-depth coverage for all 17 recipes. Alternate smoothie/mixer/toaster cleanup and live guest contact were still pending. Separate Audit, Beverage Flows, Book Fix, Cook, Fixtures, Freezer and Produce labs were component/test packages. See [microwave](src/desktop/game/microwave.rs), [preparation](src/desktop/game/prep101.rs), [recipe HUD](src/desktop/game/recipe_hud.rs).

### 124 — Placement footprints, not an independent release

The Placement Lab contains a patch against the physical surface and held-item rules, replacing generic circles with item-shaped soft fills and borders while preserving physical eligibility. FOOTPRINT124_OK and all fourteen drink-footprint checks are referenced in the final integrated workfront. **Disposition:** source/test component; standalone 124 executable or complete top-level snapshot was not established. See [placement](src/desktop/game/placement.rs), [wheel](src/desktop/game/wheel.rs).

### 125 — Alternate smoothie, mixer, toaster and stock transfer

Expanded beverage regression flows and stock/volume checks, corrected soup cookware, freezer packages and held-object destination feedback. Warning handling and source-color liquid work continued. **Verification:** FLOW125_SUITE_OK and LIQUID125_STOCK_OK, prior workfront leaves guest and remaining visual angles separate. Cookware, Flow, Packaging, Liquid and Notice labs are identifiable specialist packages. See [preparation](src/desktop/game/prep101.rs), [beverages](src/desktop/game/beverages.rs).

### 126 — Guest and source-colored pouring

Made guest acceptance and routing explicit, deduplicated fridge warnings when the local message genuinely appears, and retained upper status fallback otherwise. Stream color follows the source rather than destination. The Door Lab and high-tilt Liquid Lab examined door geometry and bottle cavities. **Verification:** GUEST126_NATIVE_OK, NOTICE125_DEDUP_OK and BAR_STREAM126_OK; guest testing uses a synthetic completed IK signal, not live avatar behavior. Matched 125/126 mean reported 115.04/114.51 FPS and p99 22.96/24.83 ms; this was not an improvement. See [guest](src/desktop/game/guest.rs), [beverages](src/desktop/game/beverages.rs).

### 127 — Horizontal liquid cuts and cabinet rails

Fixed a visible jump near 57° tilt in two transparent bottle cavities by deriving horizontal cross-sections from measured internal geometry. Multi-contour surfaces remain separate through air gaps; the opacity approximation shares the same cut plane. Twelve metal components became more readable while glass/hardware and movement tags remained. Broth IK and high-tilt, rails labs are separate evidence packages.

**Verification:** native shader/draw markers and exact comparison against measured cavity, rails and hinge views; synthetic broth readiness does not prove real avatar grip. See [liquid cross-section](src/desktop/game/liquid_cap127.rs), [stock](src/desktop/game/fridge_stock.rs).

### 128 — Ready-state integration and exact liquid work

The integration retained the old mug/remote socket behavior, clear physical landing highlights, 17 recipe entries with 14 snack-route variants, transparent hands and the mirror path. Removed redundant liquid CPU/GL calculations only along an exact-state route. **Verification:** 56 + 14,818 equality checks for surface/visible vertices, isolated CPU p90 64.8→36.9 µs, approximately 43% less computation; this is not a 43% FPS gain. Measured pour p90 approximately 11.22 ms on both builds; paired route 127/128 112.61/112.50 FPS, p99 25.76/26.85 ms. The guest-readiness component was an automated readiness check, not a shipping rig. See [liquid cut](src/desktop/game/liquid_cap127.rs), [drink](src/desktop/game/drink.rs), [guide](src/desktop/game/guide119.rs).

## Desktop capture and recovery (129–146)

### 129 — Windows desktop transition

The portal module introduces F8 transition between the desktop and the monitor in the apartment, with a distinct stored transition setting and pause/stop behavior for capture. The immediate mode is intentionally preserved. **Verification:** source and executable; desktop focus, physical flicker and multi-display behavior required subsequent tests. See [portal](src/desktop/game/portal129.rs), [screens](src/desktop/game/screens.rs).

### 130 — Camera ramp and screen-dependent lighting

Added cinematic ramp and desk pose logic, scaled viewport work and screen glow based on capture freshness. The monitor/world camera should move without changing the desk's actual interaction geometry. **Verification:** retained source/executable; 132 handoff documents testing of the evolved transition, not a separate claim for 130. See [portal](src/desktop/game/portal129.rs), [screens](src/desktop/game/screens.rs).

### 131 — DWM and physical desktop alignment

Suppressed Windows' own window animation and aligned transition viewport with the physical desktop region below the game window. The correction addresses the boundary between the captured view and the ordinary desktop rather than requiring new room geometry. **Verification:** later transition notes identify DWM suppression and aligned presentation; physical monitor flicker is distinct from software logs. See [portal](src/desktop/game/portal129.rs).

### 132 — Cursor, titlebar and capture resolution

Temporarily hides/restores the titlebar, increases capture resolution near the monitor, restores cursor position, adds separate light contribution from screen halves and optional hand/companion response. Minimized room rendering is skipped and target updates reduced to 5 Hz. **Verification:** earlier executable passed Windows-message transition tests, with size/location preserved and 1920×1080 near versus 1280×720 distant capture; final rebuilt cursor diagnostics were not equivalently revalidated at the handoff. No live character, physical multi-monitor or full minimized performance acceptance. See [capture](src/desktop/game/capture_windows.rs), [portal](src/desktop/game/portal129.rs).

### 133 — Monitor selection and bounded capture source

Introduced monitor-source enumeration, source selection and unavailable-state handling, refresh/pause and shortcut activation/release. **Verification:** retained WORKFRONT and portal state logs distinguish immediate, speed and release tests; no claim that every display configuration passed. See [capture](src/desktop/game/capture_windows.rs), [screens](src/desktop/game/screens.rs).

### 134 — Entry snapshot and live capture state

Introduced a capture-entry snapshot, seed/freeze/resume path and explicit state reports to avoid drawing a stale first frame when transitioning. **Verification:** historical live/confirmed/clean state records. These are software/capture checks, not visual verification on every physical display. See [screens](src/desktop/game/screens.rs).

### 135 — Compositor reveal

Revised reveal and cloaking around the desktop transition to reduce visible window discontinuity. Historical visual capture, compositor and entry state records exist. **Disposition:** subsequently refined or superseded through 136–142; no broad guarantee of flicker elimination. See [portal](src/desktop/game/portal129.rs).

### 136 — Fixed and legacy entrance comparison

The retained fixed/legacy entrance and fast-transition records demonstrate an A/B diagnostic stage around the compositor/portal sequence. **Verification:** source snapshot and workfront with separate fixed and legacy states, but no new all-context acceptance established here. See [portal](src/desktop/game/portal129.rs).

### 137 — Fullscreen startup trial

The retained executable and fullscreen-startup record establish a distinct fullscreen correction stage. **Verification:** startup record only; do not infer post-sleep focus or all desktop transitions from it. Later 141–142 tests addressed both windowed and fullscreen conditions. See [portal](src/desktop/game/portal129.rs).

### 138 — Desk click and remembered view

Added a desk click path and remembered camera/view state, allowing re-entry to preserve the useful monitor framing. **Verification:** source diff and executable; the 141 matrix later checked actual monitor ray behavior. See [control](src/desktop/game/control.rs).

### 139 — Restored display source selection

Reintroduced monitor-source enumeration/opening in the retained source comparison, alongside desktop source selection. This is a compatibility correction rather than new screen content. **Verification:** source and package; physical multiple-display support remains unproven in the later 142 handoff. See [capture](src/desktop/game/capture_windows.rs), [screens](src/desktop/game/screens.rs).

### 140 — Brightness, screen roles and swapping

Added persisted brightness, private/local role selection and monitor-role swapping; the portal can swap sides without merging unrelated screen controls. **Verification:** source and old-profile behavior documented by the later 141/142 matrix; physical second display not proven. See [screens](src/desktop/game/screens.rs), [profile](src/profile.rs).

### 141 — Two-monitor aiming and illumination

Added desk-rig adjustment, monitor aim UV, profile restoration and localized screen/glare calculations. **Verification:** historical desk/monitor and windowed/fullscreen F8 tests. The shader pair changed, which unexpectedly invalidated separately hash-guarded mirror, depth and finger-motion paths. Those paths were restored in 142. See [control](src/desktop/game/control.rs), [fragment shader](src/desktop/game/room.frag).

### 142 — Restore guarded renderer compatibility

Updated the recognized shader-pair gate, restoring bath mirror reflection, bedroom depth pass and finger movement after the 141 digest changed. Maintained two-monitor behavior. **Verification:** two F8 cycles each in windowed and fullscreen on RTX, four test frames matching the earlier 132 baseline. A second physical monitor was not tested. This was the explicit rollback baseline before 143–145 experiments. See [renderer](src/desktop/game/render.rs), [mirror renderer](src/desktop/game/render/bath_mirror.rs).

### 143 — Desk-menu and capture selection experiment (rejected as a base)

Added a new desk menu/hint, source selection and frame-discard behavior; modified portal transition handling. Its menu/capture changes were not accepted wholesale. **Disposition:** the owner explicitly selected 142 as the base, and 144 removed several of these APIs. Retain the prior working F8 behavior in review. Historical desk menu and unavailable/fast/fullscreen logs are experiment evidence, not a recommended release. See [control](src/desktop/game/control.rs), [screens](src/desktop/game/screens.rs).

### 144 — Microwave dish-fit and resealable-package trial (superseded)

Reworked dish-fit logic, appliance status, ingredient alternative and resealing, with revised cooker/book shading. Removed 143 desk menu and capture source APIs. **Disposition:** 144 closed, 142 restored as the selected base. Later 145 selectively reintroduced safe kitchen changes but restored the microwave bowl transform; this is not a cumulative integration of 143/144. See [microwave](src/desktop/game/microwave.rs), [stock](src/desktop/game/fridge_stock.rs).

### 145 — Reintegrate targeted kitchen corrections from 142

Added recipe thumbnails, manual/quick selection, stock filter, narrow single page, ingredient amounts and replenishment guidance. Smoothie alternatives separate freezer berries from fresh fruit, four package types reseal, appliance status and stronger placement outline preserve original mug/remote sockets. Targeted sauce/packaging/contact/reflected-light and stream/foam corrections retain the furniture and old action geometry.

**Verification:** native scene check on NVIDIA, first goal of all 17 recipes in RU/EN manual/quick, 14 snack routes through wash, separate main cooking/beverage scenarios. Two mirror views and third control exactly matched 142; TV changes limited to hint region. Walkable grid width by fridge was 1.84 m closed and 1.26 m in the tested open position. Stress day 36.6 FPS/p95 61.44 ms and night 47.1 FPS/p95 50.8 ms at 1100×710, 75%, MSAA2 and 1024 shadows; another instance was active, so not a stable gameplay or causal benchmark. Live F8 was not exercised concurrently. See [recipe HUD](src/desktop/game/recipe_hud.rs), [stock](src/desktop/game/fridge_stock.rs).

### 146 — Kitchen acceptance, captions and surface contact

Refined appliance captions, finish/wash QA, cooking surface material/contact and local water impact shading. This pass intentionally stopped adding recipes and aimed at reproducible defects. **Verification:** native tests on original 146 covered ramen stock, smoothie cancellation/repeat, paused oven, serving and washing, and no duplicated prompt. The overall 146–147 acceptance has incomplete continuous UI/route runs; no full manual kitchen acceptance. A separate phone illumination proof was explored but was not admitted to this ordinary build. See [wheel](src/desktop/game/wheel.rs), [preparation](src/desktop/game/prep101.rs), [phone bounce](src/desktop/game/phone_bounce_live146.rs).

## Phone, bed and focus (147–150)

### 147 — Continuous bed-phone trajectory

Revised the existing phone raise, turn and lower trajectory with clearance during rolling and blanket motion. Belly pose has lower support; projected glass defines input and movement disables accidental input while the accepted screen frame can remain visible. No new body, sounds, kitchen models or scene geometry.

**Verification:** 16 combinations and 2,816 simulated motion frames on RTX; sampled raise, rotate, zoom, lower and cancellation. Bed, curtain, remote and kitchen checks repeated; actual YouTube playback stalled at loading, so playback/seek/pause were not validated. Both 146 and 147 had unstable synthetic F8 focus despite transition logs. **Disposition:** separately labeled candidate, not automatically a replacement for 146. See [phone](src/desktop/game/phone.rs), [system input](src/desktop/game/openani_os/input.rs).

### 148 — Phone contact and F8 diagnostic variants

The top-level numeric snapshot is absent, but a retained final phone-contact QA executable and a separate F8-observe executable establish two distinct identified variants. The contact correction protected the glass area; the target of F8 observation was focus, not proof of physical screen flicker. The 149 report identifies its actual predecessor as the final 148 QA state, while the coarse 149 comparison points to 147. **Disposition:** test variants and predecessor evidence; do not invent a general standalone Interaction148 release. See [phone](src/desktop/game/phone.rs), [renderer](src/desktop/game/render.rs).

### 149 — Refine the existing transparent smartphone grasp

Only the smartphone hand geometry moved: staggered finger pads behind the case, support at the lower corner, thumb by the frame and tapered palm-to-wrist shape. The second refinement retained screen clearance and original translucency. Scene shaders and GLB match 147. **Verification:** PHONE148_CONTACT_SHADER_OK and PHONE149_GRASP_SHADER_OK refinement 2; 50 sampled phases on both hands with 48 visible hand states, no sampled glass or bed/blanket intersection. Twenty paired 148/149 phases exactly matched projected glass points. Four control views matched hashes, one distant remote-control pixel differed by 1/255 outside the prop. This is sampled GPU evidence, not continuous manual acceptance. See [renderer](src/desktop/game/render.rs).

### 150 — Phone hand mesh and separate case-contact audit

The retained source adds a dedicated phone-hand mesh and loader, with a prototype and an ordinary executable separately identifiable. The historical final handoff returned the player to ordinary 150; hand translucency and the existing control scheme were intentional.

**Verification:** a later cold CPU audit found an old validator wrongly included 5,688 wardrobe triangles because the door and phone shared part ID 94; the corrected handset-only geometry still showed duvet contact. In 804 dense states (both directions, both hands), 19 case intersections remained, all left-handed. A guarded shared phone+hand lift removed all 19 in the CPU fixture, but moved the phone by up to 8.26 screen pixels and was not integrated or validated on RTX. Keep this as a source-only trial, not a shipped fix. The separate phone illumination V2 test on real decoded video showed 18,144 persistent changed fabric pixels, but ABBA GPU p90 OFF 9.899/9.970 ms versus ON 16.882/16.876 ms; V2 was rejected and not installed at the 150/151 handoff. The proposed texture-height V3 was not implemented at that stopping point. See [phone hand](src/desktop/game/phone_hand150.rs), [phone movement](src/desktop/game/phone.rs), [phone lighting](src/desktop/game/phone_bounce_live146.rs).

## Coverage and review boundary

- **77 distinct numbered historical identifiers**, every integer 74–150 inclusive. 72 have corresponding ordinary numbered stage/executable packages (including 74; the comparison helper has no 74 predecessor). Five exceptions: 92 Bar Flow, 94 Culling, 96 Sink Prep, 124 Placement Lab and 148 contact/focus diagnostics. The first four are source/test packages without an established standalone numbered executable; 148 has two identified QA binaries, not an established ordinary package.
- **Superseded/rejected or nonordinary paths** are named explicitly: 110 UI regression corrected in 111, 113 preview revised in 114, 143/144 rejected as a base, 145 selective reintegration, 147 separately labeled candidate, 148 contact/focus QA, 149 first/second grasp refinements and 150 prototype/cold case-contact/phone-light V2 and proposed V3. A stage named here establishes historical work, not a retained release or identical 596 behavior.
- No integer gaps in this interval once the specialist packages are counted. The predecessor table omits 74, 92, 94, 96, 124 and 148 as top-level numeric pairs; that absence is reported rather than filled with invented ordinary releases. Where multiple project packages share one identifier, the record distinguishes their role instead of counting directory names as separate validated builds.
- Remaining integration review: recheck real user-facing input on native windows, displayed frame time, actual desktop focus/physical flicker and multi-monitor configurations, live compatible companion geometry and the actual public-artwork package. See [README](README.md), [coverage and history](HISTORY.md) and [performance](PERFORMANCE.md). No new game was compiled or launched for this documentation pass.
