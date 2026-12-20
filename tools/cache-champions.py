"""Populate the offline icon bundle from Riot Data Dragon. Run manually on patch changes."""
import re
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import time

PATCH = "16.24.1"
BASE = f"https://ddragon.leagueoflegends.com/cdn/{PATCH}"
ROOT = Path(__file__).resolve().parents[1] / "assets" / "champions" / PATCH


def fetch(url):
    # One request per 1.25s at most. Stop on any HTTP error.
    time.sleep(1.25)
    return subprocess.check_output(["curl", "--fail", "--silent", "--show-error",
                                    "--max-time", "25", "--max-filesize", "2000000", url])


def main():
    ROOT.mkdir(parents=True, exist_ok=True)
    index = ROOT / "manifest.json"
    previous = json.loads(index.read_text()) if index.exists() else {}
    assets = {}
    catalog_path = ROOT / "catalog.json"
    if not catalog_path.exists():
        data = json.loads(fetch(f"{BASE}/data/en_US/champion.json"))
        if data["version"] != PATCH:
            raise ValueError("Mismatched patch")
        fields = ("key","name","image","tags","stats","info")
        catalog_path.write_text(json.dumps({k:{f:v[f] for f in fields} for k,v in data["data"].items()},sort_keys=True,indent=2)+"\n")
    catalog = json.loads(catalog_path.read_text())
    updated = False
    for name in catalog:
        if not re.fullmatch("[A-Za-z0-9]+",name):
            raise ValueError("Invalid champion slug")
        path = ROOT / f"{name}.png"
        digest = previous.get(name, {}).get("sha256")
        if path.exists() and hashlib.sha256(path.read_bytes()).hexdigest() == digest:
            assets[name] = previous[name]
            continue
        updated = True
        champion = catalog[name]
        if champion["image"]["full"] != path.name:
            raise ValueError(f"Unexpected image for {name}")
        data = fetch(f"{BASE}/img/champion/{path.name}")
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or len(data) < 1024:
            raise ValueError(f"Invalid PNG for {name}")
        with tempfile.NamedTemporaryFile(dir=ROOT, delete=False) as tmp:
            tmp.write(data)
        Path(tmp.name).chmod(0o644)
        Path(tmp.name).replace(path)
        assets[name] = {"key": int(champion["key"]), "sha256": hashlib.sha256(data).hexdigest()}
        previous.update(assets)
        temp = index.with_suffix(".tmp")
        temp.write_text(json.dumps(previous, indent=2, sort_keys=True) + "\n")
        temp.replace(index)
    print(f"{PATCH}: {len(assets)} icons verified, cache {'hit' if not updated else 'updated'}")


if __name__ == "__main__":
    main()
