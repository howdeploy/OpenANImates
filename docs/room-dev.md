# Game Room development

[Русское руководство](room-dev.ru.md) · [Local scenes, Blender and Unity](interactions.md)

The `game-room` branch adds a first-person room to the desktop app. The scene, textures, shaders, interaction scripts and Blender source are included. You can work on the room without a music account, a sound library, a particular window manager or an AI backend.

## Run from source

Follow the [desktop prerequisites](../README.md#prerequisites). From the repository root, run

```sh
git switch game-room
cargo build --locked --profile room-dev --features room-dev --bin openanimates
cargo run --locked --profile room-dev --features room-dev --bin openanimates-desktop
```

Right-click the companion and choose **Window Mode → Game Mode**. Use **WASD** and the mouse to move and look around. Press **E** on an object to use it or open its action wheel. Move the mouse, use the arrow keys or scroll to highlight a sector. The center shows the selected action. Click, press **Enter** or release a held **E** to confirm. Keys **1–9** select actions clockwise starting just left of the gap at the bottom. PC control always requires a click or **Enter**. **Space** jumps or gets you up from a seat or bed. Hold the left mouse button near the companion and move across the top of the head to try a stroke. Right-click to return to the window mode menu.

On macOS, Game Mode opens in a regular window. Click inside the room to take control. While looking around, press **Esc** or right-click to release the pointer and open the menu. After closing the menu or switching back from another app, click inside the room to resume.

Keep both binaries up to date. The desktop app launches the adjacent `openanimates` executable for its DSH plugins.

## Hands and props

Approach a standing companion with both hands free. Choose **E → Scenes → Face-to-face hug**, **Hug from behind** or **Crouch down**, then **Start**. For a hug from behind, leave room in front of you. The companion steps there and faces away so you can wrap your arms around them. During either hug, use **E → Change phase** to switch sides or **Stroke each other**. You can also **Lean in** during a face-to-face hug. Built-in scenes use a fixed tempo. **E → Finish** releases the pose gently. **Space** cancels the scene immediately. When the companion faces away, a short left click on the buttocks triggers a slap. Hold and move to stroke instead.

With **Over shoulder**, wait for the lift to finish. A left click triggers one slap with the free hand. **E** puts your companion down, or lays them on the bed when you aim at it from close by.

Open the bedroom curtains and aim at either pane. **E** unlocks and slides that sash along its own track until the stop. Press **E** on the overlapping panes to close it before opening the opposite side. Airflow moves the curtains and bends the smoke trail.

Move the mouse to adjust your view during a hand animation. When touching the companion, the camera follows the hand gently. Hold **Shift** and move the mouse to look around without dragging the hand. This also works while adjusting the desk lamp.

With the mug or RGB remote in hand, look for marked spots on the desk, coffee table, bedside cabinet, dining table and kitchen counter. Markers appear up to 6.6 m away in the current room and brighten within reach. Aim at the spot and press **E** to put the item down. Each item has its own spot, leaving the middle of the coffee table free.

Pick up the smartphone and mug in either order. Aim at the second item and press **E** to take it with your free hand. With the phone raised, click **Sip** on the home screen or in the dock below CanvasTTY. The phone lowers for the sip and returns to the same screen. If a table has space for both items within reach, choose **Set down mug** or **Put down phone** from the wheel.

You can ask for more coffee or tea from the mug wheel. The companion approaches with a glass kettle, grips the handle and aims the spout above the rim. Stand still during the pour. Moving the mug away interrupts the stream.

## Living room and kitchen

Press **E** on the sliding door beside the light switch. The kitchen and dining table are behind the sofa. To the left of the TV are the recessed front door and the sliding bathroom door. The street exit stays locked.

Aim at either dining chair’s seat or backrest and press **E**. The player steps to the side, pulls out the chair, sits down and slides up to the table. Press **S** to move back or **W** to move closer. You can bring the mug or remote and set it down on its marker. Press **Space** to stand and push the chair back in.

All lamps and RGB lighting start off. Press **E** at the switches flanking the bedroom door on the living room side for the living room and kitchen. The entry and bathroom each have a separate switch. Aim at either curtain beside the panoramic window and press **E** to open or close both panels. The living room curtains (`living_curtains`) and bedroom curtains (`curtains`) work independently. Street sounds from the open bedroom window fade with distance and through closed doors.

Press **E** at the bed or on the TV side of the sofa and choose **Lie down together**. You can also invite a free companion while seated or lying alone. On the sofa, the player puts the throw aside and both lie lengthwise. Once both are in place, choose **E → Scenes → Cuddle → Start**. Use **E → Change phase** to turn towards each other, rest a head on your shoulder or **Stroke each other**. Both keep their places when the scene ends.

Approach the sofa from the TV side. **E → Invite to relax** lets you stay seated while your companion joins you. Choose **Head on shoulder** or **Lie at my feet**. Both **Invite to relax** and **Lie down together** are available before and after sitting. If your companion is busy, selecting an invitation explains why. With **Lie down together** or **Lie at my feet**, the companion can rest their feet on the floor or on the cushion until they get up. Use **Ask to get up** to free their place. If you remain lying down, **Invite to relax** brings them back beside you.

Choose **Sit** at the sofa, then press **E** to open the TV or choose a blanket. **Cover legs** drapes the throw over your knees. **To shoulders** wraps it around your torso. **Cocoon** drapes the upper edge over your head like a shawl. The ends fall to either side of your chest, leaving your face clear.

Once your companion settles on the sofa, free your hands and choose **E → Cover companion**. The second throw reaches the shoulders, leaving the head uncovered. This works in all three poses and during a shared scene. Each of you has a separate throw. Choose **Uncover companion** to return theirs to the armrest. You can switch throws when the other one is free. Getting up puts the throws away automatically.

Press **E** at the long side of the tub to sit on the rim, soak or invite a companion. Choose **Face each other** or **Lie down together** to share the tub. In the second position, the companion leans back against you. Hold the left mouse button and drag to stroke them. Choose **E → Scenes → Hug from behind → Start** to wrap your arms around them. Dragging moves one hand while the other holds the hug. For **Wash their back**, the companion sits up so you can wash their back, then settles against you again. Both stay in the water when the scene ends. Use the same wheel to change positions. If the companion is already in the water, select **Join in**. You can also invite them from the bathroom door. The bath temporarily uses the model's own base body preset if available. Otherwise the outfit stays unchanged. Press **E** at the toilet to sit. Press **Space** to stand.

Choose **Add ducks** to fill the tub. It stays full while anyone is bathing or the ducks are out. Aim at either duck and press **E**, or pick the nearest one from the tub wheel. Click the **left mouse button** to squeeze it and hear a quack. Aim at the water and press **E** to toss it back. Pick it up again once it floats, or aim away from both ducks to remove them from the wheel. The two toys use external `DuckQuack` and `DucklingQuack` recordings. If only one set is available, both toys use it.

Open the TV controls from the sofa or by pressing **E** at the screen. Choose or drop a video file, or enter a direct HTTP(S) video or HLS stream URL. **Esc** hides the controls. **Stop** ends playback. The TV is independent of the bedroom computer. The console has no games yet.

Select **Lampa** to open the catalog on the TV. Scroll with the mouse wheel. A ring shows where you pressed and the card flashes when selected. You can also use the arrow keys and **Enter**. Right-click or press **Backspace** to go back. **Esc** hides the remote and **Stop** closes Lampa. Playback depends on your sources in Lampa. This option starts Electron on demand with a separate profile under `OpenANImates/Lampa` in the system app data directory. Set `OPENANIMATES_ELECTRON` to an absolute executable path if Electron is not on your path.

The TV opens [lampa.app](https://lampa.app/) by default. To use a local Lampac, create `OpenANImates/lampa.json` in the system configuration directory. For example, `{"url":"http://127.0.0.1:9118/","container":"lampac"}`. Use the actual address and an existing Docker container name. When you select **Lampa**, the game checks the address. If the connection fails it runs `docker start` for that container and waits for a response. Switching off the TV leaves the service available to other clients. Omit `container` for URL-only mode or override the file with `OPENANIMATES_LAMPA_URL`. HTTP requires localhost or a private IP.

The remote reports Lampac, Electron and first-frame progress. If startup fails, note the last stage and the `OpenANImates Lampa` line in the terminal. **Stop** cancels a pending session too. When the screen is out of sight, the game can skip picture transfers while the audio continues.

Files and direct streams load libmpv on demand. Provide `libmpv.so.2` on Linux, `libmpv.2.dylib` on macOS, or `libmpv-2.dll` or `mpv-2.dll` beside the executable on Windows. The profile and DSH snapshots exclude filenames, stream URLs and frames.

Press **E** at the workbench behind the kitchen to open the angled cutaway view. Choose a room and click a tab or use the arrow keys to switch tabs. Under **Walls**, choose wallpaper, paint, linen or panels and a tint. The lower bathroom tiles stay in place. Under **Floor**, keep the original finish or preview parquet, tile or concrete in a separate color.

The bedroom also has a **Furniture** tab. Choose Original, High-tech (graphite) or Modern (light matte plastic) separately for the bed, desk and wardrobe. **Apply** saves all room choices to the profile. **Cancel** or **Esc** discards the preview.

## Chess

Press **E** on the wooden **CHESS** case above the beanbags to bring it to the coffee table. Press **E** on the case and select **Unfold board**. You play White. Click a piece and a highlighted square. To castle, move the king to its destination. Choose a promotion with the mouse or **1–4**.

Keep an aisle clear for the companion to take the opposite beanbag. The camera moves in once the companion sits. Drag with the right or middle mouse button, or use the arrow keys to orbit and tilt. Scroll to zoom. **R** restores the starting view.

**Esc** or **Space** cancels promotion selection or returns you to the room. Use **E** to resume play, fold the board or start a new game. **N** starts another game after checkmate or a draw. The position survives folding and shelving the board until the app closes.

## Apartment behavior

In **Settings → Character → Behavior**, **Let the LLM choose apartment activities** is off by default. Local scripts handle daily routines and a local chess engine plays Black. Chat requests through the built-in DSH still work in this mode.

If enabled, the configured DSH model can choose an activity at most once every 45 seconds in the active room. Black can make one additional request per turn. API charges may apply. The model receives structured game state, without monitor contents or chat history. Leaving the room, losing focus or starting a chat cancels a pending decision. A timeout or unusable decision falls back to local play.

Edit `agent_routine` in [room.json](../src/desktop/game/room.json) to change the looping script. Each entry has an object ID and action, for example `{"target":"window","action":"walk"}`. Unavailable actions are skipped.

The `ani-apartment` MCP plugin is available to built-in DSH chat in Game Mode. Call `apartment_state` for current object IDs, positions in metres, states, available actions and the chess position. Request a listed action through `apartment_act`, for example `{"request_id":"lamp-01","target":"lamp","action":"off"}` when the lamp is on. Reuse the ID for retries within the same turn. A pending receipt confirms acceptance. Read the next snapshot for the outcome.

## Edit while playing

The development build watches [src/desktop/game](../src/desktop/game/) while Game Mode is active. Set `OPENANIMATES_ROOM_DIR` to use another directory with the same layout. **F5** forces a reload. If an edit fails to load, the last valid scene stays active. Rust changes still require a rebuild. The regular `desktop` build embeds the room at compile time.

| What to change | Where to start |
| --- | --- |
| Time of day, lights and movement | In [room.json](../src/desktop/game/room.json), set `hour` to `12` for noon, `2` for night or `null` for local time. |
| Action timing and audio cues | In [actions/mug.json](../src/desktop/game/actions/mug.json), each step gives a motion and duration in seconds. Each sound pairs an offset within the step with a WAV key. Reopen the wheel after editing. |
| Materials and lighting | Edit `room.vert`, `room.frag` or the four PNG atlases in `assets/`. `kitchen.png` contains quartz, glazed tile, embroidered fabric and painted porcelain. Changes to the shared `living.glsl` functions require rebuilding the app. |
| Furniture variants | Map slot IDs to style names in [furniture.json](../src/desktop/game/furniture.json). |
| Meshes and baked occlusion | Edit [tools/apartment](../tools/apartment/). The generator below replaces `assets/studio.glb`. Keep moving part names in sync with [interior.rs](../src/desktop/game/interior.rs). |

[Furniture slots](../src/desktop/game/furniture.rs) own the object ID, type, collision volume and mesh names. The default mapping is `{}`. Add a mesh named `Bed@oak` to the GLB and set `{"bed":"oak"}` to select it. For `{"desk":"oak"}`, supply all four meshes `Desk@oak`, `Drawer0@oak`, `Drawer1@oak`, and `Drawer2@oak`. Use the same metre-space footprint, moving part locations and contact points. Incomplete selections leave the last valid scene active during development. Remove a mapping to restore that slot. The wardrobe requires `Wardrobe` and `Slider` with the same suffix. The mapped set is the **Original** option at the workbench. Built-in styles use `@tech` and `@modern`. Keep `BedShared`, `DeskShared` and `WardrobeShared` as single shared meshes.

The dining chair nearest the bedroom uses slot `dining_chair_0` (mesh `DiningChair0`). The opposite chair uses `dining_chair_1` (mesh `DiningChair1`). Replace each independently and export it tucked in. The engine slides it out by 39.6 cm.

```sh
blender -b --factory-startup --python-exit-code 1 --python tools/apartment/model.py
```

## Optional integrations

* **Sound effects.** Set `OPENANIMATES_AUDIO_DIR` to a directory of your own WAV files, or place an `audio` folder next to the executable. For example, `Footstep_01.wav` and `Footstep_02.wav` supply two takes for walking. Press **F5** to rescan. Commercial recordings are excluded.
* **Strokes.** Put short, softly faded mono takes in `audio/Room/Strokes`. Use `StrokeHair_01.wav`, `StrokeCloth_01.wav` and `StrokeSkin_01.wav` and increment the number for each variation. The mixer preserves their envelopes. A missing series stays silent.
* **Bathroom.** Place edited WAVs in `audio/Room/Bathroom`. Clips with the `Bath` prefix and the two duck squeaks retain their full attack and decay. Use 1.76 s for `BathFill` and 2.62 s for `BathDrain` so playback can follow a partially filled tub. `BathFoam` plays once when the tub fills. Time the sliding door stop at 0.85 s. Water and toy sounds require external recordings.

| Bathroom action | WAV keys |
| --- | --- |
| Feet, immersion, rising and shifting | `BathStepIn`, `BathEnter`, `BathExit`, `BathStepOut`, `BathShift` |
| Washing | `BathWashStart`, `BathWashDown`, `BathWashUp`, `BathWashEnd` |
| Embrace | `BathEmbrace`, `BathStroke`, `BathRelease` |
| Squeezing a toy | `DuckQuack`, `DucklingQuack` |
| Adding, lifting, tossing and resurfacing | `BathDucks`, `BathLift`, `BathSplash`, `BathPlop`, `BathBob` |
| Tile floor | `BathTileStep`, `BathTileTurn`, `BathTileJump`, `BathTileLand` |
| Tub rim and toilet seat | `BathRimSit`, `BathRimRise`, `BathSeatSit`, `BathSeatRise` |
| Sliding door and light switch | `BathDoorOpen`, `BathDoorClose`, `BathLightOn`, `BathLightOff` |

* **Speaker.** Choose local tracks or use the KISA catalog. The catalog contains playlist metadata. Streaming fetches cover art and audio from [KISA](https://music.deploychan.webcam/).
* **OpenANI OS.** Power on the tower with **E**, sit at the desk and choose **E → OpenANI OS cursor** on either monitor. Click CanvasTTY or press **Enter**. Use the dock to minimize or resume the same window on another screen. **Esc** returns to the room. **Shift + Esc** sends Escape to the app.
* **Smartphone.** Pick up the phone to the left of the keyboard with **E**. Press **R** to see the home screen, then click the CanvasTTY icon to turn the phone sideways. The tower can stay off. Choose **Home** to return to the launcher. Press **Esc** to lower the phone. Aim at a highlighted spot on the desk, coffee table, dining table or TV stand and press **E** to put it down.
* **Access.** The game connects to your regular CanvasTTY window and starts it if needed. Approve access in CanvasTTY, then return to the game. The game can see the main window and type commands into your terminals as your account. Native dialogs and extra windows stay on the desktop. Select **Disconnect OpenANI** in the CanvasTTY title bar to revoke access. Turning off the virtual PC or leaving the game keeps CanvasTTY running.
* **CanvasTTY setup.** In the system configuration directory, create `OpenANImates/openani-os.json` with an absolute path to the packaged executable that includes the OpenANI OS plugin, for example `{"canvastty":"/opt/CanvasTTY/CanvasTTY"}`. `OPENANIMATES_CANVASTTY` overrides the launch path. If an older version without the plugin is running, save your work and close it before the first connection.
* **Mirroring.** Select **Mirror display** on a powered virtual monitor. On Linux the chooser uses the desktop ScreenCast portal, PipeWire, Python 3, PyGObject and GStreamer with `pipewiresrc`. Pick a window or display that excludes the game. On macOS the capture backend uses ScreenCaptureKit and requires screen recording permission. Screen sharing and control are separate actions.
* **PC control is experimental.** It hands the pointer to the real desktop. Automatic placement depends on the compositor and the geometry supplied by the capture backend. Return using the on-screen button. ShojiWM can handle the optional `game` mode hint to place portal dialogs above the fullscreen window and hide the dock on its output. Window manager configuration is external to this repository.
