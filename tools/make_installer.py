#!/usr/bin/env python3
"""Packaging: build the Windows installer (Inno Setup) and print its hash.

The release gate applies: this script only *prepares* the artifact. It never
uploads, tags, or pushes. Run it after a release build:

    python tools/make_installer.py            # uses F:/rw-target-f exes
    python tools/make_installer.py --version 0.5.1

Output: dist/rustywallpaper-<version>-setup-x64.exe, a per-user install of the
studio and the engine (no administrator prompt). Needs ISCC.exe from Inno
Setup 6, found on PATH or under %LOCALAPPDATA%\\Programs\\Inno Setup 6.
"""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGET = os.environ.get("CARGO_TARGET_DIR", "F:/rw-target-f")
RELEASE = os.path.join(TARGET, "release")


def find_iscc() -> str | None:
    on_path = shutil.which("ISCC")
    if on_path:
        return on_path
    local = os.environ.get("LOCALAPPDATA", "")
    for cand in (
        os.path.join(local, "Programs", "Inno Setup 6", "ISCC.exe"),
        r"C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        r"C:\Program Files\Inno Setup 6\ISCC.exe",
    ):
        if os.path.exists(cand):
            return cand
    return None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", default="0.5.1")
    ap.add_argument("--out", default=os.path.join(ROOT, "dist"))
    ap.add_argument("--source", default=RELEASE)
    args = ap.parse_args()

    for name in ("rustywallpaper.exe", "rustywallpaper-engine.exe"):
        p = os.path.join(args.source, name)
        if not os.path.exists(p):
            print(f"missing build artifact: {p}", file=sys.stderr)
            return 1
    iscc = find_iscc()
    if not iscc:
        print("ISCC.exe not found: install Inno Setup 6", file=sys.stderr)
        return 1

    os.makedirs(args.out, exist_ok=True)
    iss = os.path.join(ROOT, "installer", "rustywallpaper.iss")
    cmd = [
        iscc,
        f"/DMyAppVersion={args.version}",
        f"/DMyAppVersion4={args.version}.0",
        f"/DSourceDir={os.path.abspath(args.source)}",
        f"/O{os.path.abspath(args.out)}",
        iss,
    ]
    r = subprocess.run(cmd, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if r.returncode != 0:
        print(out, file=sys.stderr)
        return r.returncode

    path = os.path.join(args.out, f"rustywallpaper-{args.version}-setup-x64.exe")
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    print(f"built {path} ({len(data)} bytes)")
    print(json.dumps({"file": os.path.basename(path), "sha256": sha, "size": len(data)}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
