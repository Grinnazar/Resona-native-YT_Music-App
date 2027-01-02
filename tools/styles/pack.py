#!/usr/bin/env python3
"""Packs the files of the styles for the download, see README.md.

Writes one file per pack into target/styles and the list the app is built with into assets/styles.json.
A pack is simply its files one after the other; the list says where each of them lies.
"""
import hashlib
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
ASSETS = ROOT / "assets"
OUT = ROOT / "target" / "styles"


def packs():
    """Name of every pack and what is in it. Each bar is a pack of its own, so that a change to one
    of them does not mean a new download of the large one."""
    yield "neon", sorted((ASSETS / "neon").iterdir())
    for bar in ("neon", "paper", "stars"):
        yield f"{bar}-bar", [ASSETS / "bars" / f"{bar}.webp"]


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    listed = []
    for name, files in packs():
        parts = [(f.relative_to(ASSETS).as_posix(), f.read_bytes()) for f in files]
        whole = b"".join(data for _, data in parts)
        digest = sha256(whole)
        # The name changes with the content: older versions of the app keep finding theirs.
        file = f"{name}-{digest[:12]}.pack"
        (OUT / file).write_bytes(whole)
        listed.append({
            "name": name,
            "file": file,
            "bytes": len(whole),
            "sha256": digest,
            # The app finds a file in an old program by how it begins.
            "parts": [{"name": n, "bytes": len(d), "sha256": sha256(d), "head": d[:32].hex()} for n, d in parts],
        })
        print(f"{len(whole) / 1e6:6.2f} MB  {file}")
    known = {p["file"] for p in listed}
    for old in OUT.glob("*.pack"):
        if old.name not in known:
            old.unlink()
    (ASSETS / "styles.json").write_text(json.dumps(listed, indent=1) + "\n")


if __name__ == "__main__":
    main()
