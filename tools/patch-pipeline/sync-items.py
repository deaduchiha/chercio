"""Sync the official Riot Data Dragon Summoner's Rift item catalog into Rust source."""
import json
from pathlib import Path
import re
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


def _clamp_u16(val):
    return max(0, min(65535, int(round(val))))


def _clamp_u8(val):
    return max(0, min(255, int(round(val))))


def parse_item_stats(item):
    """Extract structured patch stats from Data Dragon stats dict + <stats> HTML."""
    st = item.get("stats", {}) or {}
    ad = float(st.get("FlatPhysicalDamageMod", 0))
    ap = float(st.get("FlatMagicDamageMod", 0))
    as_pct = float(st.get("PercentAttackSpeedMod", 0)) * 100.0
    crit = float(st.get("FlatCritChanceMod", 0)) * 100.0
    hp = float(st.get("FlatHPPoolMod", 0))
    armor = float(st.get("FlatArmorMod", 0))
    mr = float(st.get("FlatSpellBlockMod", 0))
    mana = float(st.get("FlatMPPoolMod", 0))
    ms_pct = float(st.get("PercentMovementSpeedMod", 0)) * 100.0
    vamp_pct = float(st.get("PercentLifeStealMod", 0)) * 100.0
    lethality = 0.0
    armor_pen = 0.0
    magic_pen_pct = 0.0
    magic_pen_flat = 0.0
    haste = 0.0
    hsp_pct = 0.0
    omnivamp = 0.0
    lifesteal_html = 0.0

    desc = item.get("description", "") or ""
    m = re.search(r"<stats>(.*?)</stats>", desc, re.S)
    if m:
        for raw_val, raw_lbl in re.findall(r"<attention>([^<]+)</attention>\s*([^<]+)", m.group(1)):
            sval = raw_val.strip()
            is_pct = sval.endswith("%")
            num_s = sval.rstrip("%").strip()
            try:
                num = float(num_s)
            except ValueError:
                continue
            lbl = raw_lbl.strip()
            if lbl == "Attack Damage" and ad == 0:
                ad = num
            elif lbl == "Ability Power" and ap == 0:
                ap = num
            elif lbl == "Attack Speed" and as_pct == 0:
                as_pct = num
            elif lbl == "Critical Strike Chance" and crit == 0:
                crit = num
            elif lbl == "Health" and hp == 0:
                hp = num
            elif lbl == "Armor" and armor == 0:
                armor = num
            elif lbl == "Magic Resist" and mr == 0:
                mr = num
            elif lbl == "Mana" and mana == 0:
                mana = num
            elif lbl == "Move Speed" and is_pct and ms_pct == 0:
                ms_pct = num
            elif lbl == "Lethality":
                lethality = max(lethality, num)
            elif lbl == "Armor Penetration" and is_pct:
                armor_pen = max(armor_pen, num)
            elif lbl == "Magic Penetration":
                if is_pct:
                    magic_pen_pct = max(magic_pen_pct, num)
                else:
                    magic_pen_flat = max(magic_pen_flat, num)
            elif lbl == "Ability Haste":
                haste = max(haste, num)
            elif lbl == "Heal and Shield Power":
                hsp_pct = max(hsp_pct, num)
            elif lbl == "Omnivamp":
                omnivamp = max(omnivamp, num)
            elif lbl == "Life Steal":
                lifesteal_html = max(lifesteal_html, num)

    total_vamp = max(vamp_pct, omnivamp, lifesteal_html)
    if omnivamp > 0 and lifesteal_html > 0:
        total_vamp = omnivamp + lifesteal_html

    return (
        _clamp_u16(ad),
        _clamp_u16(ap),
        _clamp_u8(as_pct),
        _clamp_u8(crit),
        _clamp_u8(lethality),
        _clamp_u8(armor_pen),
        _clamp_u8(magic_pen_pct),
        _clamp_u8(magic_pen_flat),
        _clamp_u8(haste),
        _clamp_u16(hp),
        _clamp_u16(armor),
        _clamp_u16(mr),
        _clamp_u16(mana),
        _clamp_u8(ms_pct),
        _clamp_u8(hsp_pct),
        _clamp_u8(total_vamp),
    )


def main():
    catalog = load_catalog()
    rows = []
    stat_rows = []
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
        vals = ", ".join(str(v) for v in parse_item_stats(item))
        stat_rows.append(f"    ({item_id}, {vals}),")
    (ROOT / "items.in").write_text("items! {\n" + "\n".join(rows) + "\n}\n")
    (ROOT / "item_stats.in").write_text("item_stats! {\n" + "\n".join(stat_rows) + "\n}\n")
    print(f"{PATCH}: {len(rows)} Summoner's Rift items + stats synced")


if __name__ == "__main__":
    main()
