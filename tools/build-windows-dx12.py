"""Build the optional Windows DX12 sibling from the same source as the GL app.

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
NATIVE = ROOT / "src" / "desktop" / "dx12"


def run(*args, cwd=OUT):
    subprocess.run(args, cwd=cwd, check=True)


def prepare():
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--filter-platform", "x86_64-pc-windows-msvc", "--features", "desktop",
    ], cwd=ROOT))
    frame = next(Path(p["manifest_path"]).parent for p in metadata["packages"]
                 if p["name"] == "eframe" and p["version"] == "0.31.1")
    OUT.mkdir(parents=True, exist_ok=True)
    for name in ("src", "tests"):
        shutil.copytree(ROOT / name, OUT / name, dirs_exist_ok=True)
    # Only the Windows sibling uses the direct eframe event loop.
    for name in ("src", "data"):
        shutil.copytree(frame / name, OUT / "eframe" / name, dirs_exist_ok=True)
    for name in ("Cargo.toml", "README.md"):
        shutil.copyfile(frame / name, OUT / "eframe" / name)
    run("git", "-c", "core.autocrlf=false", "apply", "--no-index",
        "--directory=target/windows-dx12/eframe", NATIVE / "eframe-0.31.1.patch", cwd=ROOT)
    shutil.copyfile(NATIVE / "direct_integration.rs", OUT / "eframe/src/native/direct_integration.rs")
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    manifest = manifest.replace('members = ["android"]', 'members = []\nexclude = ["eframe"]')
    manifest = manifest.replace('eframe = { version = "0.31.1"', 'eframe = { path = "eframe"')
    manifest = manifest.replace('["glow", "default_fonts"]', '["direct", "default_fonts"]')
    manifest = manifest.replace('name = "openanimates-desktop"', 'name = "openanimates-dx12"')
    (OUT / "Cargo.toml").write_text(manifest, encoding="utf-8")
    shutil.copyfile(ROOT / "Cargo.lock", OUT / "Cargo.lock")
    (OUT / "build.rs").write_text("""
fn main() {
    println!("cargo:rustc-cfg=ani_dx12");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=dylib=ani_direct12");
}
""", encoding="utf-8")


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
        os.environ["PATH"] = str(OUT) + os.pathsep + os.environ["PATH"]
        run("cargo", "test", "--offline", "--release", "--features", "desktop", "--lib")
    run("cargo", "build", "--locked", *opts, cwd=ROOT)


if __name__ == "__main__":
    main()
