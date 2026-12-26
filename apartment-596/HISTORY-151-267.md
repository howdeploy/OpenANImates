# Historical builds 151–267: bedroom, storage, entry and bathroom

[History index](HISTORY.md) · [Room walkthrough](CHANGES.md) · [49-point bathroom review](BATH-247.md) · [Engine work](PERFORMANCE.md)

These records document historical development in December 2026, not independent public releases or acceptance results for 596. A candidate executable, retained scene, source-stage variant and test are different things. Links point to public 596 mechanisms for current review, not historical snapshots. Raw historical reports and screenshots remain private. See [credits](CREDITS.md) for licensed donor attribution.

## Bedroom and wardrobe: 151–162

### 151 – Wardrobe geometry and optics
B3 refitted ten hanging items, hangers, folded stacks, shoes, hamper, organizer and illumination. It preserved moving-door and clothing tags. 126 door poses, seven compatibility tests and 12 matched day/night/tray RTX frames were reported; wardrobe FPS was not measured. Earlier B2/prototypes were superseded. The separate phone-light V2 test was rejected: with real video, ABBA GPU p90 increased from 9.899/9.970 to 16.882/16.876 ms. It was not installed. See [wardrobe doors](src/desktop/game/wardrobe_doors.rs) and [phone illumination](src/desktop/game/phone_bounce_live146.rs).

### 152 – Bedroom and device acceptance
The 152 executable used the 151 scene for bed, blanket, sleep/wake, nightlight, breakfast and phone interactions. Real Windows launch and HTML video advanced 15.56 seconds and 467 frames. Separate native-handler tests covered right wardrobe door/tray, prepared breakfast transfer, bed controls, phone charging/seating/exit and URL paste; not physical Windows keyboard events. Ten graphics scenarios and 22 frames at 1100×710, 75% scale, MSAA 2, 1024 shadows, VSync off: 138.54 FPS bedroom, 107.99 left wardrobe open, 136.11 both screens updating. V3 phone-light had separate acceptance, not interchangeable with V2. No full manual route, physical Ctrl+V, speaker output or all-finger validation. See [interior](src/desktop/game/interior.rs), [phone](src/desktop/game/phone.rs).

### 153 – Clothing silhouettes and donor fit
New shoes, sneakers, bag, clipped trousers, denim and shirt replaced poor silhouettes; adapted folds, fit, materials, organizer, boxes, hat and hamper. Extra headset under PC removed; shelf headset retained. No separate item equip/grab actions. 163 of 165 meshes unchanged; WardrobeShared triangles 271,564→284,602. 126 door poses and 21 garment positions showed no intersections in tested pairs; 15 RTX launches, 38 frames. Night A/B left view GPU p90 9.41→9.39 ms; shoe tray 8.65→8.57 ms, one run per view, no demonstrated speedup. Revised in 154. See [textile shader](src/desktop/game/wardrobe153.glsl).

### 154 – Textile contacts, hamper and phone state
Four folded stacks gained recognizable collars, cuffs and fold edges. Hamper lid covered 401/401 sections with at least 4.88 mm overlap. Twelve unwanted embroidered marks removed, fabric beneath 960 affected triangles retained. Trouser clips and legs corrected; hook clearance 0.25 mm. Lower charging pad replaced ring; placed phone blacked out before app rendering but retained session and battery. Original candidate checked 34/34 LMB and 3,072 switch calls, with physical input partial. 154 Final demonstrated Windows input with actual YouTube, placing phone down and resuming the same session. Background timing had another game instance running and is not isolated FPS evidence. See [screen-off shader](src/desktop/game/phone_off154.glsl).

### 155 – Complete wardrobe replacement and controls
155 Full missed the outermost blue jacket; Complete adapted a CC0 varsity jacket with old hook, shorter hanger and tag 80. Right rail received four tops and formal trousers with two original clips. G/B and contextual E controlled garments and hamper; fridge/freezer LMB kept tray interlocks. Shift+E no longer opened obsolete curtain menu. Complete reports 126 door poses, two garment positions, ten right-side pairs without intersections, 38/38 LMB cases, matched RTX images. Intermediate physical key checks do not establish full Complete playthrough. See [wardrobe controls](src/desktop/game/wardrobe_controls155.rs).

### 156 – Two-section wardrobe review
Same geometry as Complete. Twenty-one RTX images inspected both sections, hamper, organizer and shoe tray in day/night. Flat jacket, repeated fold contours and texture/contact opportunities were proposals, not all implementations. Extra soft bag was proposed but later rejected. See [credits](CREDITS.md).

### 157 – Fit and headset trial
Improved volume of nine hanging garments, especially blue jacket and lilac hoodie; stacks and lower hamper contents refined. CC0 folded headset trial used 792 instead of 5,320 triangles, resting at y=1.230 m. Unsuccessful temporary denim layer and proposed bag competing with shelf space removed. 158 preserved this geometry: WardrobeShared 332,391→327,863 triangles, 164 other meshes unchanged, 126 door poses and 21 garment steps checked. Revised by 159–162. See [credits](CREDITS.md).

### 158 – Contact-shadow separation
Broad rectangular dark patches replaced by localized contacts beneath clothes, shoes, organizer and bag feet. Direct-light shadow resolution 1024/2048/4096 and contact strength off/soft/defined became independent. 58 matched camera/lighting combinations, 38/38 LMB scenarios. One isolated 15-stage route: 122.21→121.54 FPS, p99 14.419→14.608 ms; no universal non-regression claim. See [contact shader](src/desktop/game/render/wardrobe_contact158.glsl).

### 159 – Thirty-six-point wardrobe refit
Trouser upper depth 88→51 and 82→46 mm; both clip-contact groups retained (115 and 111 triangle pairs). Five footwear pairs adapted from licensed donors, approximately 0.14 mm sole clearance and original tray slope. Recognizable folded denim, collared shirt and separate folded layers replace rounded placeholders; denim patch retained. Bag feet contact shelf at y=0.712 m; box lid and paper fit. New headset and adapted hat still in shelf area. The acceptance separates deliberate retention from actual changes. See [credits](CREDITS.md) and [contact shadows](src/desktop/game/render/wardrobe_contact158.glsl).

### 160 – Trouser and headphone adjustments
Further upper-seat profile reduction preserved waistband, clips, UVs and material; separate verification script survives. Separate headset-fit package continued shelf work. No isolated full-room result. Subsequent revisions 161–162. See [wardrobe controls](src/desktop/game/wardrobe_controls155.rs).

### 161 – Wardrobe finishing
Hat restoration, headset placement and beige shoe soles were distinct geometry trials, addressing silhouette deformation and surface contact. The unwarped green hat was preferred; subsequent 162 adjusted placement. See [credits](CREDITS.md).

### 162 – Shelf layout
Hat shifted 242 mm left, headset about 106 mm left with roughly 10.9° yaw. Ten changed primitives and 164 unchanged meshes; contact coordinates checked. This scene remained unchanged in 163–164 grip work. See [wardrobe controls](src/desktop/game/wardrobe_controls155.rs).

## Interaction, entry and kitchen: 163–192

### 163 – Truthful drag arrows
Arrow appears only for real directional LMB motion using same handle visibility, range and free travel as action; no false arrows on discrete switches. 38/38 press/move/release and 63 negatives; blocked doorway, drawer collision, freezer tray interlock and lamp axes checked. 162 GLB and shaders unchanged. See [interior](src/desktop/game/interior.rs).

### 164 – Physical handles across the apartment
Five kitchen hinged fronts, three freezer trays, microwave/oven doors, wardrobe doors/trays, garments and hamper received directional grips. Loaded microwave pauses without losing timer; hot oven and serving remain discrete. 32/32 new and 38/38 existing cases ran through regular game ticks with 54 negatives. Scene unchanged. See [kitchen grips](src/desktop/game/grip164_kitchen.rs), [wardrobe grips](src/desktop/game/grip164_wardrobe.rs).

### 165 – Reliable-grip candidate
Separate grip patch, link script and build receipt established a runtime reliability candidate. It does not establish universal input acceptance. See [interior](src/desktop/game/interior.rs).

### 166 – Entry finish
Door, mat, rack and trim distinct geometry branches; verified rack, mat and door lock-AO support/contact. Combined candidate had hashes and images. 168 later restored original hook geometry. See [walkthrough](CHANGES.md).

### 167 – Interaction wheel
Separate home and kitchen wheel drawing and enumerations for stock/action entries; retained discrete actions. Live exhaustive input unestablished. See [home](src/desktop/game/wheel167_home.rs), [kitchen](src/desktop/game/wheel167_kitchen.rs).

### 168 – Restore original entry door
Documented rollback from 167: Entrance, EntryShell and HallRockers changed, 162 meshes untouched; original hook primitive hashes identical. See [walkthrough](CHANGES.md).

### 169 – Threshold and adjacent details
Entry height/trim changed with constant triangle count and 164 other meshes unchanged. Separate beanbag, cup and monitor-wheel audit work does not establish additional independent releases. See [wheel](src/desktop/game/wheel.rs).

### 170 – Book and kitchen glass
Cookbook bake and integrated BookAndGlass candidate addressed reading/materials, also a lighting baseline. Book revised in 173 and 252; no per-page acceptance. See [kitchen](src/desktop/game/kitchen.rs).

### 171 – Freezer grip
Freezer grip candidate and release hashes. Later audits found visually apparent handle could resolve to neighboring drawer, so not a permanent acceptance. See [grips](src/desktop/game/grip164_kitchen.rs).

### 172 – Lighting audit
Bedroom plane geometry, ceiling/wall and tone-cut shader branches, combined candidate and comparison images. QA distinguished six room-light scenarios, isolated switch bits, movement and transitions. Static frames cannot establish motion flicker absence. See [fragment shader](src/desktop/game/room.frag), [renderer](src/desktop/game/render.rs).

### 173 – Cookbook editorial layout
New bake/screenshot/executable receipt documents editorial hierarchy pass. 252 revisited narrow pages and overlap. See [kitchen](src/desktop/game/kitchen.rs).

### 174 – Bedroom restore
Separate restoration package and build log after lighting/book changes; exact per-action delta not independently reconstructed. See [interior](src/desktop/game/interior.rs).

### 175 – Radial menu fit
Wheel layout and QA addressed labels, sizing and oven wheel with candidate build and oven image. No complete window-size/localization acceptance. See [labels](src/desktop/game/wheel175_labels.rs).

### 176 – Kitchen cleanup and contacts
Kitchen triangles 142,811→106,785; KitchenMeal 61,822→61,900; FridgeContents unchanged; 162 other meshes untouched. Separate branches for upper cabinets, counter, cold stock, pizza, range, utility. Hob AO independently sampled against the physical footprint; local receiver retained direct shadow atlas. Mesh reduction alone does not prove FPS gain. See [contact shader](src/desktop/game/render/kitchen_contacts176.glsl).

### 177 – Entry trim UVs
Only EntryShell oak UV accessor changed: reveal coverage ~23.50→147.40 texels per side, no geometry change. Matched kitchen/entry review image. See [walkthrough](CHANGES.md).

### 178 – Cold storage and drinks
Refrigerator lighting/products with validated geometry reports and food/freezer runtime logs. Appearance/storage, not new recipes. Public drink artwork uses substitutions documented in [credits](CREDITS.md). See [cold effects](src/desktop/game/kitchen_cold88.rs).

### 179 – Media corner
Geometry, grille, trim and before/after gallery refined existing cabinet/speakers/console. 187–190 revisited these objects. See [walkthrough](CHANGES.md).

### 180 – Small hardware and laces
Combined geometry changed EntryShell, HallShell, WallPlate, WardrobeShoe47 and Workbench. Separate bow, lace, cup, frame, switch and threshold contact reports. No wardrobe mechanism change. See [walkthrough](CHANGES.md).

### 181 – Entry jacket and LMB
Entry jacket fit and drink-marker targeting separate geometric fit/ray checks; physical input change isolated in separate script. Not a hand redesign. See [interior](src/desktop/game/interior.rs).

### 182 – Tower and countertop
Counter/tower placement and shadow work, slot/contact reports and day/night views; preserved existing tower geometry and inspected vents. Later mini-bar test needed updated aiming position after this placement change, not a model move. See [kitchen](src/desktop/game/kitchen.rs).

### 183 – Ceiling shadow correction
Ceiling183 build and prior renderer snapshot identify dedicated ceiling pass with RGB control. No separate geometry or full-room performance result. See [renderer](src/desktop/game/render.rs).

### 184 – Dining passage layout
Layout184 package preserves prior dining-aisle test and matched baseline/final amber/night images; separate live QA. No all-room collision acceptance. See [interior](src/desktop/game/interior.rs).

### 185 – Hood and entry light
Hood185 build, separate hood script, EntryShell geometry record and distinct hood/entry-light frames. Geometry and shader effects should not be conflated. See [heat effects](src/desktop/game/kitchen_heat88.rs).

### 186 – Refrigerator light spill
Dedicated FridgeSpill186 executable and on/off matched captures isolate visible spill, not generic FPS. See [cold effects](src/desktop/game/kitchen_cold88.rs).

### 187 – Media edges and laces
Console, three MediaUnit variants and WardrobeShoe47 changed, 160 meshes unchanged. Existing positions/normals adjusted with UVs and bindings retained; localized bevel geometry. Media/shoe images. Revised in 188.

### 188 – Media and footwear corrections
Same five changed meshes in a distinct geometry package with matched images. Actual adapted laces retained dark blue on high red shoes and coral on low green shoes. No new input. See [credits](CREDITS.md).

### 189 – Entry door and jacket
Door189Draft and EntryDoor189 are distinct candidates. EntryShell geometry and on/off door comparison; jacket/headset scripts supporting. Draft not final.

### 190 – Cup, headset and media
Console, KitchenMeal, three media variants and WardrobeShared changed. Separate cup-before and final-detail images document small contacts, not a renderer or cooking change.

### 191 – Jacket follow-up
EntryShell-only correction and jacket RTX frames preceded bath expansion; preserved pre-expansion visual baseline.

### 192 – Tea and pre-expansion bathroom
Geometry192 identifies Kitchen edit through tea module; screenshots and build log. Bathroom access, drawer and light-control scripts prepared, but broad combined bath geometry belongs to 193. See [access](src/desktop/game/bath_access192.rs), [light](src/desktop/game/bathlight192.rs).

## Bathroom expansion: 193–222

### 193 – First combined bathroom geometry
Actual Detail193 build log, Geometry193 and Room193 establish this build independently of unrelated upstream commit 1936f48. Shell, floor, vanity and alternative drawers, curtain, door, basin stream and toilet changed; 157 meshes untouched. Shell record includes a 695×393×58 mm niche, 102 mm sill and 16 mm drain depth. Access/action captures separate, not full manual route. See [access](src/desktop/game/bath_access192.rs), [bath](src/desktop/game/bath.rs), [light](src/desktop/game/bathlight192.rs).

### 194 – Restored tea cakes
Kitchen-only geometry returned three teas to round pressed cakes, distinguished by thickness, diameter and packaging folds. Geometry record and later three-cake review image show appearance, not new recipes. See [credits](CREDITS.md).

### 195 – Niche correction
BathShell-only geometry fixed by niche script, separate regression capture. Preserved layout. Later wet-wall work revised same shell. See [bath rendering](src/desktop/game/render/bath_final49.rs).

### 196 – Wet wall and repeatable controls
Wet-wall record changes only BathShell, with actions, lit/night-off, shower and vanity-night comparisons. Repeated interaction audit had separate matched pixel record. See [wet state](src/desktop/game/bathair203.rs).

### 197 – Labels and vanity targeting
Reuses 196 scene hash; distinct label/vanity LMB source patches and prior source snapshot indicate runtime refinement. Independent final visual acceptance not established. See [interior](src/desktop/game/interior.rs).

### 198 – Action regression check
Same scene, distinct build log and actions. Individual behavior change not isolated; no new geometry or feature attributed.

### 199 – Bathroom wheel and soap
Same scene; wheel source patch, actions, wheel reports and soap-before record document control-focused milestone rather than visual asset package. See [wheel](src/desktop/game/wheel.rs).

### 200 – Labels and basin
Geometry changed Bath and three vanity designs; niche and vanity label reports establish local wrap/label corrections. Door and soap source checks accompanied work. See [bath](src/desktop/game/bath.rs).

### 201 – Ceiling, fabric and repeated actions
Bath and BathShell changed through ceiling and cloth modules. 56-point review cites 201 for nightlight before entry, mirror light, macro labels/seams, door/drawer/curtain collision and E/LMB input. Home/LightShot not repeated physically. See [bath lighting](src/desktop/game/bathlight192.rs).

### 202 – Shower, toilet and mirror controls
Bath, ShowerSpray and Toilet changed. Historical tests covered shower from tub behind closed curtain, visible spray/reflected water, lid/seat distinction and flush; separate mirror-off/on and seating. See [bath](src/desktop/game/bath.rs), [mirror](src/desktop/game/render/bath_mirror.rs).

### 203 – Water, air, privacy and daily actions
Mesh and runtime integrations added bridge, dry nook, hamper/liner, towel, soap pump/drop, vent and wet hook, with vanity/door changes. Three outlets, pressure, temperature, drain, hand washing, soap and drying checked. Condensation, wiping and extraction, latch and occupancy distinct state machines. See [water state](src/desktop/game/bathwater203_state.rs), [daily actions](src/desktop/game/bathdaily203.rs), [privacy](src/desktop/game/bathprivacy203.rs), [air](src/desktop/game/bathair203.rs), [bridge](src/desktop/game/bath_bridge203.rs).

### 204 – Kit, liner and bath bridge
Geometry includes two brushes, cotton lid/pad, rinse cup, towel, hamper fold and vanity variants. Added book/bridge and daily kit actions with native path and geometry checks. Real book/cup state, not decorative decals. See [book](src/desktop/game/bath_book204.rs), [kit](src/desktop/game/bathkit204.rs), [liner](src/desktop/game/bathliner204.rs), [towel](src/desktop/game/bath_towel204.rs).

### 205 – Handset, pivot mirror and impacts
Separate nozzle/hose meshes, pivot arm/head and wet hook corrections. Dedicated handset/impact harnesses and makeup-mirror geometry. 206 documents integrated reach/return. See [handset](src/desktop/game/bathhandset205.rs), [impact](src/desktop/game/bathimpact205.rs), [small mirror](src/desktop/game/bathmakeup205.rs).

### 206 – Interaction and portal integration
Same scene as 205. 56-point review records detachable handset/hose follow, cotton jar, toothbrush/cup, bridge, liner, occupied doorway/latch routing and return to book state. Separate closed/open portal dark/main comparisons; room re-entry for book, not process-restart persistence. See [privacy](src/desktop/game/bathprivacy203.rs), [book](src/desktop/game/bath_book204.rs).

### 207 – Last regression sweep
Distinct build and last-regressions test folder on unchanged geometry. Individual new behavior not established.

### 208 – Room candidate
Build log and Room208 snapshot, same recorded geometry. Exact runtime delta and independent acceptance not reconstructed.

### 209 – Foam, materials and small mirror
56-point review dates foam response to water/hands, pivot mirror, separate hooks, fixture thickness/bevels to 209. Wet/dry wall images reuse hardware scene. See [water](src/desktop/game/bathwater204.rs), [mirror](src/desktop/game/bathmakeup205.rs).

### 210 – Towel handoff trial
Live towel record for intermediate candidate after 209. Independent final behavior not established; 213 is affirmative historical companion-towel test.

### 211 – Wet tile response
Review dates wet tile reflection and mount check to 211; matched wet/dry wall frames and unchanged geometry. See [optics](src/desktop/game/render/bath_optics2.rs).

### 212 – Towel handoff trial
Separate live-towel record precedes 213. No geometry change or independent accepted outcome established.

### 213 – Companion towel delivery
56-point review reports doorway companion delivery test with test avatar; normal avatar not replaced. Isolated scenario, not complete manual play. See [towel](src/desktop/game/bath_towel204.rs).

### 214 – Towel follow-up
A subsequent live-towel test and build log indicate distinct runtime variant. Exact incremental outcome uncertain; later 223/238 revised cancellation/shelf delivery.

### 215 – Intermediate runtime candidate
Build and unchanged geometry records survive without attributable functional result.

### 216 – Drying, fabric and portal light
Review dates local wet-zone drying, light limited to doorway and dry/folded/wet textiles to 216. Separate 15/60/180 second drying checks and day/night camera sets. No whole-room FPS result. See [air](src/desktop/game/bathair203.rs), [light](src/desktop/game/bathlight192.rs).

### 217 – Spatial audio and knock
Digital audio tests covered inside echo/outside attenuation, empty/full-bath impacts and smooth ventilation. Separate live knock trial. No speaker listening; later audio routing revised. See [audio](src/desktop/game/audio.rs).

### 218 – Drawer and reserve
New scene hash with drawer/native and reserve checks. Not every material change isolated; more drawer/storage validation followed in 220–222. See [kit](src/desktop/game/bathkit204.rs).

### 219 – Shell candidate
Distinct retained Room219 and geometry hash. Later audit cites P0 shell geometry for enclosed jar and folded towel; 228 supplied paired pictures. See [credits](CREDITS.md).

### 220 – Storage, materials and cancellation
Review dates drawer dividers, distinct materials, mat/underlay, local wear, donor reference and cancellation to 220. 219 scene reused with separate drawer, reserve and material pictures. See [kit](src/desktop/game/bathkit204.rs).

### 221 – Companion wait at door
Live knock trial documents knock/wait with test avatar and privacy state. No normal avatar replacement. See [privacy](src/desktop/game/bathprivacy203.rs).

### 222 – Fifty-six-point review and effect gating
Consolidated earlier evidence; spare bottles checked, steam/water/reflection activation and exclusion tested. Separate dry/full/disabled mirror-gate comparisons, wet-material pixel audit. Not measured FPS wins or full manual acceptance. See [bath renderer](src/desktop/game/render/bath_final49.rs).

## Extended routine and consolidation: 223–250

### 223 – Cancel towel request outside threshold
Escape cancels current towel request outside; Space or focus loss does not silently cancel it. Native report distinct from physical focus. See [privacy](src/desktop/game/bathprivacy203.rs).

### 224 – Two mirrors and actual water audio
Both mirrors reflect with at most one reflection render pass per frame. Drain audio tied to actual drainage even during filling; nozzle/impact sources followed moving handset. Digital tests, later routing changed. See [mirror](src/desktop/game/render/bath_mirror.rs), [audio](src/desktop/game/audio.rs).

### 225 – Warmer and laundry integration
Native integration and warmer records on same geometry. Towel/warmer carried forward to 226/229; no distinct full 225 acceptance. See [warmer](src/desktop/game/bath_warmer222.rs), [towel](src/desktop/game/bath_towel204.rs).

### 226 – Optics, quiet mode and warmer
Hard stripe/highlight imprint removed without losing soft specular response. Free textile edge moved up to 3.1 mm; only towel on warmer affected. Quiet mode changed sound, not water/ventilation. Old/no-brush/no-direct optics control variants; no full-game timing. See [optics](src/desktop/game/render/bath_optics2.rs), [comfort](src/desktop/game/bathcomfort2.rs).

### 227 – Intermediate candidate
Build and unchanged scene records; exact functional changes and independent acceptance unknown.

### 228 – Lower and upper shelf geometry
New scene hash and lower/upper captures document enclosed jar (body, lid, base) and recognizable folded towel side profile. Licensed adapted donor geometry, not wholesale replacement. See [credits](CREDITS.md).

### 229 – Layout, overflow and item cycle
Three zones clearer (washing, shower, dry shelf); reduced countertop clutter, physical-depth niche, small mirror mount touches wall and distinguishable towels. Open-drawer reach checked but still longer. Overflow drains excess during inflow. Material-specific water effects, cloth intersection/energy gate, single towel use–hook–hamper–retrieval separate reports. See [service](src/desktop/game/bathservice229.rs), [impacts](src/desktop/game/bathimpact205.rs).

### 230 – Drain slope and audio trial
Geometry record establishes floor slope later measured at 6.2 mm near grate. Restricted visual wet trail, not room-wide fluid simulation. Separate live audio trial before 232. See [water](src/desktop/game/bathwater_final49.rs).

### 231 – Combined layout candidate
Distinct scene hash, Room231 and native integration record survive; exact new features and separate full acceptance not isolated.

### 232 – Smooth doorway audio and service
Continuous doorway test recorded 64 intermediate reflected audio levels without threshold step. Service/temperature controls native; not physical listening, later audio revised. See [service](src/desktop/game/bathservice229.rs).

### 233 – Shared Room233 and route verification
New scene hash became common asset base. Day/night native corridor routes, four points each, show mirror transitions; morning/evening textiles preserve default. Liner edge distinguished from walls. Scripted runs, not manual player route. See [route QA](src/desktop/game/bath_walk2.rs), [liner](src/desktop/game/bathliner204.rs).

### 234 – Optional glass, service and state
Glass choice persists; curtain remains default. Real glass occludes pointer only within bounds. Tank/temperature and service hatch native checks, two available cotton disks with third absent, brushes/paste/cup separate. Target and actual water temperature distinct. Matched wet/dry glass. See [screen](src/desktop/game/bathscreen2.rs), [comfort](src/desktop/game/bathcomfort2.rs), [kit](src/desktop/game/bathkit204.rs).

### 235 – Mirror budget and handset
Matched RTX p90 large-mirror pass 2.80→1.25 ms (72 samples per arm, ~55%). Not total FPS. Windows audio engine recorded 4,117 blocks without drops during route/handset scenario with speaker output disabled. Drain trail, occupied bridge, blocked towel and conflicting actions checked. See [optics](src/desktop/game/render/bath_optics2.rs), [handset](src/desktop/game/bathhandset205.rs).

### 236 – Towel shelf variant
Distinct build and towel-shelf test on same Room233; independent result not asserted. See 237–238.

### 237 – Thirty-six-item audit and towel path
First audit includes shelf/door privacy paths. 238 cites 237 native waiting/refusal/lock/leave-towel records. Exact live companion carrying to shelf not established by 237 alone. See [privacy](src/desktop/game/bathprivacy203.rs).

### 238 – Shelf delivery and combined acceptance
Historical 36-item audit reports test avatar carrying towel to dry shelf, then real reticle selection. Consolidates earlier mirror, floor, storage, comfort, screen, service and route checks. Glass and tray regression controls. No physical speaker listening. The 36 checks are not a 596 pass. See [towel](src/desktop/game/bath_towel204.rs).

### 239 – Reaudit
Distinct candidate and reaudit folder on unchanged Room233; exact new behavior/outcome not reconstructed.

### 240 – Validation candidate
Build log, validation folder, unchanged geometry: validation step, not new scene or universal acceptance.

### 241 – Soap and final pre-49 baseline
Built candidate with unchanged Room233 and validation; preserved explicitly as base of final-49 pass. Public [soap math](src/desktop/game/bathsoap241_math.rs) survives. No physical Windows input/speaker acceptance.

### 242 – First final-49 candidate
Candidate executable, build log and merge proof establish 49-item work in progress; 247 is final intermediate package, not 242. See [historical checklist](BATH-247.md).

### 243–244 – Gaps
No attributable package, candidate executable or evidence-backed change found for either number in reviewed final-49 records. Not counted as known builds.

### 245 – Final-49 integration script
Named integration script survives as source-stage identifier, not independently verified executable/acceptance.

### 246 – Gap
No separately attributable package or executable found in final-49 records.

### 247 – Forty-nine-point intermediate candidate
Retained executable and historical checklist cover outlet shapes, ripples/vortex, lighting, wet fabric, glass/mirrors, target ownership, intermediate positions, object persistence, dispenser, native route, flush pads and drawer variants. Includes 8.5 mm pump travel, 170 mm mat/drain gap, 25/50/75% positions, isolated 30/60/120 FPS steps and 12 fill/overflow/shower/drain/exit/ventilation cycles. [Translated full checklist](BATH-247.md) preserves limits: not full manual focus or speaker tests, not 596 acceptance. See [water](src/desktop/game/bathwater_final49.rs), [QA](src/desktop/game/bath_final49_qa.rs).

### 248 – Reach compensation candidate
Separate executable and build log in access merge workspace before 249: drawer obstruction and safe reach, not selected final package. See [reach math](src/desktop/game/bathaccess248_math.rs).

### 249 – Access with extended drawers
Compensation for washing, soap and hand drying with drawers extended; historical lean cap 207 mm. Retained physical obstruction rather than global reach expansion. See [reach math](src/desktop/game/bathaccess248_math.rs).

### 250 – Quiet movement
Footsteps and turn scuffs suppressed while separate object feedback remained independent. Supersedes some prior foley work; digital audio evidence not current audible state. See [audio](src/desktop/game/audio.rs).

## Bathroom and kitchen audit: 251–267

### 251 – Bath routine, stop actions and independent state
E toggles flow at mixer/stand; Shift+E opens wheel and evening-bath option on empty tub. Autofill stops when full, enables nightlight/warmer and closes drain; cancellation retains water. Target/current temperature separate; optional remembered outlet/pressure do not restore live water. Basin washing closes automatically opened tap on completion/cancel, not manual mode. Same 15-point native E-handler suite improved 6/15→15/15; 37 reports covered both screens and related actions. One matched 14:00 RTX pair (MSAA 2): 68.34→67.39 FPS, p95 17.67→17.57 ms; no robust speedup. No full manual route, physical focus or listening. See [comfort](src/desktop/game/bathcomfort2.rs), [mixer](src/desktop/game/bath_mixer254.rs).

### 252 – Cookbook page overlap
Russian/English narrow-page, dessert, pizza, snacks and smoothie images and build log document cookbook correction/regression. Current public room tests retain a Russian duration-spacing failure, so localization perfection not established. See [kitchen](src/desktop/game/kitchen.rs), [test status](README.md).

### 253 – Hints and accessibility audit
Separate candidate includes before/day/night, key-hidden, kit, drawer, soap, wet and English evidence groups. Follow-up 76-item audit was a research plan, not all implemented. See [wheel](src/desktop/game/wheel.rs), [bath focus](src/desktop/game/bath_focus265.rs).

### 254 – Bathroom focus candidate
First candidate in 254–257 merge series, with mixer, tub, dental, basket, ventilation and toilet workspaces; WC source and geometry pack retained separately. Focus on actual fixture targets rather than broad hitbox expansion. 257 is combined acceptance, not 254. See [mixer](src/desktop/game/bath_mixer254.rs), [kit](src/desktop/game/bathkit204.rs).

### 255 – Intermediate integration candidate
Separate executable and build log in 254–257 series. No independent per-candidate acceptance or exact change allocation established.

### 256 – Intermediate integration candidate
Separate executable/build log before 257; surviving consolidated report does not identify individual changes and outcomes.

### 257 – Integrated bathroom controls
Four mixer zones, direct selection of three sources, Shift+E multi-change wheel without auto-start, shut water off before returning handset, half/full filling and stop confirmed in 42-report native matrix. Occupied tub drain warns player to stand. Two toothbrush slots, paste→brush→rinse, finite cotton pads, stable towel/liner, fan prompt, distinct toilet lid/ring/pads. Repeated flush reports refill; gap and water do not offer Sit. Full manual route, physical focus and full-room FPS not measured; footsteps and bath sounds off in historical candidate. See [mixer](src/desktop/game/bath_mixer254.rs), [kit](src/desktop/game/bathkit204.rs), [bath](src/desktop/game/bath.rs).

### 258 – Water, fabric and shell merge
Candidate executable, merge scripts and fabric/shell/water workspaces establish start of 258–263 integration. Water merge combines contact code, shaders and separately generated WC geometry/runtime with exact scene/shader hash guards. Not complete acceptance. See [water](src/desktop/game/bathwater_final49.rs), [impact](src/desktop/game/bathimpact258_math.rs).

### 259 – Follow-up merge
Candidate binary and merge259 script identify further integration. Subsequent report does not assign each feature to individual intermediate binaries, so this is merge history, not invented release feature.

### 260 – Intermediate integration candidate
Candidate executable and build log. Final 263 record not proof of exact 260 behavior or speed; [engine history](PERFORMANCE.md) covers later regression investigations.

### 261 – Intermediate integration candidate
Separate candidate binary and build log, no individually attributable acceptance.

### 262 – Intermediate integration candidate
Separate candidate executable and build log before 263; per-version service or timing outcome not isolated.

### 263 – Integrated final bathroom candidate
Direct mixer adjustment reached 1 °C steps and retained settings without automatic flow. Tub, drain/plug, bridge, mug, bottles, reading/bookmark, return and cancellation corrected. Towel, basket, brush, soap, mirror defogging, doorway/latch and return of painting hand in mirror tested; WC lid/seat and fill/flush revised. 45 native reports, four RTX bathroom images, separate mirror-touch scenario. Scene integrity passed, no ordinary user-window launch; physical LightShot focus loss, full 76-item acceptance, exact animated fingers and avatar installation not demonstrated. See [hands math](src/desktop/game/bathhands258_math.rs), [mirror](src/desktop/game/render/bath_mirror.rs), [focus](src/desktop/game/bath_focus265.rs).

### 264 – Freezer target and glass audit
Separate candidate and freezer patch/numerical proof examined real metal handle aim, bright daylight glass and kitchen workload. Later audit's matched MSAA 2× frames: near-white pixels in two changed areas 1,467→18 and 2,860→33; two night pairs unchanged. Scope drawer glass, not floor or door interiors. No whole-room FPS gain established. See [grips](src/desktop/game/grip164_kitchen.rs), [cold effects](src/desktop/game/kitchen_cold88.rs).

### 265 – Bathroom focus and mirror audit
Separate candidate and bath/roof proof directories document closed-door reflection and fixture focus. Later audit's paired 0/50/100% door tests: only closed gap changes (ceiling rather than blue slit); open and half-open reflections identical. No hand rig edits. See [focus](src/desktop/game/bath_focus265.rs), [mirror](src/desktop/game/render/bath_mirror.rs).

### 266 – Combined kitchen and bathroom regression
Forty-six native bath reports cover actual manual-fill percentage, stable brush/cup targets without bypassing nearer objects or reach, independent book/mug prompt hiding and original transparent hands. Kitchen tested cooking/cancel and drawer interlocks. Cutting-board topology candidate had no visible RTX improvement and was rejected; original retained. Stress workload 29.8–30.5 FPS, GPU p90 32.8–33.6 ms did not demonstrate improvement. No physical Home/LightShot or listening. See [kitchen](src/desktop/game/kitchen.rs), [focus](src/desktop/game/bath_focus265.rs).

### 267 – Freezer and reflected doorway follow-up
Freezer follow-up passed all 12 products, six cases across three drawers, return of greens from two positions and interlocks for closed/partial doors and neighboring extended drawer. Later stock regression identified stale mini-bar lime test aim after 182 placement; test point corrected, not model. No new hand animation. Candidate 267 inside the 266 audit series; 268 is separate [engine work](PERFORMANCE.md). See [grips](src/desktop/game/grip164_kitchen.rs).

## Coverage limits

The chapter accounts for **114 identifiable numeric identifiers** in 151–267 (117 possible): 151–242, 245, and 247–267. Three unlocated identifiers: 243, 244 and 246. A candidate identifier is not equivalent to a completed release. In particular 198, 207, 208, 215, 227, 231, 239, 240, 255, 256 and 260–262 have no separately attributable functional outcome; 245 is a source-stage script. Earlier variants (151 B2/B3; 154 Final; 155 Full/Complete; 189 Draft) are not counted as extra numeric builds. Actual 193 is based on Detail193 evidence, not the unrelated upstream hash-like string. The final public 596 snapshot has distinct validation boundaries: audio, performance, private artwork/runtime dependencies and remaining live checks are documented in [README](README.md).
