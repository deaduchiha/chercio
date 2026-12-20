"""Generate one ordered, typed input for Rust and the GPUI portrait bundle."""
from pathlib import Path
import json
import re
import subprocess

PATCH = "16.24"
ROOT = Path(__file__).resolve().parents[2] / "assets/champions" / (PATCH + ".1")
PLUGIN = "rcp-fe-lol-champion-statistics"
SOURCE = f"https://raw.communitydragon.org/{PATCH}/plugins/{PLUGIN}/global/default/{PLUGIN}.js"
ROLES = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"]


def role_data():
    cache = ROOT / "roles.json"
    if cache.exists():
        return json.loads(cache.read_text())
    # Parse only the literal play-rate object. Never evaluate remote code.
    text = subprocess.check_output(["curl", "-fsS", "--max-time", "25", "--max-filesize",
                                    "1000000", SOURCE], text=True)
    start = re.search(r'\{"[A-Z]+":\{', text)
    if not start:
        raise ValueError("Missing role data")
    roles, _ = json.JSONDecoder().raw_decode(text[start.start():])
    if set(roles) != set(ROLES):
        raise ValueError("Unexpected positions")
    cache.write_text(json.dumps(roles, indent=2, sort_keys=True) + "\n")
    return roles


def main():
    roles = role_data()
    catalog = json.loads((ROOT / "catalog.json").read_text())
    names = json.loads((ROOT / "fa.json").read_text())
    rows = []
    for slug, c in sorted(catalog.items(), key=lambda pair: pair[1]["name"].lower()):
        rates = [round(100000 * roles[r].get(c["key"], 0)) for r in ROLES]
        if not re.fullmatch("[A-Za-z0-9]+", slug) or not any(rates) or not all(0 <= n <= 100000 for n in rates):
            raise ValueError(slug)
        fields = [int(c["key"]), slug, c["name"], names[slug], c["tags"], rates]
        rows.append("    (" + ", ".join(json.dumps(f, ensure_ascii=False) for f in fields) + "),")
    (ROOT / "roster.in").write_text("roster! {\n" + "\n".join(rows) + "\n}\n")
    print(f"{len(rows)} champions, {len(roles)} positions")


if __name__ == "__main__":
    main()
