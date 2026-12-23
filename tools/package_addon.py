#!/usr/bin/env python3
"""Packaging: build the rustyfiles add-on zip + manifest entry.

The release gate applies: this script only *prepares* the artifact.
It never uploads, tags, or pushes. Run it after a release build:

    python tools/package_addon.py            # uses F:/rw-target-f exes
    python tools/package_addon.py --version 0.5.1

Output: dist/rustywallpaper-<version>-x64.zip (studio exe at the zip
root named rustywallpaper.exe, engine beside it) and a printed JSON
entry with the real sha256/size to paste into addons.json (ours here,
upstream's after Noah says go).
"""
import argparse
import hashlib
import json
import os
import shutil
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGET = os.environ.get("CARGO_TARGET_DIR", "F:/rw-target-f")
RELEASE = os.path.join(TARGET, "release")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", default="0.5.1")
    ap.add_argument("--out", default=os.path.join(ROOT, "dist"))
    args = ap.parse_args()
    studio = os.path.join(RELEASE, "rustywallpaper.exe")
    engine = os.path.join(RELEASE, "rustywallpaper-engine.exe")
    for p in (studio, engine):
        if not os.path.exists(p):
            print(f"missing build artifact: {p}", file=sys.stderr)
            return 1
    os.makedirs(args.out, exist_ok=True)
    zipname = f"rustywallpaper-{args.version}-x64.zip"
    zpath = os.path.join(args.out, zipname)
    with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED) as z:
        z.write(studio, "rustywallpaper.exe")
        z.write(engine, "rustywallpaper-engine.exe")
    h = hashlib.sha256()
    with open(zpath, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    size = os.path.getsize(zpath)
    entry = {
        "id": "rustywallpaper",
        "name": "RustyWallpaper",
        "version": args.version,
        "license": "MIT",
        "by": "pham-noah",
        "source": "https://github.com/pham-noah/rustywallpaper",
        "files": {
            "x64": {
                "url": f"https://github.com/pham-noah/rustywallpaper/releases/download/v{args.version}/{zipname}",
                "sha256": h.hexdigest(),
                "size": size,
            }
        },
    }
    print(f"wrote {zpath} ({size} bytes)")
    print(json.dumps(entry, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
