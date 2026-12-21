# Chercio Riot Proxy (Cloudflare Worker)

Server-side proxy for Chercio's lazy **Player Lookup** page. It keeps the Riot API key strictly off the desktop binary, performs two-phase match loading (profile + IDs first, then lazy batches of up to 5 matches), trims Match-V5 payloads to compact summaries, and caches completed matches permanently at the edge.

## Security notice

Never commit a Riot API key. If a key was ever pasted into chat, logs, or source control, **rotate/regenerate it immediately** in the [Riot Developer Portal](https://developer.riotgames.com/) before configuring this Worker.

## Setup

```sh
cd services/riot-proxy
npm run types
npm test
```

### Local development

Create `services/riot-proxy/.dev.vars` (git-ignored):

```env
RIOT_API_KEY=your-rotated-riot-api-key
```

Run locally:

```sh
npm run dev
```

Point the desktop app to the local Worker:

```sh
CHERCIO_API_URL=http://127.0.0.1:8787 cargo run --locked -p chercio
```

### Production deploy

```sh
wrangler secret put RIOT_API_KEY
npm run deploy
```

Then launch Chercio with:

```sh
CHERCIO_API_URL=https://chercio-riot-proxy.<your-subdomain>.workers.dev cargo run --locked -p chercio
```

## Endpoints

| Route | Purpose | Cache |
|---|---|---|
| `GET /api/v1/health` | Readiness probe | None |
| `GET /api/v1/player?platform=EUW1&name=Name&tag=TAG[&refresh=1]` | Phase 1: Account-V1 + Summoner-V4 + League-V4 + up to 20 Match-V5 IDs | Edge, 120s |
| `GET /api/v1/matches?regional=europe&puuid=...&ids=ID1,ID2` | Phase 2: Hydrate up to 5 trimmed Match-V5 summaries per call | Edge, immutable (1 year) |

Supported platforms: `EUW1`, `ME1`, `EUN1`, `TR1`, `RU`, `NA1`, `BR1`, `LA1`, `LA2`, `KR`, `JP1`, `OC1`, `SG2`, `TW2`, `VN2`.
