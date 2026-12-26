# Apartment 596 — Linux review

## Summary

The standalone apartment workspace already contains upstream Linux support for X11, Wayland and the native OpenGL renderer. This small follow-up adapts the apartment-specific launch path to Linux rather than porting private Windows test infrastructure or changing the parent application. It does not alter the apartment scene, materials, geometry, interactions, shaders or established Windows launch path.

## Architecture

- **Window and entry:** the Linux binary uses eframe/glow with winit. The standalone game-room route (explicit `--game-room`, or an existing opaque-room launch flag) creates an ordinary decorated, opaque window instead of the always-on-top utility overlay. See [native entry point](src/desktop/main.rs) and [application](src/desktop/app.rs).
- **Profile:** the Linux apartment defaults to a separate configuration file under the platform configuration directory (normally `~/.config/OpenANImates/apartment-596/profile.json`). The fallback is `apartment-596-profile.json` next to the executable. An explicit `OPENANIMATES_PROFILE` points to a separate review profile if desired; do not supply the parent application's profile.
- **Renderer:** the shared native renderer and the same verified scene are used. Windows-specific private QA paths, presentation tracing, hardware/driver-specific cache admissions and desktop-transition privileges are not Linux acceptance results. Do not copy private driver caches or relax the guarded renderer's checks. A normal fallback route is preferable to an unverified fast path.
- **Isolation:** this is the nested `apartment-596` Cargo workspace only. The parent project, including OpenXR and macOS work, is unchanged.

## Build

Run these commands from the **nested** workspace, not the repository root. Use a native Linux shell, Python 3.10+ and Rust. Debian 13 was the source-check environment; package names below use Debian-family conventions.

~~~sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config python3 \
  libasound2-dev libwayland-dev libx11-dev libxkbcommon-dev
rustup toolchain install 1.95.0 --profile minimal

python3 restore_scene.py
cargo +1.95.0 build --locked --profile room-dev \
  --features room-dev --bin openanimates-room-noclip -j 4
~~~

Use an appropriate native OpenGL/EGL-capable graphics driver and a functioning desktop session. Keep the Windows cross-compiler, linker and Rust flags out of this Linux build. The restore script verifies all four compressed scene parts as one 184,332,368-byte GLB, refuses a nonmatching existing scene, and never overwrites local modifications.

After building successfully, launch from the nested directory:

~~~sh
OPENANIMATES_ROOM_DIR="$PWD/src/desktop/game" \
  ./target/room-dev/openanimates-room-noclip --game-room
~~~

The window uses the existing backend selection. On a session that exposes the requested backend, explicitly set `OPENANIMATES_WINDOW_BACKEND=x11` or `OPENANIMATES_WINDOW_BACKEND=wayland` to test it separately. Do not set Windows preview/cache/trace variables. For a disposable test configuration use a fresh review profile or a temporary XDG configuration directory. The launch commands are reproduction instructions, not evidence of a successful graphical launch.

### Optional runtime features

- CPAL uses the system audio device; the build requires ALSA development headers. Optional external WAV content is not distributed. A separate authorized asset directory may be supplied through `OPENANIMATES_AUDIO_DIR`. Exercise real speaker output separately.
- The [optional media backend](src/desktop/game/tv/mpv.rs) dynamically loads `libmpv.so.2`. The [Electron-based TV surface](src/desktop/game/tv/lampa.rs) requires an installed Electron executable on PATH or an absolute `OPENANIMATES_ELECTRON` path. Neither dependency is necessary to check the core room. Media and external services are not bundled.
- [Linux display capture](src/desktop/game/capture_linux.rs) uses `python3` with PyGObject, GStreamer 1.0, PipeWire and the desktop's ScreenCast portal/backend. Typical optional packages are `python3-gi`, `gir1.2-gstreamer-1.0`, `gstreamer1.0-pipewire` and the appropriate desktop portal package. A system source picker must authorize capture. Wayland cursor handoff is compositor-dependent and can be unavailable; X11 and Wayland must be tested separately. The Windows-specific global F8/DWM transition and Win32 button-state reconciliation are not Linux feature claims.

## Verification

- Source baseline: native Debian 13 / Rust 1.95.0, after making the official Debian development libraries available to pkg-config, completed `cargo check --locked --features room-dev --bin openanimates-room-noclip -j 4`. The build reported 107 library warnings and one vendored eframe warning. No linking or window launch is implied by this result.
- Scene restoration: first restore and repeated invocation checked the same exact scene digest. SHA-256: `f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd`.
- The amended two-file Linux launch path also passed native Debian 13 / Rust 1.95.0: `cargo +1.95.0 check --locked --profile room-dev --features room-dev --bin openanimates-room-noclip -j 4`, exit 0. The full first adapted check took 2m25s; the final inherited-room-flag correction was rechecked incrementally. The same 107 existing library warnings and one vendored eframe warning remained. The exact profile-path function and its test were first compiled in isolation with native `rustc --test`: 1 passed, 0 failed.
- The full native Cargo binary test harness then compiled, linked and executed with the final source changes: **1 passed, 0 failed** (the new Linux profile isolation test, test profile with debug information disabled).
- The filtered native room library suite completed: **67 passed, 1 failed, 3 ignored; 163 filtered out** (exit 101). The only failing test is the same known Russian duration-spacing case as Windows, `ui::game::recipe_hud::cookbook_typography170_tests::protects_russian_words_and_units_without_splitting_names`, at [recipe_hud.rs:903](src/desktop/game/recipe_hud.rs#L903). The actual string is `5-7 минут`; the test expects a U+00A0 nonbreaking space before the unit. Linux and Windows selected test counts differ; no new Linux-specific failure was reported.
- A linked Cargo test executable is not a graphical launch. The check host has no usable desktop display; X11/Wayland, effective GPU settings and frame timing remain untested.

~~~sh
cargo +1.95.0 check --locked --profile room-dev --features room-dev \
  --bin openanimates-room-noclip -j 4
CARGO_PROFILE_TEST_DEBUG=0 cargo +1.95.0 test --locked --features room-dev \
  --bin openanimates-room-noclip -j 6 linux_room_profile_is_separate_from_companion_profile -- --exact
CARGO_PROFILE_TEST_DEBUG=0 cargo +1.95.0 test --locked --features room-dev --lib -j 6 ui::game::
~~~

## Not run

A full graphical Linux launch, display-server-specific input acceptance, resize/focus and doorway motion, real audio output, optional media/capture, GPU timing and cross-platform image parity are not yet established. The prior Windows room suite's Russian duration-spacing failure remains documented in the [Windows build guide](README.md); it was not silently fixed by this port. There is no Linux or upstream-parity FPS claim. A maintainer can validate the remaining paths using an isolated profile on real X11 and Wayland desktops before considering integration.
