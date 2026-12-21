#!/usr/bin/env python3
"""Generate a machine-readable release-manifest.json for Chercio releases.

Derives the League patch version and champion count directly from
assets/champions/<patch>/catalog.json and collects filenames, byte sizes,
SHA-256 digests, and download URLs for every release asset.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import sys

ASSET_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("macosArm64Dmg", re.compile(r"-macos-arm64\.dmg$", re.IGNORECASE)),
    ("macosArm64Zip", re.compile(r"-macos-arm64\.zip$", re.IGNORECASE)),
    ("macosX64Dmg", re.compile(r"-macos-x64\.dmg$", re.IGNORECASE)),
    ("macosX64Zip", re.compile(r"-macos-x64\.zip$", re.IGNORECASE)),
    ("windowsSetup", re.compile(r"-windows-x64-setup\.exe$", re.IGNORECASE)),
    ("windowsZip", re.compile(r"-windows-x64\.zip$", re.IGNORECASE)),
    ("checksums", re.compile(r"^SHA256SUMS\.txt$", re.IGNORECASE)),
]

SHA256_LINE_RE = re.compile(r"^([a-fA-F0-9]{64})\s+\*?(.+?)\s*$")
PATCH_DIR_RE = re.compile(r"^\d+(?:\.\d+)+$")


def detect_patch_and_champion_count(repo_root: Path) -> tuple[str, int]:
    champions_dir = repo_root / "assets" / "champions"
    if not champions_dir.is_dir():
        raise FileNotFoundError(f"Champions directory not found: {champions_dir}")

    candidates: list[tuple[tuple[int, ...], str, Path]] = []
    for entry in champions_dir.iterdir():
        if not entry.is_dir():
            continue
        if not PATCH_DIR_RE.match(entry.name):
            continue
        catalog_path = entry / "catalog.json"
        if not catalog_path.is_file():
            continue
        version_tuple = tuple(int(part) for part in entry.name.split("."))
        candidates.append((version_tuple, entry.name, catalog_path))

    if not candidates:
        raise ValueError(f"No valid patch catalog.json found under {champions_dir}")

    candidates.sort(key=lambda item: item[0])
    _, patch, catalog_path = candidates[-1]

    catalog = json.loads(catalog_path.read_text(encoding="utf-8"))
    if not isinstance(catalog, (dict, list)):
        raise ValueError(f"Unexpected catalog.json format in {catalog_path}")

    return patch, len(catalog)


def parse_checksums_file(path: Path) -> dict[str, str]:
    digests: dict[str, str] = {}
    if not path.is_file():
        return digests
    for line in path.read_text(encoding="utf-8").splitlines():
        match = SHA256_LINE_RE.match(line.strip())
        if not match:
            continue
        digest, raw_name = match.group(1).lower(), match.group(2)
        digests[Path(raw_name).name] = digest
    return digests


def compute_sha256(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def build_manifest(
    *,
    tag: str,
    repo: str,
    assets_dir: Path,
    repo_root: Path,
    published_at: str | None = None,
    strict: bool = False,
) -> dict[str, object]:
    clean_tag = tag.strip()
    if not clean_tag:
        raise ValueError("--tag must not be empty")
    version = clean_tag.lstrip("vV")
    patch, champion_count = detect_patch_and_champion_count(repo_root)

    if not assets_dir.is_dir():
        raise FileNotFoundError(f"Assets directory not found: {assets_dir}")

    if published_at is None:
        published_at = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    files = sorted(p for p in assets_dir.iterdir() if p.is_file())
    checksums = parse_checksums_file(assets_dir / "SHA256SUMS.txt")
    base_download_url = f"https://github.com/{repo}/releases/download/{clean_tag}"

    assets_map: dict[str, dict[str, object]] = {}
    missing: list[str] = []

    for key, pattern in ASSET_PATTERNS:
        matched = next((p for p in files if pattern.search(p.name)), None)
        if matched is None:
            missing.append(key)
            continue
        digest = checksums.get(matched.name) or compute_sha256(matched)
        assets_map[key] = {
            "name": matched.name,
            "url": f"{base_download_url}/{matched.name}",
            "size": matched.stat().st_size,
            "sha256": digest,
        }

    if strict and missing:
        raise ValueError(f"Missing required release assets: {', '.join(missing)}")

    return {
        "schema": 1,
        "tag": clean_tag,
        "version": version,
        "publishedAt": published_at,
        "patch": patch,
        "championCount": champion_count,
        "releaseUrl": f"https://github.com/{repo}/releases/tag/{clean_tag}",
        "assets": assets_map,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", required=True, help="Release git tag (e.g. v0.1.0)")
    parser.add_argument(
        "--assets-dir",
        required=True,
        type=Path,
        help="Directory containing built release assets and SHA256SUMS.txt",
    )
    parser.add_argument(
        "--repo",
        default="deaduchiha/chercio",
        help="GitHub repository slug (default: deaduchiha/chercio)",
    )
    parser.add_argument(
        "--repo-root",
        default=Path("."),
        type=Path,
        help="Repository root containing assets/champions/ (default: .)",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="Output path (default: <assets-dir>/release-manifest.json)",
    )
    parser.add_argument(
        "--published-at",
        default=None,
        help="ISO-8601 UTC timestamp (default: current UTC time)",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Exit non-zero if any of the 7 expected release assets is missing",
    )
    parser.add_argument(
        "--github-output",
        type=Path,
        default=None,
        help="Optional path to append patch/champion_count outputs for GitHub Actions",
    )
    args = parser.parse_args(argv)

    manifest = build_manifest(
        tag=args.tag,
        repo=args.repo,
        assets_dir=args.assets_dir,
        repo_root=args.repo_root,
        published_at=args.published_at,
        strict=args.strict,
    )

    out_path = args.out or (args.assets_dir / "release-manifest.json")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

    patch = manifest["patch"]
    champion_count = manifest["championCount"]

    if args.github_output is not None:
        with args.github_output.open("a", encoding="utf-8") as handle:
            handle.write(f"patch={patch}\n")
            handle.write(f"champion_count={champion_count}\n")

    print(f"patch={patch}")
    print(f"champion_count={champion_count}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
