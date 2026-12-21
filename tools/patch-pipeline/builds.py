"""Offline Match-V5 role-aware core build aggregator (CHERCIO_BUILDS2).
Supply authorized public ranked match IDs or use --seed-ladder with RIOT_API_KEY."""
import argparse
import collections
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import sqlite3
import time

PATCH = "16.24"
ROUTES = {
    "EUROPE": "EUW1 EUN1 TR1 RU ME1",
    "AMERICAS": "NA1 BR1 LA1 LA2",
    "ASIA": "KR JP1",
    "SEA": "OC1 PH2 SG2 TH2 TW2 VN2",
}
PLATFORM_TO_REGION = {
    plat: region for region, plats in ROUTES.items() for plat in plats.split()
}
POSITIONS = {
    "TOP": 0,
    "JUNGLE": 1,
    "MIDDLE": 2,
    "MID": 2,
    "BOTTOM": 3,
    "BOT": 3,
    "UTILITY": 4,
    "SUPPORT": 4,
}
ROOT = Path(__file__).resolve().parents[2]
CHAMP_CATALOG = ROOT / "assets/champions/16.24.1/catalog.json"
ITEM_CATALOG = ROOT / "assets/items/16.24.1/catalog.json"
CHAMP_KEYS = {int(c["key"]) for c in json.loads(CHAMP_CATALOG.read_text()).values()}
BOOTS_EXCLUDED = {1001, 3006, 3008, 3009, 3020, 3047, 3111, 3158, 3168, 3170, 3171, 3173, 3174, 3175}
TIER2_BOOTS = BOOTS_EXCLUDED - {1001}


def load_valid_legendaries(item_catalog_path=ITEM_CATALOG):
    data = json.loads(Path(item_catalog_path).read_text())
    valid = set()
    for key_str, item in data.items():
        iid = int(key_str)
        if iid >= 10000 or iid in BOOTS_EXCLUDED:
            continue
        if not item.get("maps", {}).get("11"):
            continue
        gold = item.get("gold", {})
        if not gold.get("purchasable") or item.get("requiredChampion"):
            continue
        if int(gold.get("total", 0)) >= 2100 and not item.get("into"):
            valid.add(iid)
    return valid


def project_builds(match, mid, valid_legendaries):
    """Extract (champion_id, role_idx, keystone_id, sec_tree_id, [item1, item2, item3], boots, win)."""
    info = match["info"]
    if match["metadata"]["matchId"] != mid:
        raise ValueError("Mismatched match")
    if (
        info["queueId"] != 420
        or info["mapId"] != 11
        or info["gameType"] != "MATCHED_GAME"
        or not info["gameVersion"].startswith(PATCH + ".")
        or info["gameDuration"] < 900
    ):
        return []
    players = info["participants"]
    if len(players) != 10:
        return []
    records = []
    for p in players:
        if p.get("gameEndedInEarlySurrender"):
            return []
        cid = int(p.get("championId", 0))
        if cid not in CHAMP_KEYS:
            return []
        raw_pos = (p.get("teamPosition") or p.get("individualPosition") or "").upper()
        role_idx = POSITIONS.get(raw_pos)
        if role_idx is None:
            continue
        keystone = 0
        sec_tree = 0
        styles = p.get("perks", {}).get("styles", [])
        if styles and styles[0].get("selections"):
            keystone = int(styles[0]["selections"][0].get("perk", 0))
        if len(styles) >= 2:
            sec_tree = int(styles[1].get("style", 0))
        legendaries = []
        boots = 0
        for slot in range(6):
            iid = int(p.get(f"item{slot}", 0))
            if iid in TIER2_BOOTS and boots == 0:
                boots = iid
            elif iid in valid_legendaries and iid not in legendaries:
                legendaries.append(iid)
        if len(legendaries) >= 2:
            third = legendaries[2] if len(legendaries) >= 3 else 0
            won = 1 if p.get("win") else 0
            records.append([cid, role_idx, keystone, sec_tree, legendaries[:2] + [third], boots, won])
    return records


def connect(path):
    db = sqlite3.connect(path, timeout=60)
    db.executescript(
        """
        CREATE TABLE IF NOT EXISTS build_cache (digest TEXT PRIMARY KEY, payload TEXT);
        CREATE TABLE IF NOT EXISTS throttle (id INTEGER PRIMARY KEY, until REAL);
        INSERT OR IGNORE INTO throttle VALUES (1, 0);
        """
    )
    return db


def _api_get(host, path):
    token = os.environ.get("RIOT_API_KEY")
    if not token:
        raise SystemExit("Missing collector credential. No request sent.")
    conn = http.client.HTTPSConnection(host, timeout=20)
    try:
        conn.request("GET", path, headers={"X-Riot-Token": token})
        result = conn.getresponse()
        if result.status == 429:
            wait = result.getheader("Retry-After", "")
            return None, max(1, int(wait)) if wait.isdecimal() else 120
        if result.status != 200:
            raise SystemExit(f"Riot API {host}{path} returned HTTP {result.status}. Stopped.")
        return json.loads(result.read(4_000_000)), 0
    finally:
        conn.close()


def request(region, mid):
    return _api_get(region.lower() + ".api.riotgames.com", "/lol/match/v5/matches/" + mid)


def _throttled_get(db, host, path, now=time.time, sleep=time.sleep):
    for _ in range(3):
        with db:
            db.execute("BEGIN IMMEDIATE")
            until = db.execute("SELECT until FROM throttle WHERE id=1").fetchone()[0]
            while (remaining := until - now()) > 0:
                sleep(remaining)
            try:
                payload, retry = _api_get(host, path)
            except BaseException:
                db.execute("UPDATE throttle SET until=?", (now() + 1.25,))
                db.commit()
                raise
            db.execute("UPDATE throttle SET until=?", (now() + max(1.25, retry),))
            if not retry:
                return payload
    raise SystemExit("Rate limited. Cooldown saved, retry later.")


def seed_ladder_match_ids(db, platform, max_matches):
    """Fetch public ranked solo match IDs from Challenger/Grandmaster entries via official Riot API."""
    region = PLATFORM_TO_REGION[platform]
    plat_host = platform.lower() + ".api.riotgames.com"
    reg_host = region.lower() + ".api.riotgames.com"
    puuids = []
    for endpoint in (
        "/lol/league/v4/challengerleagues/by-queue/RANKED_SOLO_5x5",
        "/lol/league/v4/grandmasterleagues/by-queue/RANKED_SOLO_5x5",
    ):
        league = _throttled_get(db, plat_host, endpoint)
        entries = sorted(league.get("entries", []), key=lambda e: e.get("leaguePoints", 0), reverse=True)
        for entry in entries:
            puuid = entry.get("puuid")
            if puuid and puuid not in puuids:
                puuids.append(puuid)
            if len(puuids) >= max(10, max_matches // 4):
                break
        if len(puuids) >= max(10, max_matches // 4):
            break
    seen = {}
    for puuid in puuids:
        mids = _throttled_get(
            db,
            reg_host,
            f"/lol/match/v5/matches/by-puuid/{puuid}/ids?queue=420&start=0&count=10",
        )
        for mid in mids:
            seen[mid] = None
            if len(seen) >= max_matches:
                return list(seen.keys())
    return list(seen.keys())


def collect(db, region, mid, valid_legendaries, fetch=request, now=time.time, sleep=time.sleep):
    prefix, _, number = mid.partition("_")
    if prefix not in ROUTES[region].split() or not re.fullmatch("[1-9][0-9]{0,19}", number):
        raise ValueError("Invalid match ID or regional route")
    digest = hashlib.sha256((PATCH + ":builds2:" + mid).encode()).hexdigest()
    for _ in range(3):
        with db:
            db.execute("BEGIN IMMEDIATE")
            row = db.execute("SELECT payload FROM build_cache WHERE digest=?", (digest,)).fetchone()
            if row:
                return json.loads(row[0])
            until = db.execute("SELECT until FROM throttle WHERE id=1").fetchone()[0]
            while (remaining := until - now()) > 0:
                sleep(remaining)
            try:
                payload, retry = fetch(region, mid)
                if not retry:
                    recs = project_builds(payload, mid, valid_legendaries)
            except BaseException:
                db.execute("UPDATE throttle SET until=?", (now() + 1.25,))
                db.commit()
                raise
            db.execute("UPDATE throttle SET until=?", (now() + max(1.25, retry),))
            if retry:
                continue
            db.execute("INSERT INTO build_cache VALUES (?,?)", (digest, json.dumps(recs)))
            return recs
    raise SystemExit("Rate limited. Cooldown saved, retry later.")


def export_builds(path, region, match_records):
    """Aggregate per-(champion, role) ordered cores and write SHA-256 verified CHERCIO_BUILDS2 pack."""
    if not match_records:
        raise ValueError("No valid build records to export.")
    games = collections.Counter()
    pair_weights = collections.defaultdict(collections.Counter)
    third_weights = collections.defaultdict(collections.Counter)
    boots_weights = collections.defaultdict(collections.Counter)
    keystone_weights = collections.defaultdict(collections.Counter)
    sec_tree_weights = collections.defaultdict(collections.Counter)

    for recs in match_records:
        for cid, role_idx, keystone, sec_tree, items, boots, won in recs:
            key = (cid, role_idx)
            # Mild internal weighting to break ties in favor of winning cores (no win-rate uplift claims).
            w = 1.0 + 0.25 * won
            games[key] += 1
            pair_weights[key][(items[0], items[1])] += w
            if items[2] > 0:
                third_weights[key][items[2]] += w
            if boots > 0:
                boots_weights[key][boots] += w
            if keystone > 0:
                keystone_weights[key][keystone] += w
            if sec_tree > 0:
                sec_tree_weights[key][sec_tree] += w

    rows = [f"CHERCIO_BUILDS2 {PATCH} {region} {len(match_records)}"]
    for cid, role_idx in sorted(games):
        key = (cid, role_idx)
        (item1, item2), _ = pair_weights[key].most_common(1)[0]
        item3 = third_weights[key].most_common(1)[0][0] if third_weights[key] else 0
        boots = boots_weights[key].most_common(1)[0][0] if boots_weights[key] else 0
        keystone = keystone_weights[key].most_common(1)[0][0] if keystone_weights[key] else 0
        sec_tree = sec_tree_weights[key].most_common(1)[0][0] if sec_tree_weights[key] else 0
        rows.append(
            f"{cid} {role_idx} {games[key]} {item1} {item2} {item3} {boots} {keystone} {sec_tree}"
        )
    body = ("\n".join(rows) + "\n").encode()
    path = Path(path)
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(hashlib.sha256(body).hexdigest().encode() + b"\n" + body)
    if path.exists():
        path.with_suffix(".previous").write_bytes(path.read_bytes())
    tmp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("region", choices=ROUTES)
    parser.add_argument("ids", type=Path, nargs="?", help="File containing Match-V5 IDs")
    parser.add_argument(
        "--seed-ladder",
        action="store_true",
        help="Seed ranked solo match IDs from Challenger/Grandmaster entries via official Riot API",
    )
    parser.add_argument("--platform", choices=sorted(PLATFORM_TO_REGION), default="EUW1")
    parser.add_argument("--max-matches", type=int, default=200)
    args = parser.parse_args()
    valid = load_valid_legendaries()
    root = Path.home() / ".chercio"
    root.mkdir(mode=0o700, exist_ok=True)
    db = connect(root / "collector.sqlite")
    if args.seed_ladder:
        if PLATFORM_TO_REGION[args.platform] != args.region:
            raise SystemExit(f"Platform {args.platform} does not belong to region {args.region}.")
        raw_ids = seed_ladder_match_ids(db, args.platform, max(20, args.max_matches))
    elif args.ids is not None:
        raw_ids = [s.strip() for s in args.ids.read_text().splitlines() if s.strip()]
    else:
        raise SystemExit("Supply a match IDs file or pass --seed-ladder.")
    ids = dict.fromkeys(raw_ids)
    samples = [r for mid in ids if (r := collect(db, args.region, mid, valid))]
    if len(samples) < 20:
        raise SystemExit(f"Need at least 20 valid matches (got {len(samples)}). Previous pack kept.")
    export_builds(root / "builds.pack", args.region, samples)
    print(f"Exported role-aware CHERCIO_BUILDS2 pack from {len(samples)} of {len(ids)} unique games")


if __name__ == "__main__":
    main()
