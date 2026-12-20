"""Offline batch job. Supply authorized public ranked match IDs, one per line."""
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
ROLES = ("TOP", "JUNGLE", "MIDDLE", "BOTTOM", "UTILITY")
ROUTES = {"EUROPE": "EUW1 EUN1 TR1 RU ME1", "AMERICAS": "NA1 BR1 LA1 LA2",
          "ASIA": "KR JP1", "SEA": "OC1 PH2 SG2 TH2 TW2 VN2"}
CATALOG = Path(__file__).resolve().parents[2] / "assets/champions/16.24.1/catalog.json"
KEYS = {int(c["key"]) for c in json.loads(CATALOG.read_text()).values()}


def project(match, mid):
    """Retain just champion keys in lane order. Reject partial/remade games."""
    info = match["info"]
    if match["metadata"]["matchId"] != mid:
        raise ValueError("Mismatched match")
    if (info["queueId"] != 420 or info["mapId"] != 11 or info["gameType"] != "MATCHED_GAME"
            or not info["gameVersion"].startswith(PATCH + ".") or info["gameDuration"] < 600):
        return []
    players = info["participants"]
    if len(players) != 10 or len({p["championId"] for p in players}) != 10:
        return []
    lanes = {}
    for p in players:
        if p.get("gameEndedInEarlySurrender") or p["championId"] not in KEYS:
            return []
        lanes[p["teamId"], p["teamPosition"]] = p["championId"]
    ordered = [lanes.get((side, role)) for side in (100, 200) for role in ROLES]
    return ordered if all(ordered) else []


def connect(path):
    db = sqlite3.connect(path, timeout=60)
    db.executescript("""
        CREATE TABLE IF NOT EXISTS cache (digest TEXT PRIMARY KEY, picks TEXT);
        CREATE TABLE IF NOT EXISTS throttle (id INTEGER PRIMARY KEY, until REAL);
        INSERT OR IGNORE INTO throttle VALUES (1, 0);
    """)
    return db


def request(region, mid):
    token = os.environ.get("RIOT_API_KEY")
    if not token:
        raise SystemExit("Missing collector credential. No request sent.")
    conn = http.client.HTTPSConnection(region.lower()+".api.riotgames.com", timeout=20)
    try:
        conn.request("GET", "/lol/match/v5/matches/"+mid, headers={"X-Riot-Token": token})
        result = conn.getresponse()
        if result.status == 429:
            wait = result.getheader("Retry-After", "")
            return None, max(1, int(wait)) if wait.isdecimal() else 120
        if result.status != 200:
            raise SystemExit(f"Match-V5 returned HTTP {result.status}. Collection stopped.")
        return json.loads(result.read(4_000_000)), 0
    finally:
        conn.close()


def collect(db, region, mid, fetch=request, now=time.time, sleep=time.sleep):
    prefix, _, number = mid.partition("_")
    if prefix not in ROUTES[region].split() or not re.fullmatch("[1-9][0-9]{0,19}", number):
        raise ValueError("Invalid match ID or regional route")
    digest = hashlib.sha256((PATCH+":"+mid).encode()).hexdigest()
    for attempt in range(3):
        # Serialize processes sharing this cache. Hold the lock through the response
        # so a 429 also pauses other collectors. At most 97 calls per 120 seconds.
        with db:
            db.execute("BEGIN IMMEDIATE")
            row = db.execute("SELECT picks FROM cache WHERE digest=?", (digest,)).fetchone()
            if row:
                return json.loads(row[0])
            until = db.execute("SELECT until FROM throttle WHERE id=1").fetchone()[0]
            while (remaining := until - now()) > 0:
                sleep(remaining)
            try:
                payload, retry = fetch(region, mid)
                if not retry:
                    picks = project(payload, mid)
            except BaseException:
                db.execute("UPDATE throttle SET until=?", (now()+1.25,))
                db.commit()
                raise
            db.execute("UPDATE throttle SET until=?", (now()+max(1.25, retry),))
            if retry:
                continue
            db.execute("INSERT INTO cache VALUES (?,?)", (digest,json.dumps(picks)))
            return picks
    raise SystemExit("Rate limited. Cooldown saved, retry later.")


def export(path, region, samples):
    if not 100 <= len(samples) <= 1000000:
        raise ValueError("Need 100 to 1,000,000 valid matches. Previous pack retained.")
    counts = collections.Counter((key,i%5) for picks in samples for i,key in enumerate(picks))
    rows = [f"CHERCIO1 {PATCH} {region} {len(samples)}"]
    for key in sorted(KEYS):
        rows.append(" ".join(map(str,[key]+[counts[key,r] for r in range(5)])))
    body = ("\n".join(rows)+"\n").encode()
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(hashlib.sha256(body).hexdigest().encode()+b"\n"+body)
    if path.exists():
        backup = path.with_suffix(".previous")
        backup.write_bytes(path.read_bytes())
    tmp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("region",choices=ROUTES)
    parser.add_argument("ids",type=Path)
    args = parser.parse_args()
    root = Path.home()/".chercio"
    root.mkdir(mode=0o700, exist_ok=True)
    db = connect(root/"collector.sqlite")
    ids = dict.fromkeys(s.strip() for s in args.ids.read_text().splitlines() if s.strip())
    samples = [p for mid in ids if (p:=collect(db,args.region,mid))]
    export(root/"matches.pack",args.region,samples)
    print(f"Accepted {len(samples)} of {len(ids)} unique games")


if __name__ == "__main__":
    main()
