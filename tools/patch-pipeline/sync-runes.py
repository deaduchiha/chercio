"""Sync the official Riot Data Dragon Runes Reforged catalog into Rust source."""
import json
from pathlib import Path
import subprocess

PATCH = "16.24.1"
ROOT = Path(__file__).resolve().parents[2] / "assets" / "runes" / PATCH
SOURCE = f"https://ddragon.leagueoflegends.com/cdn/{PATCH}/data/en_US/runesReforged.json"


def load_catalog():
    ROOT.mkdir(parents=True, exist_ok=True)
    cache = ROOT / "catalog.json"
    if cache.exists():
        return json.loads(cache.read_text())
    raw = subprocess.check_output(
        ["curl", "-fsS", "--max-time", "25", "--max-filesize", "2000000", SOURCE],
        text=True,
    )
    data = json.loads(raw)
    cache.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")
    return data


def main():
    trees = load_catalog()
    tree_rows = []
    rune_rows = []
    for tree in sorted(trees, key=lambda t: int(t["id"])):
        tid = int(tree["id"])
        tname = tree["name"].strip()
        ticon = tree["icon"].strip()
        tree_rows.append(f"    ({tid}, {json.dumps(tname)}, {json.dumps(ticon)}),")
        for row_idx, slot in enumerate(tree["slots"]):
            for rune in slot["runes"]:
                rid = int(rune["id"])
                rname = rune["name"].strip()
                ricon = rune["icon"].strip()
                rune_rows.append(
                    f"    ({rid}, {tid}, {row_idx}, {json.dumps(rname)}, {json.dumps(ricon)}),"
                )
    rune_rows.sort(key=lambda s: int(s.strip().lstrip("(").split(",")[0]))
    out = (
        "rune_trees! {\n"
        + "\n".join(tree_rows)
        + "\n}\n\nrunes! {\n"
        + "\n".join(rune_rows)
        + "\n}\n"
    )
    (ROOT / "runes.in").write_text(out)
    print(f"{PATCH}: {len(tree_rows)} trees, {len(rune_rows)} runes synced")


if __name__ == "__main__":
    main()
