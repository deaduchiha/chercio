import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

SCRIPT_PATH = Path(__file__).with_name("generate-release-manifest.py")
SPEC = importlib.util.spec_from_file_location("generate_release_manifest", SCRIPT_PATH)
assert SPEC is not None and SPEC.loader is not None
mod = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(mod)

REPO_ROOT = Path(__file__).resolve().parents[1]

EXPECTED_ASSETS = [
    "Chercio-0.1.0-macos-arm64.dmg",
    "Chercio-0.1.0-macos-arm64.zip",
    "Chercio-0.1.0-macos-x64.dmg",
    "Chercio-0.1.0-macos-x64.zip",
    "Chercio-0.1.0-windows-x64-setup.exe",
    "Chercio-0.1.0-windows-x64.zip",
]


class ReleaseManifestTests(unittest.TestCase):
    def _populate_assets(self, directory: Path, include_all: bool = True) -> dict[str, str]:
        hashes: dict[str, str] = {}
        names = EXPECTED_ASSETS if include_all else EXPECTED_ASSETS[:-1]
        lines = []
        for name in names:
            content = f"binary-content:{name}".encode("utf-8")
            (directory / name).write_bytes(content)
            digest = hashlib.sha256(content).hexdigest()
            hashes[name] = digest
            lines.append(f"{digest}  {name}")
        checksum_bytes = ("\n".join(lines) + "\n").encode("utf-8")
        (directory / "SHA256SUMS.txt").write_bytes(checksum_bytes)
        hashes["SHA256SUMS.txt"] = hashlib.sha256(checksum_bytes).hexdigest()
        return hashes

    def test_generates_manifest_from_real_repo_catalog(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            assets_dir = Path(tmp) / "release-assets"
            assets_dir.mkdir()
            hashes = self._populate_assets(assets_dir, include_all=True)

            manifest = mod.build_manifest(
                tag="v0.1.0",
                repo="deaduchiha/chercio",
                assets_dir=assets_dir,
                repo_root=REPO_ROOT,
                published_at="2026-12-21T16:05:49Z",
                strict=True,
            )

            self.assertEqual(manifest["schema"], 1)
            self.assertEqual(manifest["tag"], "v0.1.0")
            self.assertEqual(manifest["version"], "0.1.0")
            self.assertEqual(manifest["publishedAt"], "2026-12-21T16:05:49Z")
            self.assertEqual(manifest["patch"], "16.24.1")
            self.assertEqual(manifest["championCount"], 173)
            self.assertEqual(
                manifest["releaseUrl"],
                "https://github.com/deaduchiha/chercio/releases/tag/v0.1.0",
            )

            assets = manifest["assets"]
            assert isinstance(assets, dict)
            self.assertEqual(
                set(assets.keys()),
                {
                    "macosArm64Dmg",
                    "macosArm64Zip",
                    "macosX64Dmg",
                    "macosX64Zip",
                    "windowsSetup",
                    "windowsZip",
                    "checksums",
                },
            )
            for entry in assets.values():
                name = entry["name"]
                self.assertEqual(entry["sha256"], hashes[name])
                self.assertEqual(
                    entry["url"],
                    f"https://github.com/deaduchiha/chercio/releases/download/v0.1.0/{name}",
                )
                self.assertGreater(entry["size"], 0)

    def test_strict_mode_fails_when_asset_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            assets_dir = Path(tmp) / "release-assets"
            assets_dir.mkdir()
            self._populate_assets(assets_dir, include_all=False)

            with self.assertRaises(ValueError):
                mod.build_manifest(
                    tag="v0.1.0",
                    repo="deaduchiha/chercio",
                    assets_dir=assets_dir,
                    repo_root=REPO_ROOT,
                    strict=True,
                )

    def test_cli_writes_manifest_and_github_output(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            assets_dir = Path(tmp) / "release-assets"
            assets_dir.mkdir()
            self._populate_assets(assets_dir, include_all=True)
            out_path = assets_dir / "release-manifest.json"
            gh_output = Path(tmp) / "github_output.txt"

            exit_code = mod.main(
                [
                    "--tag",
                    "v0.2.0",
                    "--repo",
                    "deaduchiha/chercio",
                    "--assets-dir",
                    str(assets_dir),
                    "--repo-root",
                    str(REPO_ROOT),
                    "--out",
                    str(out_path),
                    "--github-output",
                    str(gh_output),
                    "--strict",
                ]
            )
            self.assertEqual(exit_code, 0)
            written = json.loads(out_path.read_text(encoding="utf-8"))
            self.assertEqual(written["tag"], "v0.2.0")
            self.assertEqual(written["version"], "0.2.0")
            self.assertEqual(
                gh_output.read_text(encoding="utf-8"),
                "patch=16.24.1\nchampion_count=173\n",
            )


if __name__ == "__main__":
    unittest.main()
