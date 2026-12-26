# Build history: furniture, lighting and first interactive apartment (02–73)

[History index](HISTORY.md) · [Apartment walkthrough](CHANGES.md) · [Engine report](PERFORMANCE.md) · [Asset credits](CREDITS.md)

The numbered entries below describe historical work, not successive releases of the public executable. The early review packages contain matched-camera images, scene validation, source patches and scenario logs; later ones also contain independent Windows executables and GPU fixtures. Their images and private logs are not part of this contribution. Linked source files refer to the submitted 596 workspace, not to a preserved checkout of each historic candidate. Where subsequent revisions changed a subsystem, the earlier work is described as historical rather than asserted to survive unchanged. The restored scene archive is discussed in the [build guide](README.md); early Blender authoring scripts and standalone assets are not separately included in this repository.

## Initial controls and display work

Before the numbered furniture packages, the change list records three independent Windows fixes: a time-of-day selector (Auto, Day, Night, with Night persisting after reload), menu input that must not repeat Escape while held, and an F10 fallback to release the menu. The title bar was made reachable when moving to the top edge, including fallback placement when a remembered window lies outside the current monitor. A black-screen investigation confirmed startup on NVIDIA and ordinary desktop use, not general compatibility with AMD/Intel or complex multi-monitor layouts. The final 596 code provides the corresponding [controls](src/desktop/game/control.rs), [desktop window surfaces](src/desktop/windows_surfaces.rs), and [scene settings](src/desktop/game/settings.rs). Historical physical-input and multi-monitor revalidation remained outstanding.

## 02–10: living-room audit and sofa construction

### 02 — Living-room audit

A pre-edit inspection localized the rear sofa/body intersections (154 face pairs per end, 13–15 mm overlap), detached throws, media unit UV degeneracy, workbench overlap and unsupported decorative contacts. The audit used 12 Blender views, 14 close in-engine views, a 14-stop collision-constrained route and 21 scene groups (479,394 triangles). glTF validation reported no errors or warnings, but did not prove furniture topology was visually sound. No experimental scene was installed; this was an investigation, not a fix. 03 began the corrections.

### 03 — Living-room geometry repair

Refined back-to-armrest joins and front seat piping, leaned the accent pillows and refitted both throws while preserving arm shape, palette and cushion layout. The media unit, ATELIER, dining set, pendant and doorway received localized corrections; other rooms and app behavior were excluded. The record reports 17 matched in-engine pairs, 12 Blender views, a 14-stop route and a clean glTF validation; seated throw animation had not passed yet. Subsequent cumulative proposals replaced this patch.

### 04 — Sofa rear edge

A dark projecting edge was visible where the back met the arm. The profile was recut to descend into the base rather than overhang the arm; only the Sofa mesh changed. Matched light/cameras and Blender contact tests found no new back-to-arm or rear rail intersection. This cumulative proposal superseded 03 and was itself revised in 05.

### 05 — Restore the author's sofa volume

Restored the original rounded upper volume while limiting the contact correction to the arm junction. Removed the decorative piping's excessive baked occlusion by restricting the local upholstery bake; preserved a narrow natural shadow and the original arm and wooden frame. Matched in-engine comparisons were recorded. Superseded by later local contact and piping work, not a new global lighting model.

### 06 — TV URL handling and empty-room fallback

Separated two independent proposals: regular YouTube URLs use an embedded player while direct media URLs follow the existing path; an empty Game Room no longer has collision/actions for an absent default avatar. The media checklist covered the normal settings gear, URL pasted from Markdown, visible playback, pause when leaving view, resumption and manual-pause preservation. This was a functional proposal distinct from the scene patch; later media and avatar work continued. Current review: [TV bridge](src/desktop/game/tv) and [screens](src/desktop/game/screens.rs). The public package does not bundle the local external player runtime.

### 07 — Local back-to-arm junction

Rebuilt an upholstery junction behind the piping, closed the lower mounting gap and smoothed the outside transition without changing the upper back, wooden frame or silhouette of the arms. Near/far and reported views used the same camera and lighting; only the sofa changed. This patch excluded the separate TV/placeholder changes. Revised in 08–10.

### 08 — Full sofa route and throw-motion check

Rounded the side again after a visible indentation, kept arm piping clear, lowered the pillows and softened the pointed throw ends. Verification expanded to 17 angles by day and 17 at night, including the reported views, plus sitting, use and return of both throws. A low-angle cushion gap and one inherited red-throw clipping frame remained; stepped sunlight edges belonged to the lighting path. The result therefore was not an all-angle or animation-perfect claim. 09 revised piping separately.

### 09 — Seat piping

Refined only the sofa mesh (including decorative cushions) over 08. The throws, other objects, materials and shaders stayed unchanged. There were 36 matched in-engine photo pairs and zero glTF errors/warnings, but no FPS measurement. The local patch and full cumulative patch were alternatives, not independent patches to apply together.

### 10 — Rear wooden supports

Connected four rear wooden uprights to the base and four frame-to-back support points, then smoothed only the lower upholstery edge. A narrow open clearance along the frame was intentionally retained rather than inserting wood throughout the cloth. Nine selected pairs from a 34-pair camera record, plus clean glTF validation, supported the correction. Later upholstery iterations continued; the rest of the room and both throws did not change in this pass.

## 11–29: contact geometry, textiles, doors and the first cumulative review

### 11 — Wardrobe closure and clothing

Added a fixed narrow wooden stop behind the closed wardrobe seam rather than shortening the door movement. The moving leaves retained 1 m travel and at least 9 mm clearance across three finishes. Added two hanging shirts and a rail, retaining folded contents. The matching closed/open pictures used exact endpoint geometry, not a live keyboard test. The wardrobe contents were subsequently revised in 20 and 41–50. Current interaction code: [wardrobe doors](src/desktop/game/wardrobe_doors.rs).

### 12 — Two-sided towels

Gave the two armrest towels real thickness, rounded edges and visible front and reverse cloth, keeping the stripes and colors. Only both towel meshes and the relevant vertex shader changed. The record includes 34 matched pairs and 23 interaction frames; a short inherited clipping event while removing a towel was not resolved. This scene and vertex shader formed a matched pair. Revised drape in 14; see the current [vertex shader](src/desktop/game/room.vert).

### 13 — Workbench tool cup

Replaced the visually solid cup with a rounded ceramic rim, inside wall and base. All seven handles contact the bottom without crossing the rim, wall or each other. Four matched engine views included the reported daytime and nighttime close-ups; only the cup was patched. The whole workbench was not redesigned. The subsequent shelf-joint fix is 24.

### 14 — Throw drape

Added transverse folds and a short turned edge, preserving thickness, stripes and color. Six matched views and glTF validation covered the two changed meshes; the standalone patch did not replace the rest of the apartment. Its joint cumulative scene was also used for 15.

### 15 — Back-gap and timber connections

Closed the see-through slot between the back and loose cushions with padded support; aligned the timber crosspiece and upright into a concealed mounting joint. Eight matched views and a clean glTF report documented this iteration; the shared cumulative export also contained 14. The later 30–38 sofa profile series superseded the early contour.

### 16 — Local shadow receivers and indirect spill

Increased receiver density on the relief door, softened the window shadow edge, added attenuating light entering the hall through its opening and recovered texture in very bright daylight. Only the BathDoor mesh and the fragment shader changed; the other 138 meshes matched. Nine selected pairs from a 68-pair record checked day, night, panel, TV zone, floor and hall lamp states. The correction was not a global replacement for lighting or GI. See [fragment shader](src/desktop/game/room.frag) and the later lighting milestones; subsequent renderer regressions are covered in [PERFORMANCE.md](PERFORMANCE.md).

### 17 — Table bevel and kitchen contact

Rebuilt the tabletop bevel UV continuity (84 mismatches at shared bevel positions reduced to zero), cabinet/counter joins, hood edges, vessel seating, towel fold and overlapping fruit. Only Kitchen and DiningTable changed; size and chair positions were retained. Eight selected pairs from a 34-pair record and clean glTF validation supported this isolated fix. The dining location was revised in 40 and kitchen behavior expanded from 73.

### 18 — Entrance and media furniture

Aligned frame joints, reduced local picture-frame shadows, recessed the key rack mounting and separated its hooks. Repaired the TV cabinet wood grain, slats and cable recess, retaining the screen, console, controllers and controls. Ten matched pairs included the hall lamp on/off. The exact assembled scene was composed from separate Blender subsets; rerunning a combined export was not claimed to be byte-identical. Paired with the 19 shader.

### 19 — Curtain rail and lamp attachments

Added actual rail attachment, soft folds and finished cloth edges, preserving grip points and travel. Repaired pendant mounts, shades and reflectors without altering light settings. Normal curtain close/reopen was checked with the rug; seven selected views accompanied a paired mesh/vertex-shader export. The curtain deformation was subsequently revised in 59–62 and 70. Current paths: [curtain controls](src/desktop/game/curtain_control.rs) and [motion](src/desktop/game/curtain_motion.rs).

### 20 — First wardrobe content refit

Replaced two simple shirts with a zipper jacket, V-neck vest and collared shirt on individual hangers; made the shelf stacks varied and added a lined basket. WardrobeShared alone changed over 11. The modeled clearance to the door was at least 147 mm across the three finishes; in-engine actions exercised 0 → 1 → 0 m travel and four intermediate frames. Physical E/Enter keyboard presses were not imitated. Later contents were superseded by 41–50 and 151+.

### 21 — Woven rug and fringe

Kept the pattern, color, size and position; formed a thin woven base, soft binding and twisted groups of two or three loose strands instead of rigid rods. A hidden smooth support beneath three front sofa feet maintained 16 mm contact at 72 measured points; visible cloth measured up to 8.49 mm. The other 138 meshes and both shaders matched the base; glTF validation passed. The rug was revised again in 52 and 55.

### 22 — Beanbag construction

Rounded the coral and blue seat volumes and directed folds from the pressure area toward the floor, keeping silhouette and fabric. Both seats contacted the floor and passed the seated-surface check. Eighteen captured action frames per scene exercised sitting, lowering, rising and restoration; the moving frames were not identical in clock time. The eight-angle scene comparison was separate from the cumulative package. See current [rest actions](src/desktop/game/rest.rs).

### 23 — Dining chairs

Rounded exposed wooden back ends and restored continuous seat piping (33 → 0 piping intersections per chair). Height, feet, grip target and travel remained unchanged; both chairs cleared the table in four checked positions. The engine scenario checked both sitting and rising, accompanied by eight matched pairs. 40 later moved the dining group as a unit.

### 24 — Workbench shelf joint

A coplanar shelf/support joint looked detached at grazing angles. Extended the rear shelf edge 15 mm into the wooden support without altering its visible size, finish or edge radius. Only Workbench changed; 4,628 cup/tool triangles and the other 138 meshes matched. Both sides were checked under day/night lighting, and Decorate opened the menu while Escape closed without saving. The workbench was revised further in 40 and the [atelier behavior](src/desktop/game/atelier152.rs) later expanded.

### 25 — Inner back returns

Narrowed excessive side gaps and completed the inward upholstered returns, retaining a real separate-cushion seam. The face cloth, piping, legs, wood, arms and existing throw positions were preserved. Both sides and floor-level/rear/top views were compared in both lights; 23 normal seating, rise and throw actions were exercised on each version. The movement phases were similar rather than exactly synchronized. The cumulative patch incorporated 24; later 30–38 continued the shape work.

### 26 — Switch shadow halos

Localized the baked shadow receiver around two wall switches, reducing the 95th-percentile occlusion 40 mm from the frame from 11.00% to 0.68% while retaining close contact at 3 mm (14.54% → 15.70%). Only HallShell changed. Matched day/evening views and ordinary target/menu actions exercised both switches, full door travel and four floor finishes; door and floor geometry were unchanged. This was a localized baked-shadow fix, not a different lamp system.

### 27 — Refrigerator hardware shadows

Removed broad angular baked patches around photos, magnets, notes and handles by densifying only the flat door receiver. A matched night image changed the false brightness step above a photo from 43.8 to 1.1 on an 8-bit scale; the real door seam and countertop shadow remained. The candidate added 21,278 triangles (+1.25% scene) and 564 KB; FPS was not measured. The fridge and food systems later expanded substantially in the kitchen phase.

### 28 — Sliding-door pocket and threshold

Raised the studio leaf's lower edge 8.5 mm to leave 3.5 mm clearance above the brass inlay; added independent side guides and a recess behind the trim for the moving door and its handle. Only StudioDoor and DoorTrim changed. Engine open/close from both sides, an 81-pose sweep with zero collisions and checks across four floor finishes supported the result. The later entry/door passes changed trim and light again. Current trace and movement review: [door diagnostics](src/desktop/game/doortrace565.rs), [navigation](src/desktop/game/navigation.rs).

### 29 — Cumulative living-room review

Consolidated the accepted scene candidates through 28 rather than stacking each overlapping patch. The last stage changed six of 139 meshes; a 34-frame day/evening door/switch record, TV URL/settings checks and earlier matching-mesh furniture/atelier checks accompanied the final asset. The editorial checklist also records 22 object groups, not 22 newly added systems. The baseline was the intermediate room-restoration scene, not clean upstream. 30 replaced this cumulative proposal for the sofa problem.

## 30–50: sofa profile shape, renderer experiments and wardrobe refit

### 30 — Back profile prototype

Tested the back/arm clearance, self-intersection of shells and unchanged 138 other meshes against 29 from matched Blender views. This prototype replaced the prior cumulative patch; the views omit the game textures and light. Sitting and moving throws had not been rechecked. 31 revised both sides.

### 31 — Both sofa sides

Compared the top and profile of both ends against 30, with 17 retained in-engine views supplementing the geometry comparisons. External sound was disabled for this run; sitting and throw motion were not verified. This scene became the unchanged geometry baseline for the isolated shader work in 32.

### 32 — Living-room GPU investigation

Compared clean standard scene, scene 31 and a lighter shader at matched 1800×950, 40-frame fixed-camera night/day tests. With MSAA off optimized 31 measured median room draw time 7.50/8.39 ms (unoptimized 8.98/9.83); at 4× it measured 9.99/11.40 versus 11.93/13.25 ms. The shader used separable shadow weights, skipped disabled lights and invisible fabric work and omitted unnecessary curtain normals in the depth pass. Sofa/rug substitutions did not explain the entire cost. The model hash was identical to 31. Separate telemetry found lower GPU utilization in the selected route, but some daytime peaks remained; switching off MSAA changes edge quality. These are not whole-game FPS or proof of 596 performance. See [rendering](src/desktop/game/render.rs).

### 33 — Selective depth prepass and flight

Added V to toggle collision-free flight while not interacting; WASD/mouse, Space/Ctrl and Shift control movement, height and speed, with safe landing on exit. Three CPU movement/landing tests and a Windows NVIDIA toggle were recorded, but held physical keys were not automated. An opaque prepass populated depth for validated floor, walls and furniture; color order was retained and transparent/cutout surfaces excluded. It was disabled in noclip. At 1800×950 MSAA 0, daytime armrest room draw median improved 12.17 → 5.23 ms; 34 matched native day/night images were byte-identical. This result is route-specific and predates later content. Current [flight implementation](src/desktop/game/flight.rs) contains the landing logic.

### 34 — Sofa piping and flight integration

Corrected the dark crease caused by local normals/occlusion at the arm piping, improved cushion seating and retained a natural seam. Sofa triangles decreased 183,376 → 182,784; only 181 vertices received normal/shadow refinements. The absent-avatar mannequin and collision were removed while import support remained. Matched short tests with the same prepass found no consistent steady penalty; the close back view measured median 4.07 → 3.71 ms, but this was not a gameplay FPS proof. 35–38 revised the same profile.

### 35 — Back profile across the full length

Rebuilt the soft back cross-section and repositioned the upper piping, retaining cushion outlines, arm shape, 182,784 sofa triangles and the other 138 meshes. Top and end views were checked day/night. Short native room-draw medians were day 5.41 → 5.59 and night 5.17 → 5.08 ms; neither established a full-frame gain. 36 corrected the end waves.

### 36 — Coherent rounded section

Unified the back top and ends with a rounded section rather than separate wavy contours, retaining cushion and arm geometry, triangle count and textures. Both ends, top and rear passed geometry checks for new intersections. Short GPU comparisons changed only slightly (day 5.59 → 5.63 ms; night 5.08 → 5.23). 37 revised the crown.

### 37 — Soft back crown

Replaced the flat upper area with a convex crown, continuous UVs and smoothed normals. A seam-bearing intermediate candidate was explicitly rejected; the final candidate kept piping, cushions, wood and the inherited triangle count. Matched daytime median draw 5.63 → 5.55 ms (40 frames) is insufficient for a generalized speed claim. 38 refined the upholstery.

### 38 — Upholstery and piping contact

Unified top and end curves, thinned piping and seated it within cloth; removed its excessive baked shadow while preserving the actual seam. No new intersections were found on the closed crown; both ends and a rear grazing view were inspected. Same triangle count, textures and settings as 37. Short daytime GPU p95 7.05 → 5.92 ms; median 5.55 → 5.60 ms. Subsequent room work retained this sofa variant at 39.

### 39 — Doorway-aware illumination

Limited neighboring room light to actual open doorways, retained independent light circuits, and softened the baked halos near switches and workbench samples without altering the geometry. The old depth prepass stayed in use. A native logic scenario exercised 256 states by day and 256 by night. Short room GPU times were comparable to 38; reduced shadow-arithmetic candidates gave no repeatable improvement and were rejected. This is not a statement that later 596 door light or shadow cost is solved. Current review: [lighting](src/desktop/game/lighting.rs) and [shadow cache](src/desktop/game/render/shadows.rs).

### 40 — Dining arrangement and atelier samples

Moved dining table, chairs and items 17.5 cm inward and 4.5 cm away from cabinet fronts, moving collision, sitting, cup, remote, phone anchors and contact shading together. Replaced identical sample cups with an open paint pot, lid, closed samples and swatches. Nineteen in-engine checks covered handles, curtains, TV, atelier, both seats and walking to the fridge/counter. Geometry added 1,752 triangles; one 40-frame daytime room comparison was 5.73 → 5.56 ms. Check [dining logic](src/desktop/game/dining.rs) and [furniture](src/desktop/game/furniture.rs) after later integration.

### 41 — Wardrobe filling

Added distinct garments, scarf, 11 folded items, canvas shoes and retained basket, without introducing materials, textures or lights. Only WardrobeShared changed (36,204 → 42,362 triangles); glTF validation was clean, moving-leaf clearance ≥147 mm, normal handle and full travel exercised. Two reversed short GPU runs did not identify a stable performance difference. 42 investigated adapting ready library meshes instead of continuing only handcrafted garments.

### 42 — CC0 donor-library investigation

The retained donor staging evidence identifies five CC0 clothes sources and a lean conversion that decimated dense surfaces by material, removed stand/rack parts, mapped semantic colors to the existing palette and seated custom hooks on the established rail. The denim and hoodie silhouette checks at five angles had minimum intersection-over-union above 0.9995; sampled surface separation maxima were 1.22 and 0.86 mm respectively. Folded clothes were also adapted from CC0 assets, preserving provenance and not importing external textures or logos; see [credits](CREDITS.md). This recovered milestone is a staged asset investigation, not an independently verified playable 42 release. The 43 notes contain the 42 patch and the wardrobe proof; 44 cites 42 as its test baseline.

### 43 — Shoe shelving and wardrobe illumination

The retained source patch adds base folded layers and a removable open-sided shoe insert with two flat shelves and new original left/right shoe geometry; the room scene proof isolates WardrobeShared (49,173 → 64,747 triangles), preserves all materials and the other 138 meshes and reports 141.11 mm minimum moving-leaf clearance. A separate receiver correction changes only inner visibility attributes across the three wardrobe finishes. The normal target/travel log covers both door handles and the full open/close route. These are historical geometry and receiver proofs; not a verified general performance improvement. Continued in 44.

### 44 — Pull-out accessory tray

Fitted five adapted hanging garments and folded pieces, original footwear and scarf, plus glasses, watch and belt on a tray. The tray traveled 213 mm near the end of door opening; the wardrobe illumination went out when closed; handle gloss was reduced. Tests found at least 32.5 mm to the moving leaf, 63.5 mm lateral clearance to the stationary leaf, and clean glTF validation. Compared with 42, native open-wardrobe draw medians changed day 4.46 → 4.58 ms and night 4.56 → 5.05 ms; not a claimed speed gain. 45 improved tray clearance.

### 45 — Tray slot, garments and hall casing

Changed clothing layer offsets and cuffs, illuminated the lower shoes from the existing light solution, made the tray cutout and hidden wooden guides; the 213 mm tray retained ≥42.5 mm clearance throughout travel. Oak casing closed the exposed gray entrance edge without changing threshold, entry door or collision. Both handles and matched entrance views checked; 856 triangles added, atlases unchanged. 46 refined smaller objects.

### 46 — Garment folds and integrated shelf lighting

Folded tee sleeves inward, refined collar/placket and jean edges/pocket, varied hanging lengths and hems, and rebuilt glasses, watch and belt details. Three under-shelf visible light strips activate with opening without a new shadow pass; door clearance remained ≥42.5 mm and the glTF report was clean. Distinguish silhouettes adapted from CC0 meshes from original accessory geometry; [credits](CREDITS.md) document provenance. 47 investigated further lighting.

### 47 — Wardrobe light and partition preview

Compared the right section at night and three finishes for lighting and partition. The retained note explicitly uses a test renderer, not an ordinary production game. The right rail with two outfits was not yet connected; no RTX time measurement was completed while 46 was running. Preview only; 48 introduced the next portable wardrobe configuration.

### 48 — Street Wardrobe

Established a portable wardrobe scene and editable Blender collection, with E controlling doors and the shoe pull-out, V for inspection flight, and fixed upper rails. The rendering program was reused from 47; the shader controls lighting/cloth and Blender edits require regeneration before appearing in game. Matched preview cameras covered all three finishes, closed seams from opposite sides, underside and shoe area. The new geometry in this milestone was authored for the project; it should not be conflated with the earlier donor adaptation. 49 revised garment intersections.

### 49 — Garment armholes and closed-door contact

Closed armholes on ten garments, refined folds and silhouettes, soles, hat, bag, basket and stacks; added soft floor light spilling from the open section and a fixed back stop behind the right leaf. Twenty game views, three finishes, both leaves and shoe extension/return were checked; glTF validation and regenerated export matched. The portable copy launched from its archive. A hidden GPU run did not collect sufficient timed samples, despite +72,860 triangles, so no FPS conclusion was recorded. 50 separated accessory control.

### 50 — Independent accessory tray and restored phone

The tray can be targeted and opened independently with E; it retracts before closing the left side or switching to the right, so thin watch/belt parts no longer remain suspended. Aligned green/sand clothing, hat, bag and shoes, and added an open box. Fixed the phone missing from the desk because both the right leaf and phone used kind 94; the shader distinguished room geometry from phone-local coordinates. Four unit tests and actual target/open/close/side-change actions passed; worst door clearance 30.5 mm. No performance test was performed. See current [wardrobe controls](src/desktop/game/wardrobe_controls155.rs), [phone](src/desktop/game/phone.rs) and [vertex shader](src/desktop/game/room.vert); later revisions refined these paths.

## 51–63: bedroom, entrance, light, curtain and interactive foundation

### 51 — Bedroom Studio

Closed the bright backdrop opening above the scenery with two polygons, fitted window seals, grip and casing; corrected rug fringe, curtain overlap, duvet edges, beanbag seams, nearby tabletop overlaps, and cable routing. The entire wardrobe was byte-identical to 50. The test record includes 256 light/door combinations, 81 positions per window leaf/door and 69 curtain positions without new intersections, plus normal interactions across furniture, drawers, windows and local screens (not external media/microphone capture). Three living-room controls matched pixel-for-pixel. The isolated bedroom opaque prepass reduced native median room draw day 5.21 → 4.65 ms, night 5.85 → 5.21 at 1850×973 MSAA 0; no full FPS claim. 52 continued the living-room rug.

### 52 — Living-room rug simplification

Reworked only HallRug with shorter fringe and woven edge, preserving the pattern and pale stripe. Reduced 64,436 to 37,048 triangles (−42.5%); all 143 other geometries, shader, texture and engine files unchanged. Three matched day and three night views plus clean glTF validation confirmed the candidate; FPS not measured. 55 later corrected the residual floor shadow.

### 53 — Shadow receiver and door-stop trial

Recovered from a staged candidate and a built executable rather than the old review-folder index. Recomputed the rug's obsolete broad floor penumbra on 37 receiver vertices, introduced fixed brush/stop geometry outside the sliding leaves' swept thickness and removed ten unsupported BedCabinet pins. The geometry audit lists four changed meshes (BedCabinet, DoorTrim, HallFloor and its finish variant), 140 unchanged, and unchanged wardrobe; total scene triangles 2,021,972 → 2,021,884. Both StudioDoor and BathDoor passed 81-position sweeps without collisions; glTF validation reported no errors/warnings. Candidate variants and comparison images survive, but ordinary player acceptance and performance are unverified. The 54 package consolidated related corrections; see its independent evidence.

### 54 — Apartment polish and room audio

Removed the ceiling band above the wardrobe by correcting a furniture-oriented bounced-light discontinuity that reached the ceiling. Fitted living-room curtain forms to the bedroom; repaired sharp duvet corners, sealed door pockets, localized rug darkness, and removed ten detached cabinet fixings. Added positional speaker attenuation and low-pass filtering across closed/open doors while keeping source audio unchanged. Verified 100 overview frames, two 81-pose door sweeps, 256 light/door states and three DSP tests; physical speaker listening not checked. 137/144 meshes matched 52. Current [room audio](src/desktop/game/audio.rs) is later work.

### 55 — Rug shadow strips and own-wall occlusion

An A/B bypass of baked shading isolated a broad strip beneath rug fringe. Replaced it with a thin contact shadow, kept true sun/furniture shadows, aligned bedroom rug binding and restored wall-relative occlusion for entrance/bathroom. The bedroom rug's center matched across 56,100 pixels; control floor stayed unchanged while the affected region gained roughly 20/23 of 255 brightness by day/night. Inspected 104 panoramic images. The recessed-entry niche was still a proposal here, implemented in 56.

### 56 — Entry recess, trim and rug clarity

Cut a 675 × 966 mm opening with a floor 9.7 mm below tile; the mat pile sat about 1 mm below the tile. Aligned baseboards, door trim and upper wood profile, and refined the bedroom rug's original decorative pattern through improved close-range filtering rather than new art. A 221-ray test verified the mat recess; both sliding doors cleared baseboards in 81 positions. The 57 revision lowered the whole vestibule.

### 57 — Recessed entry floor

Lowered vestibule tile and mat by 11 cm relative to parquet, creating a wood step; movement, crouch, landing and flight exit use the new level. Play-route eyes measured 1.47 m on tile and 1.58 m on parquet. Rebuilt continuous baseboard and ceiling trim profiles and entrance architrave; both door sweeps passed. Current [entry floor logic](src/desktop/game/entry_level.rs), [walking](src/desktop/game/walk.rs) and [flight landing](src/desktop/game/flight.rs).

### 58 — Entrance materials and overlapping plaster

Removed 306 redundant overlapping plaster triangles, made a continuous U-shaped casing mesh and restored original grain UVs. Adjusted the light falloff through the opening for both hall-lamp states, preserving true contact darkness. An 85-ray facade test, 141/144 unchanged meshes and clean validation supported the candidate; the recessed floor, interaction and spatial-audio work remained. 59 extended the light audit.

### 59 — Room AO, fabric, rail and utensils

Localized long wall/ceiling AO bands and incorrect vertical strips above openings, and adjusted specific samples at tile/light edges, stove, fridge and artwork. Refitted both curtains, preserved attachment points and color, and reconstructed the original 627² bedroom rug artwork as a 1254² separate texture with its own anisotropic sampler. Repaired wardrobe hooks and kitchen utensils; removed four window guide blockers. Ten geometric curtain states had zero intersections and 0 mm mounting deviation. Native checks confirmed both window directions, but the open curtain shape still needed revision and grazing-angle ripple remained. Phone, independent styles and real audio were not fully retested. 60–62 dealt with the curtain shape and motion.

### 60 — Curtain inertia

Preserved the closed shape from 59 (matching image outside the reticle) while changing open folds and leveling the lower edge with ≥26.5 mm clearance. The bottom lags the moving rings according to travel direction and damps to rest; this is procedural inertia, not full cloth simulation. The 17 × 3 geometry states found no checked collisions; both game commands reached endpoints and zero residual motion. 61 removed the expanding S shape. See [curtain motion](src/desktop/game/curtain_motion.rs).

### 61 — Straight fall at rest

Removed the outward lower flare and S profile of the fully open living-room panels: each fold's X/Z coordinates remain constant over its height and the lower edge sits 33 mm above the floor. Fold depth and inertia remain; closed images match 60 outside the reticle. Fifty-four geometry states (18 × 3) passed; the EXE was byte-identical to 60. 62 restored gathering at the header.

### 62 — Gathered heading and rug material

Gathers fabric forward and backward under rings while leaving the lower curtain vertical at rest; preserves closed geometry and inertia. Fifty-four geometry tests again found no checked intersections; two native actions recorded 53.28 mm lag and zero residual displacement. The bedroom rug kept pattern, palette and borders while losing excess baked grain. Twelve final engine views were captured. 63 expanded bed and phone actions.

### 63 — Bed, phone, atelier and wardrobe

Corrected body support and duvet reach, protected the visible phone hand, made sleep advance time smoothly, and retained only the hidden under-blanket transparent avatar regions. Fixed Windows Electron pipe reading using inherited fd 0 and EOF, keeping security restrictions; streaming recorded 967 frames and media time 2.16 → 27.18 s with actual phone-screen pixels, not audible playback. Corrected screen mouse coordinates and added mute. The atelier exercised 41 geometry groups, 492 material selections and 144 wall/floor combinations, including apply/cancel and profile reload. Wardrobe actions included leaf, rail and basket; English/Russian wheel checked. Manual full UI clicking, physical speakers and clothing realism remained unverified. Current review: [rest](src/desktop/game/rest.rs), [phone](src/desktop/game/phone.rs), [atelier](src/desktop/game/atelier152.rs), [wardrobe](src/desktop/game/wardrobe_controls155.rs).

## 64–73: display settings, renderer measurement and gameplay expansion

### 64 — Lighting and display options

Separated direct sun from diffuse sky so pre-sunrise/post-sunset illumination does not cast direct sun shadows; added morning and sunset choices, reduced distant haze and improved sloped PCF depth estimation without extra 3 × 3 samples. Added configurable center reticle and persistent MSAA settings (0/2/4; default 2). Native GL confirmed actual sample counts and 24 final images across four rooms and times; bed, phone, wardrobe and 41/492/144 atelier cases passed. FPS was not measured; 4× MSAA is more expensive. This historical lighting mode was further revised by 65–73.

### 65 — MSAA interpolation artifacts and graphics controls

White edge artifacts were traced to interpolated values outside triangle coverage. The historical 64 → 65 shader diff changed vertex outputs to `centroid out vec3 localPoint;`, `centroid out vec3 world, tint, N;`, `centroid out vec2 uv;` and `centroid out vec2 visibility;`; corresponding fragment inputs became centroid-qualified for world/tint/normal, UV/visibility and localPoint. The historical 4× baseline had 10/180/16 anomalous pixels in three regions; 65 measured 0/0/0 at 0/2/4× and 4× AF16, with two 0× control images exactly equal to 64. This qualifier change is evidence from the historical diff, not a claim that the later rewritten 596 shaders use identical declarations. The current [vertex](src/desktop/game/room.vert) and [fragment](src/desktop/game/room.frag) paths need fresh edge checks.

Exposed actual texture sizes (25/50/100% of originals), AF controls, shadow map sizes 1024/2048/4096 and VSync; the driver confirmed the selected GL settings. Internal scaling remained unimplemented until 66. The shader-hash guard was updated for the bedroom prepass. Limited camera validation does not exclude all MSAA artifacts.

### 66 — Scaled framebuffer and smooth shadow updates

Introduced 50–150% internal scaling with correctly sized multisample framebuffer and native-resolution UI; 100% uses the old path. Native GL checked four scaled framebuffer sizes, and two 100% images matched 65. A 66 ms shadow timer had left stale chair caster data in 48/59 motion frames, up to 55.46 mm; the revised dirty cache recorded 0/51 stale frames with one concluding refresh. Included doors and dining-chair states in the shadow key, smoothed time and light transitions (0.85/0.12 s), and conservatively culled through widened doorways outside noclip/edit/portrait states. Four portal controls matched pixel-for-pixel; GPU gain was not measured. The settings and shadow path evolved later: [scaled rendering](src/desktop/game/render/scaled.rs), [shadow cache](src/desktop/game/render/shadows.rs).

### 67 — Simplified quality presets

Introduced recommended (100%, MSAA2, AF16, full textures, 2048 shadows), economical (75%, MSAA2, AF8, full textures, 1024), and maximum (125%, MSAA4, AF16, full textures, 4096) choices with manual settings still available. VSync and FPS limits were not modified; restart required for MSAA/texture size changes. Native English/Russian UI and actual framebuffer/texture/shadow/AF settings were verified. No performance or energy measurement and no geometry/shader change. See current [scene settings](src/desktop/game/settings.rs).

### 68 — Five-second GPU benchmark

Added a nonblocking OpenGL elapsed-time query with CPU submission, frame interval, median/p90, triangle and draw counters. In the 1100×710 static living-room control with VSync off, GPU p90 was 7.55/10.44/16.48 ms across the three presets. Cached uniform locations, narrowed isolated chair-shadow invalidation to its room (675 → 593 refreshes; p90 9.526 → 8.876 ms with matched final image), and skipped hidden bedroom monitor pixel uploads (synthetic route 2,438 visible uploads, zero living-room uploads; no user's desktop capture). A living room floor/shell prepass was only experimental here. These are separate controlled measurements, not full gameplay FPS or watts. Current [performance instrumentation](src/desktop/game/render/perf.rs).

### 69 — Measured opaque depth prepass

Enabled the proven floor/shell prepass only with the matching shader guard. GPU p90 improved from 10.30 → 9.91 ms in living-room control (final 9.89), 10.18 → 9.65 in kitchen (final 9.53), and 8.99 → 8.55 at door (final 8.46). Five final images matched 68 bit-for-bit; the interaction, profile and 150%/MSAA4 artifact checks passed, without a user-imported VRM. A spatial-chunk experiment reduced triangles but worsened GPU time and was rejected. Later rendering changed substantially; this is historical evidence only.

### 70 (LOD trial) — Rejected kitchen simplification

Recorded separately in 69's engineering note, not the accepted curtain build 70. Blender reduced 165,058 kitchen triangles to 79,226; far (>5 m) GPU p90 decreased about 4%, but 7.40% and 5.17% of pixels differed at the two far viewpoints with visibly lost bevels/joints. Near views matched. The candidate was rejected and not installed; neither those triangle reductions nor performance results belong to the regular 70 or 596.

### 70 — Matching curtains and window wind

Matched the bedroom curtain pleats, cloth and gold stitch to the living-room style at the correct window size. Corrected the wind regression so an open window mainly moves the lower fabric while the top remains anchored, and the closed window rests. Synchronized hand grip with the curtain surface. Native MSAA4 tests of opening/closing, both windows and two wind phases reached six of six targets; the living-room control matched exactly. This is procedural animation, not a cloth solver. Current [controls](src/desktop/game/curtain_control.rs), [motion](src/desktop/game/curtain_motion.rs).

### 71 — Rain and atmosphere

Added a persisted rain setting (old profiles default clear), two moving external rain planes and drops/trails on actual glazing. Direct sun was reduced to 22%, diffuse light to 78% under rain; modeled geometry was unchanged. The warmed four clear-weather images matched 70 exactly at 1100×710, MSAA4, AF16 and 100% scale; one run measured p90 14.848 (70 clear), 14.856 (71 clear), 15.035 ms (71 rain). Selected room views were recorded, not all light permutations. The new weather path is reviewed in [room shaders](src/desktop/game/room.frag).

### 72 — Eye adaptation and light-state audit

Added optional persisted exposure adaptation, sampling 49 center-weighted points of the actual 3D view, not UI, with bounded gain 0.86–1.27 and highlight protection. A 1×1 RGBA32F GPU ping-pong avoided production readback; the dark-bathroom test increased gain 1.037 → 1.184 and verified scale 75%. Four disabled-adaptation views matched 71; enabled p90 increased 13.832 → 14.472 ms (+4.6%) and CPU submission 0.185 → 0.777 ms in the final test. Native scripted light actions checked 6 switches × 64 starting combinations × 4 times × 2 actions = 3,072 states without changing other circuits. This was not 3,072 physical clicks, nor full visual inspection. The effect remained optional; see [scaled render path](src/desktop/game/render/scaled.rs).

### 73 — First interactive kitchen, shower and new atelier forms

Introduced three indirect-light modes: baseline, local bounce and more detailed approximate architectural reflections. The latter were neither SSR nor ray tracing and did not reflect the dynamic avatar. The refrigerator gained usable doors, shelf contents, ray-selected items and tray; the first soup recipe supported preparation, hob heating/steam, pause/resume, automatic stop and serving, while preserving tea/coffee. A separate overhead shower switch activated 70 animated streams, without a full fluid simulation or new shower-specific audio. Added two alternative shapes each for media cabinet, dining table and vanity (27 independent combinations). Fixed YouTube volume reset after initialization.

The final executable passed the 3,072 switch-state actions, 41/492/144 atelier checks, 27/27 new shape combinations, eight window/curtain actions, rest/wardrobe/computer actions and the kitchen/shower route. The closed fridge content was culled (4,252 triangles); moving-chair shadow pose matched 882 samples. Four DSP tests and video playback were verified without physical speaker listening. At 1100×710, MSAA2/AF16/100%, 72 living/kitchen p90 was 9.370/6.861 ms, 73 base 10.177/7.624, balanced 10.415/7.843 and detailed 11.282/8.872. The content and shader expansion therefore increased cost even in the base mode. No claim of overall acceleration; increased functionality motivated later kitchen and engine phases. Current [kitchen](src/desktop/game/kitchen.rs), [bath](src/desktop/game/bath.rs), [decor](src/desktop/game/decor.rs).

## Coverage and evidence limits

- All 72 integer identifiers from 02 through 73 are now described. The old index contained 70 of them; 42 and 53 were recovered from donor staging, patches, audit logs and candidate artifacts rather than inferred from arbitrary filenames.
- The separately named 70 kitchen LOD trial is an additional rejected test record, not a second accepted release with that number. The unnamed rejected seam candidate in 37 and spatial-chunk trial in 69 are noted without inventing identifiers.
- 02 is an audit with no installed candidate; 42 is a staged donor-library investigation, 47 is a preview with an unconnected rail and no GPU test, and 53 has a compiled candidate and local tests but no proven ordinary acceptance. The other 68 integer records are evidence-backed historical review packages or candidate/build records, not all separately verified executable releases. Several early packages contain cumulative scene patches rather than a new application binary. No missing integer remains in this range; no claim is made for a missing or unnumbered release outside it.
- The source archive at 596 represents the cumulative later scene, not individually preserved snapshots of every early mesh or shader. Historic matched-camera comparisons do not establish current visual or full-frame performance parity. Re-run the linked controls and the [current performance checks](PERFORMANCE.md) in the submitted workspace before an upstream integration decision.
