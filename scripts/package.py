#!/usr/bin/env python3
"""Packs an executable of Isimud as releases have it, and names its version.

    scripts/package.py target/release/isimud linux-x86_64

This writes `isimud-linux-x86_64.tar.gz` and `version.txt` to `build/release`. The names are the same
for every version, so that `releases/latest/download` leads to them. `aion-linux-x86_64.tar.gz` is for
`aion update` of version 0.9 and before, which only knows the name that the language had then.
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

    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / "version.txt").write_text(version + "\n", encoding="utf-8", newline="\n")
    for name in ["isimud", "aion"]:
        archive = pack_as(name, executable, system)
        print(f"Packed Isimud {version} in {archive.relative_to(ROOT)}")


def pack_as(command, executable, system):
    """An archive with the program under this name."""
    ending = ".exe" if system.startswith("windows") else ""
    files = [(f"{command}/bin/{command}{ending}", executable, 0o755)]
    files += [(f"{command}/{name}", (ROOT / name).read_bytes(), 0o644) for name in LICENSES]
    if system.startswith("windows"):
        archive = OUTPUT / f"{command}-{system}.zip"
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as pack:
            for name, content, _ in files:
                pack.writestr(name, content)
    else:
        archive = OUTPUT / f"{command}-{system}.tar.gz"
        with tarfile.open(archive, "w:gz") as pack:
            for name, content, mode in files:
                entry = tarfile.TarInfo(name)
                entry.size, entry.mode = len(content), mode
                pack.addfile(entry, io.BytesIO(content))
    return archive


main()
