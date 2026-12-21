"""Sync the official Riot Data Dragon Summoner's Rift item catalog into Rust source."""
import json
from pathlib import Path
import subprocess

PATCH = "16.24.1"
ROOT = Path(__file__).resolve().parents[2] / "assets" / "items" / PATCH
SOURCE = f"https://ddragon.leagueoflegends.com/cdn/{PATCH}/data/en_US/item.json"


def load_catalog():
    ROOT.mkdir(parents=True, exist_ok=True)
    cache = ROOT / "catalog.json"
    if cache.exists():
        return json.loads(cache.read_text())
    raw = subprocess.check_output(
        ["curl", "-fsS", "--max-time", "25", "--max-filesize", "4000000", SOURCE],
        text=True,
    )
    doc = json.loads(raw)
    if doc.get("version") != PATCH:
        raise ValueError(f"Mismatched Data Dragon version: {doc.get('version')}")
    data = doc["data"]
    cache.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")
    return data


def main():
    catalog = load_catalog()
    rows = []
    for key_str, item in sorted(catalog.items(), key=lambda kv: int(kv[0])):
        item_id = int(key_str)
        if item_id >= 10000:
            continue
        if not item.get("maps", {}).get("11"):
            continue
        gold = item.get("gold", {})
        if not gold.get("purchasable"):
            continue
        if item.get("requiredChampion"):
            continue
        name = item["name"].strip()
        total = int(gold.get("total", 0))
        if not name or total < 0 or total > 10000:
            raise ValueError(f"Invalid item entry: {key_str} {name} {total}")
        rows.append(f"    ({item_id}, {json.dumps(name)}, {total}),")
    (ROOT / "items.in").write_text("items! {\n" + "\n".join(rows) + "\n}\n")
    print(f"{PATCH}: {len(rows)} Summoner's Rift items synced")


if __name__ == "__main__":
    main()
