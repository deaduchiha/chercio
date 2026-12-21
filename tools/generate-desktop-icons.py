#!/usr/bin/env python3
"""Generate native desktop icon bundles (chercio.ico and chercio.icns).

Uses only Python stdlib plus macOS built-ins (`sips` and `iconutil`) when running on macOS.
Outputs:
  assets/brand/desktop/chercio.ico   (16, 24, 32, 48, 64, 128, 256 px PNG-in-ICO)
  assets/brand/desktop/chercio.icns  (10-entry Apple Icon Image via iconutil)
"""

from __future__ import annotations

import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB_DIR = ROOT / "assets" / "brand" / "web"
OUT_DIR = ROOT / "assets" / "brand" / "desktop"
MASTER_1024 = WEB_DIR / "chercio-app-icon-1024.png"


def resize_png(src: Path, dst: Path, size: int) -> None:
    if sys.platform == "darwin":
        subprocess.run(
            ["sips", "-z", str(size), str(size), str(src), "--out", str(dst)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    else:
        raise RuntimeError(f"Resizing {dst.name} to {size}px requires macOS `sips`.")


def write_ico(entries: list[tuple[int, bytes]], out_path: Path) -> None:
    """Pack PNG payloads into a standard Windows ICO container."""
    count = len(entries)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    directory = bytearray()
    payload = bytearray()
    for size, data in entries:
        w = 0 if size >= 256 else size
        h = 0 if size >= 256 else size
        directory.extend(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(data), offset))
        payload.extend(data)
        offset += len(data)
    out_path.write_bytes(header + bytes(directory) + bytes(payload))


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    if not MASTER_1024.is_file():
        raise FileNotFoundError(f"Missing master icon: {MASTER_1024}")

    with tempfile.TemporaryDirectory(prefix="chercio-icons-") as tmp:
        tmp_dir = Path(tmp)

        png_16 = WEB_DIR / "favicon-16.png"
        png_32 = WEB_DIR / "favicon-32.png"
        png_48 = WEB_DIR / "favicon-48.png"
        png_64 = WEB_DIR / "chercio-app-icon-64.png"
        png_256 = WEB_DIR / "chercio-app-icon-256.png"
        png_512 = WEB_DIR / "chercio-app-icon-512.png"

        png_24 = tmp_dir / "icon-24.png"
        png_128 = tmp_dir / "icon-128.png"
        resize_png(MASTER_1024, png_24, 24)
        resize_png(MASTER_1024, png_128, 128)

        # Build multi-resolution Windows ICO (16, 24, 32, 48, 64, 128, 256)
        ico_sources = [
            (16, png_16),
            (24, png_24),
            (32, png_32),
            (48, png_48),
            (64, png_64),
            (128, png_128),
            (256, png_256),
        ]
        ico_entries = [(sz, path.read_bytes()) for sz, path in ico_sources]
        ico_path = OUT_DIR / "chercio.ico"
        write_ico(ico_entries, ico_path)
        print(f"Wrote {ico_path} ({ico_path.stat().st_size} bytes, {len(ico_entries)} sizes)")

        # Build native macOS ICNS via iconutil
        if sys.platform == "darwin":
            iconset = tmp_dir / "Chercio.iconset"
            iconset.mkdir()
            icns_map = [
                ("icon_16x16.png", png_16),
                ("icon_16x16@2x.png", png_32),
                ("icon_32x32.png", png_32),
                ("icon_32x32@2x.png", png_64),
                ("icon_128x128.png", png_128),
                ("icon_128x128@2x.png", png_256),
                ("icon_256x256.png", png_256),
                ("icon_256x256@2x.png", png_512),
                ("icon_512x512.png", png_512),
                ("icon_512x512@2x.png", MASTER_1024),
            ]
            for name, src in icns_map:
                shutil.copy2(src, iconset / name)

            icns_path = OUT_DIR / "chercio.icns"
            subprocess.run(
                ["iconutil", "-c", "icns", str(iconset), "-o", str(icns_path)],
                check=True,
            )
            print(f"Wrote {icns_path} ({icns_path.stat().st_size} bytes)")
        else:
            print("Skipping chercio.icns (iconutil is only available on macOS).")


if __name__ == "__main__":
    main()
