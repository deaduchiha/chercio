# Champion and role data

The desktop runs offline. No key belongs in the binary, settings, source tree, match list or logs.

## Bundled snapshot

- [Data Dragon 16.24.1](https://ddragon.leagueoflegends.com/cdn/16.24.1/data/en_US/champion.json) supplies champion IDs, English names, class tags and icon references. The Persian names are local transliterations and need native review.
- The [16.24 champion statistics plugin](https://raw.communitydragon.org/16.24/plugins/rcp-fe-lol-champion-statistics/global/default/rcp-fe-lol-champion-statistics.js) is a third-party mirror of game data. The generator parses the play-rate object as JSON without running the script. Its coverage is partial by role. Region, rank, time window and sample counts are unknown. Missing entries mean unavailable evidence.
- Run `python3 tools/cache-champions.py` and `python3 tools/patch-pipeline/roster.py` from the checkout. The first command verifies the local PNG hashes, fetching missing assets sequentially. The second regenerates the shared Rust roster input. Both reuse patch-specific caches. For a new patch review all version constants, translations, pack checks and source formats together. Never silently mix patches.

## Ranking

Filter picked and banned champions. Use only champions with a published rate for the selected role or at least ten imported observations there. Manual editing allows any champion in any slot. The ranking weight is 200 times the role share as a fraction plus observed Match-V5 picks. This is equivalent for ordering to smoothing role counts with 200 prior observations. The prior weight is a design choice.

Multiply the weight by 1.15 when the candidate's primary class is missing from the other four allies. This heuristic rewards class variety. It has no measured relationship to win probability. Ties use numeric Riot ID. Opposing picks remove available choices. No matchup, rank-specific advantage or causal uplift is inferred.

## Optional Match-V5 collection

Use a private operator environment with an authorized [Riot developer application](https://developer.riotgames.com/docs/portal). Configure the collector's RIOT_API_KEY through an external secret manager. Rotate any exposed credential first. Never send a key in chat or put it in a command argument. Keep match lists and the cache private. The desktop never reads that variable.

Supply a text file outside the repository containing authorized public match IDs, one per line. Use a single [regional route](https://developer.riotgames.com/docs/lol#routing-values). Select a documented, representative sampling window. A convenience sample can bias the rankings. The collector does not discover players or fetch hidden data.

```sh
python3 tools/patch-pipeline/matches.py EUROPE /path/to/authorized-match-ids.txt
```

The [Match-V5](https://developer.riotgames.com/apis#match-v5) job uses the regional match detail endpoint. It requires patch 16.24 ranked solo/duo queue 420 on map 11, matched games of at least ten minutes, ten distinct champions, both teams with all positions, and no early surrender. Only champion keys by role are retained. The encrypted transport response is processed in memory. Raw match payloads and player identifiers are never written to the cache.

One collector per key is recommended. Processes sharing the same SQLite file serialize requests. Waiting at least 1.25 seconds after responses stays below 20 requests per second and 100 per 120 seconds. HTTP 429 pauses follow Retry-After with a 120-second default, up to three attempts. Other errors stop the job. Rerun with the same list to resume. Other machines or tools using the same key can consume quota independently.

The private cache at `~/.chercio/collector.sqlite` stores patch-specific digests of match IDs, filtered champion arrays and cooldown state. Remove it when the cohort is no longer needed, after any cooldown. A new run aggregates only the deduplicated IDs supplied in that run. Fewer than 100 eligible games leaves the prior pack intact.

On success the job atomically installs `~/.chercio/matches.pack` alongside a previous copy. Restart Chercio to load it. The footer shows Match-V5, region and game count. The desktop validates SHA-256, size, patch, champion coverage, role totals and counts. Invalid packs fall back to the previous valid copy and then bundled data. This checksum detects corruption only. Packs are local and unsigned. Do not distribute them as authenticated releases.

Run `python3 -B tools/patch-pipeline/test-matches.py` to test the collector with synthetic responses without a credential.
