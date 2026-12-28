#!/usr/bin/env python3
"""Packs an executable of Isimud as releases have it, and names its version.

    scripts/package.py target/release/isimud linux-x86_64

This writes `isimud-linux-x86_64.tar.gz` and `version.txt` to `build/release`. The names are the same
for every version, so that `releases/latest/download` leads to them.
"""

import io
import sys
import tarfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "build" / "release"
SYSTEMS = ["linux-x86_64", "macos-aarch64", "windows-x86_64"]
LICENSES = ["LICENSE-APACHE", "LICENSE-MIT"]


def main():
    if len(sys.argv) != 3 or sys.argv[2] not in SYSTEMS:
        sys.exit(f"usage: scripts/package.py <executable> <{'|'.join(SYSTEMS)}>")
    executable, system = Path(sys.argv[1]).read_bytes(), sys.argv[2]
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    version = manifest["workspace"]["package"]["version"]

    program = "isimud/bin/isimud.exe" if system.startswith("windows") else "isimud/bin/isimud"
    files = [(program, executable, 0o755)]
    files += [(f"isimud/{name}", (ROOT / name).read_bytes(), 0o644) for name in LICENSES]
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "version.txt").write_text(version + "\n", encoding="utf-8", newline="\n")
    if system.startswith("windows"):
        archive = OUTPUT / f"isimud-{system}.zip"
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as pack:
            for name, content, _ in files:
                pack.writestr(name, content)
    else:
        archive = OUTPUT / f"isimud-{system}.tar.gz"
        with tarfile.open(archive, "w:gz") as pack:
            for name, content, mode in files:
                entry = tarfile.TarInfo(name)
                entry.size, entry.mode = len(content), mode
                pack.addfile(entry, io.BytesIO(content))
    print(f"Packed Isimud {version} in {archive.relative_to(ROOT)}")


main()
