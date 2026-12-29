"""Build the Windows DX12 and OpenGL siblings from the same source.

Run from an x64 MSVC developer prompt. No changes to the checkout or Cargo
registry: eframe's window adapter lives in an isolated build directory.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target" / "windows-dx12"
GL_OUT = ROOT / "target" / "windows-gl"
NATIVE = ROOT / "src" / "desktop" / "dx12"


def run(*args, cwd=OUT):
    subprocess.run(args, cwd=cwd, check=True)


def stage_winit(frame_root, manifest, out):
    # Local copy only. winit can buffer ScaleFactorChanged until after SetWindowPos.
    # Notify egui about the new DPI but do not apply the proposed logical resize.
    winit = out / "winit"
    shutil.copytree(frame_root, winit, dirs_exist_ok=True)
    file = winit / "src/platform_impl/windows/event_loop.rs"
    src = file.read_text(encoding="utf-8")
    start = "            let new_inner_size = Arc::new(Mutex::new(new_physical_inner_size));"
    end = "            let new_physical_inner_size = *new_inner_size.lock().unwrap();"
    assert src.count(start) == src.count(end) == 1
    src = src.replace(start, """
            #[link(name = "user32")]
            extern "system" { fn GetPropW(hwnd: *mut std::ffi::c_void, key: *const u16) -> *mut std::ffi::c_void; }
            let key = "OpenANImates.PhysicalCanvas".encode_utf16().chain(Some(0)).collect::<Vec<_>>();
            let physical = unsafe { !GetPropW(window as *mut _, key.as_ptr()).is_null() };
            let new_physical_inner_size = if physical { old_physical_inner_size } else { new_physical_inner_size };
""" + start)
    src = src.replace(end, """
            if physical {
                result = ProcResult::Value(0);
                return;
            }
""" + end)
    file.write_text(src, encoding="utf-8")
    return manifest + '\n[patch.crates-io]\nwinit = { path = "winit" }\n'


def eframe_source():
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "x86_64-pc-windows-msvc", "--features", "desktop",
    ], cwd=ROOT))
    win = next(Path(p["manifest_path"]).parent for p in metadata["packages"]
               if p["name"] == "winit" and p["version"] == "0.30.13")
    return win, next(Path(p["manifest_path"]).parent for p in metadata["packages"]
                if p["name"] == "eframe" and p["version"] == "0.31.1")


def prepare_variant(win, frame, out, *, direct):
    # Both Windows release siblings use the same small pacing patch. Ordinary
    # Cargo builds on all platforms still use the registry's original eframe.
    target = ROOT / "target"
    if (target.resolve() != ROOT.resolve() / "target"
            or out.name not in ("windows-gl", "windows-dx12")
            or out.resolve() != target.resolve() / out.name):
        raise ValueError(f"Invalid staged output path: {out}")
    out.mkdir(parents=True, exist_ok=True)
    # Removed or renamed sources must not survive a second build.
    for name in ("src", "tests", "eframe", "winit"):
        staged = out / name
        if staged.resolve() != out.resolve() / name:
            raise ValueError(f"Unexpected staged directory: {staged}")
        if staged.exists():
            shutil.rmtree(staged)
    for name in ("src", "tests"):
        shutil.copytree(ROOT / name, out / name, dirs_exist_ok=True)
    for name in ("src", "data"):
        shutil.copytree(frame / name, out / "eframe" / name, dirs_exist_ok=True)
    for name in ("Cargo.toml", "README.md"):
        shutil.copyfile(frame / name, out / "eframe" / name)
    directory = out.relative_to(ROOT).as_posix() + "/eframe"
    run("git", "-c", "core.autocrlf=false", "apply", "--no-index",
        "--directory=" + directory, NATIVE / "eframe-frame-pacing-0.31.1.patch", cwd=ROOT)
    shutil.copyfile(ROOT / "src/desktop/frame_pacing.rs", out / "eframe/src/native/frame_pacing.rs")
    if direct:
        run("git", "-c", "core.autocrlf=false", "apply", "--no-index",
            "--directory=" + directory, NATIVE / "eframe-0.31.1.patch", cwd=ROOT)
        shutil.copyfile(NATIVE / "direct_integration.rs", out / "eframe/src/native/direct_integration.rs")
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    manifest = manifest.replace('members = ["android"]', 'members = []\nexclude = ["eframe", "winit"]')
    manifest = manifest.replace('eframe = { version = "0.31.1"', 'eframe = { path = "eframe"')
    if direct:
        manifest = manifest.replace('["glow", "default_fonts"]', '["direct", "default_fonts"]')
        manifest = manifest.replace('name = "openanimates-desktop"', 'name = "openanimates-dx12"')
    else:
        # Distinguish the two staged Cargo package/build-script identities in
        # the shared target cache. Otherwise Cargo can reuse ani_dx12 cfg and
        # native link directives when compiling the GL sibling.
        manifest = manifest.replace('name = "openanimates"\n', 'name = "openanimates-windows-gl-stage"\n', 1)
        # Keep the CLI target name used by CARGO_BIN_EXE_openanimates in tests.
        manifest = manifest.replace('[features]\n', '[[bin]]\nname = "openanimates"\npath = "src/main.rs"\n\n[features]\n', 1)
        manifest = manifest.replace('[features]\n', '[lib]\nname = "openanimates"\n\n[features]\n', 1)
    manifest = stage_winit(win, manifest, out)
    (out / "Cargo.toml").write_text(manifest, encoding="utf-8")
    shutil.copyfile(ROOT / "Cargo.lock", out / "Cargo.lock")
    build = 'fn main() {\n    println!("cargo:rustc-cfg=ani_fps_pacing");\n'
    if direct:
        build += """
    println!("cargo:rustc-cfg=ani_dx12");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=dylib=ani_direct12");
"""
    (out / "build.rs").write_text(build + "}\n", encoding="utf-8")


def prepare():
    win, frame = eframe_source()
    prepare_variant(win, frame, OUT, direct=True)
    prepare_variant(win, frame, GL_OUT, direct=False)


def native():
    shader = (NATIVE / "avatar.hlsl").read_text(encoding="utf-8")
    (OUT / "avatar.inc").write_text('static const char*src=\n' +
        ''.join('R"HLSL(' + line + '\n)HLSL"\n' for line in shader.splitlines()) + ';\n',
        encoding="utf-8")
    run("cl", "/nologo", "/std:c++17", "/EHsc", "/O2", "/MD", "/W3", "/LD",
        "/D_CRT_SECURE_NO_WARNINGS", "/I.", NATIVE / "render.cpp", "/link",
        "/OUT:ani_direct12.dll", "/IMPLIB:ani_direct12.lib", "d3d12.lib", "dxgi.lib", "d3dcompiler.lib",
        "dcomp.lib", "user32.lib")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--test", action="store_true")
    args = parser.parse_args()
    if not shutil.which("cl"):
        parser.error("Use an x64 Native Tools Command Prompt")
    target = ROOT / "target"
    os.environ["CARGO_TARGET_DIR"] = str(target)
    prepare()
    native()
    opts = ["--release", "--features", "desktop", "--bin", "openanimates-desktop"]
    run("cargo", "build", "--offline", *opts[:-1], "openanimates-dx12")
    release = target / "release"

    shutil.copyfile(OUT / "ani_direct12.dll", release / "ani_direct12.dll")
    if args.test:
        run("cl", "/nologo", "/std:c++17", "/EHsc", "/O2", NATIVE / "test-crop.cpp")
        run(OUT / "test-crop.exe")
        run("cl", "/nologo", "/std:c++17", "/EHsc", "/O2", NATIVE / "test-sampler-layout.cpp")
        run(OUT / "test-sampler-layout.exe")
        os.environ["PATH"] = str(OUT) + os.pathsep + os.environ["PATH"]
        run("cargo", "test", "--offline", "--release", "--features", "desktop", "--lib")
        run("cargo", "test", "--offline", "--release", "--features", "desktop", "--lib", cwd=GL_OUT)
    run("cargo", "build", "--offline", *opts, cwd=GL_OUT)


if __name__ == "__main__":
    main()
