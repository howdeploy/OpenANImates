#!/usr/bin/env python3
"""Clone/patch upstream DeepSeek Harness with OpenANImates customizations and deploy runtime/dsh.

Cross-platform (Linux, Windows, macOS). Produces a production @deepseek-ai/dsh deploy
compatible with OpenANImates portable runtime and tools/package-runtime.py.
"""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

UPSTREAM_REPO = "https://github.com/deepseek-ai/deepseek-harness.git"
UPSTREAM_COMMIT = "fcc0ad4621"
REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_PATCH = REPO_ROOT / "dsh" / "custom-dsh.patch"


def run(cmd, cwd=None):
    print("+", " ".join(str(c) for c in cmd), flush=True)
    subprocess.run(cmd, cwd=cwd, check=True)


def find_bin(name: str) -> str:
    found = shutil.which(name)
    if not found and os.name == "nt":
        found = shutil.which(f"{name}.cmd") or shutil.which(f"{name}.exe")
    if not found:
        raise SystemExit(f"Required executable not found in PATH: {name}")
    return found


def ensure_source(source_dir: Path, patch_file: Path, skip_patch: bool):
    git = find_bin("git")
    if not source_dir.exists():
        source_dir.parent.mkdir(parents=True, exist_ok=True)
        run([git, "clone", "--no-checkout", UPSTREAM_REPO, str(source_dir)])
        run([git, "checkout", UPSTREAM_COMMIT], cwd=source_dir)
    if skip_patch:
        return
    if not patch_file.is_file():
        raise SystemExit(f"Patch file not found: {patch_file}")
    # Check whether the patch is already applied before applying.
    rev = subprocess.run(
        [git, "apply", "--reverse", "--check", str(patch_file)],
        cwd=source_dir,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    if rev.returncode == 0:
        print("Custom DSH patch is already applied.", flush=True)
        return
    run([git, "apply", "--check", str(patch_file)], cwd=source_dir)
    run([git, "apply", str(patch_file)], cwd=source_dir)


def build_and_deploy(source_dir: Path, out_dir: Path, skip_install: bool):
    pnpm = find_bin("pnpm")
    if not skip_install:
        run([pnpm, "install", "--frozen-lockfile"], cwd=source_dir)
    run([pnpm, "run", "build:lib"], cwd=source_dir)
    run([pnpm, "run", "build:web"], cwd=source_dir)

    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.parent.mkdir(parents=True, exist_ok=True)

    deploy_cmd = [
        pnpm,
        "--filter",
        "@deepseek-ai/dsh",
        "deploy",
        "--prod",
        str(out_dir),
    ]
    res = subprocess.run(deploy_cmd, cwd=source_dir)
    if res.returncode != 0:
        # pnpm v10 requires --legacy for workspace deploy without inject-workspace-packages.
        run(deploy_cmd[:-1] + ["--legacy", str(out_dir)], cwd=source_dir)

    license_src = source_dir / "LICENSE"
    if license_src.is_file():
        shutil.copy2(license_src, out_dir / "LICENSE")

    sdk_bin = out_dir / "node_modules" / "@deepseek-ai" / "dsh" / "lib" / "bin.js"
    if not sdk_bin.is_file():
        raise SystemExit(f"Expected deployed entrypoint missing: {sdk_bin}")
    print(f"Custom DSH deployed to: {out_dir}", flush=True)


def main():
    parser = argparse.ArgumentParser(
        description="Build OpenANImates custom DSH runtime from upstream + dsh/custom-dsh.patch"
    )
    parser.add_argument(
        "--source",
        type=Path,
        default=REPO_ROOT / ".dsh-build-src",
        help="Path to deepseek-harness checkout (cloned automatically if absent)",
    )
    parser.add_argument(
        "--patch",
        type=Path,
        default=DEFAULT_PATCH,
        help="Path to custom DSH patch file (default: dsh/custom-dsh.patch)",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=REPO_ROOT / "runtime" / "dsh",
        help="Output directory for deployed @deepseek-ai/dsh (default: runtime/dsh)",
    )
    parser.add_argument(
        "--skip-patch",
        action="store_true",
        help="Do not apply the patch (use an already patched --source checkout)",
    )
    parser.add_argument(
        "--skip-install",
        action="store_true",
        help="Skip pnpm install --frozen-lockfile",
    )
    args = parser.parse_args()

    ensure_source(args.source.resolve(), args.patch.resolve(), args.skip_patch)
    build_and_deploy(args.source.resolve(), args.out.resolve(), args.skip_install)


if __name__ == "__main__":
    main()
