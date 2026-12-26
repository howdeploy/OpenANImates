# Apartment 596 · game-room review

This is a source handoff of the **596 combined bathroom rollback point**. It is a separately buildable Cargo workspace so that the parent game's newer OpenXR and macOS changes remain intact. The root executable does not select this variant. Please review before considering integration.

| Start here | What it answers |
|---|---|
| [Apartment walkthrough](CHANGES.md) | What changed for players, artists and gameplay code? |
| [Engine and remaining work](PERFORMANCE.md) | Which routes were explored and where did optimization stop? |
| [Timing evidence](TIMINGS.md) | What did real sessions and controlled replays measure? |
| [File and symbol comparison](FILES.md) | Which files differ from each upstream reference? |
| [Build history](HISTORY.md) and [bathroom checklist](BATH-247.md) | Which intermediate passes led here? |
| [Credits](CREDITS.md) | Which assets were adapted and how? |
| [Linux review](LINUX.md) | How to build the portable stock room; what Linux checks and gaps remain? |

The historical chapters distinguish a numbered review package, an independently built executable, and a test-only variant. A successful private native comparison does not imply that the corresponding guarded path activates in the public build. The [coverage index](HISTORY.md) identifies gaps and links to verified subsystem records. The historical snapshot is preserved by the initial commit. The Linux launch and verification follow-ups are documented separately in [LINUX.md](LINUX.md). They preserve the selected scene and guarded renderer while correcting the standalone launch path, Russian duration typography, missing public test-peer fixture, portable room-test paths and empty-index-accessor handling. The public workspace is therefore a review adaptation of 596, not a byte-identical rebuild of the historical executable.

## Run the Windows review build

Use **Windows x64**, Python 3.10+, Rust with the Windows GNU toolchain and LLVM MinGW. Start PowerShell in this directory. The original build used the GNU target, an x86_64 MinGW clang linker, llvm-ar and a locked Cargo dependency graph. First-time dependency resolution needs access to the crates in Cargo.lock. Do not copy an existing player profile into this directory.

~~~powershell
python restore_scene.py
if ($LASTEXITCODE) { throw 'Scene verification failed' }
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = 'x86_64-w64-mingw32-clang.exe'
$env:CC = 'x86_64-w64-mingw32-clang.exe'
$env:CXX = $env:CC
$env:AR = 'llvm-ar.exe'
$env:RUSTFLAGS = '-C link-self-contained=yes'
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo +stable-x86_64-pc-windows-gnu build --locked --profile room-dev --features room-dev --bin openanimates-room-noclip
if ($LASTEXITCODE) { throw 'Build failed' }
$env:OPENANIMATES_ROOM_DIR = (Resolve-Path src/desktop/game).Path
.\target\room-dev\openanimates-room-noclip.exe --game-room
~~~

The original GLB is 184,332,368 bytes, distributed in four compressed parts. The restoration script checks size and SHA-256 before placing it next to the other game assets. An existing nonmatching scene stops the script. The runtime vertex and fragment shaders come from the room actually loaded by the shortcut. The embedded source directory alone would have selected three different files.

### Original 596 verification (historical)

Run these from the same shell before starting the application. The results immediately below describe the initial public Windows import; the final follow-up validation (including the repaired typography and Linux transport) is reported in [LINUX.md](LINUX.md#final-follow-up-portable-tests).

~~~powershell
cargo +stable-x86_64-pc-windows-gnu test --locked --profile room-dev --features room-dev --lib ui::game::
cargo +stable-x86_64-pc-windows-gnu test --locked --profile room-dev --features room-dev --lib parallel_assets377_native -- --ignored
~~~

- Windows GNU build passed with 103 library warnings, including unused code and compiler compatibility warnings. The restore test passed for a fresh scene and a second invocation. A mismatched local file was preserved and rejected.
- Room suite reported **71 passed, 1 failed, 3 ignored**. The failing test is [Russian cookbook typography](src/desktop/game/recipe_hud.rs#L903). The input “5–7 минут” becomes “5-7 минут” with a regular space. The test expects U+00A0 before the unit, so the range and unit can still split across lines.
- The ignored parallel asset test passed separately with the published texture and restored scene, comparing one, two and three workers. The borrowed GLB benchmark and ordered-corner geometry test were not run. The 163 unrelated tests outside the room filter were not run.
- No fresh interactive playthrough, clean-machine graphical runtime check, VR, macOS, Android, or sustained 144 Hz result is claimed. Native Linux Cargo checks and tests are documented separately in [LINUX.md](LINUX.md); graphical and GPU parity remain unverified. External media and live avatar integration require their own fixtures.

## Final native Windows verification

The exact follow-up source compiled and linked independently on native Windows x86_64 GNU (Rust/Cargo 1.100.1). The original 596 results above remain historical evidence; they are not substituted for this run.

~~~powershell
cargo test --offline --locked --profile room-dev --features room-dev --lib --bin openanimates-room-noclip -j 4
~~~

- **190 passed, 0 failed, 48 ignored, 0 filtered** in the library; the Windows binary harness also linked successfully (0 platform-specific tests in that binary).
- A separate native formatter regression passed all seven assertions. The final portable test corrections and full Linux suite are described in [LINUX.md](LINUX.md#final-follow-up-portable-tests).
- 103 existing library warnings remain; the test compilation reported 127 warnings, including 97 duplicates. No new graphical launch was performed and no FPS claim follows from a linked Cargo test. All three portable ignored CPU diagnostics also passed separately on the final Windows harness: parallel assets (5.95 s, exact scene and 7 atlases), borrowed scene (10 paired equality checks, 10.00 s), and ordered-corner validation (1.97 s; 9,710,217 ordered corners exactly equal under scoped audited depth flags). Total: **193 Windows tests passed, 0 failed**, counting those three explicit diagnostics in addition to the 190 default passes. Forty-five private avatar/model fixture tests remain intentionally excluded.

## Snapshot boundaries

The upstream reference for the original apartment work is [1936f48](https://github.com/howdeploy/OpenANImates/commit/1936f48). The submission targets [game-room at e031ede](https://github.com/howdeploy/OpenANImates/commit/e031ede). Main has a different renderer history. This workspace does not port the new OpenXR or macOS fixes into the older Windows implementation. Keep those upstream changes when integrating.

The source manifest had 408 verified entries. The handoff omits 20 backup or redundant files, substitutes the three live room assets, redirects local QA paths to inert placeholders, and adapts the asset check for a relative scene path. One generated drink texture uses the project's procedural wraps with public substitutes for bitmap stamps. See [credits](CREDITS.md). Local owners can reproduce the original art by providing their own original labels101.png before compilation. The public asset test pins the distributed variant.

Original reference hashes for traceability

- Windows shortcut executable · `F8EAF8DB52E5771E1EFAC4CA64E0C91121C403CACF362F2A012A6C6D484E34C6`
- Source manifest · `CA5AA306EFFBDF896FBCDB8BD34405A5B20DAFA6CA1E0F89992E1346B8F9C49B`
- Live studio.glb · `F2C27047F916E16A8C1FDC063D5D0D28DE763F29B2245F17979194F50C340BBD`

These identify the private reference. A recompilation will have a different executable hash. Driver caches, machine-specific proof bundles, runtime accounts, saves, external media, user models and telemetry logs are excluded. The source retains guarded experiments. Without matching evidence those routes may fall back to the ordinary renderer. Do not disable their checks to force a benchmark result.

