export type WorkerEnv = Env & {
  readonly RIOT_API_KEY?: string;
};

type RegionalRoute = "americas" | "europe" | "asia" | "sea";

const PLATFORM_REGIONS: Record<string, RegionalRoute> = {
  NA1: "americas",
  BR1: "americas",
  LA1: "americas",
  LA2: "americas",
  EUW1: "europe",
  EUN1: "europe",
  TR1: "europe",
  RU: "europe",
  ME1: "europe",
  KR: "asia",
  JP1: "asia",
  OC1: "sea",
  SG2: "sea",
  TW2: "sea",
  VN2: "sea",
};

const VALID_REGIONALS = new Set<RegionalRoute>(["americas", "europe", "asia", "sea"]);
const MATCH_ID_RE = /^[A-Z0-9]+_[0-9]+$/;
const PROFILE_ICON_ID_RE = /^[0-9]{1,6}$/;
const FALLBACK_DDRAGON_VERSION = "16.24.1";
const DDRAGON_VERSION_RE = /^[0-9]+\.[0-9]+\.[0-9]+$/;
let cachedDdragonVersion: { value: string; expiresAt: number } | null = null;

interface RiotAccount {
  puuid?: string;
  gameName?: string;
  tagLine?: string;
}

interface RiotSummoner {
  summonerLevel?: number;
  profileIconId?: number;
}

interface RiotLeagueEntry {
  queueType?: string;
  tier?: string;
  rank?: string;
  leaguePoints?: number;
  wins?: number;
  losses?: number;
}

interface RiotParticipant {
  puuid?: string;
  teamId?: number;
  win?: boolean;
  riotIdGameName?: string;
  riotIdTagline?: string;
  summonerName?: string;
  champLevel?: number;
  championId?: number;
  championName?: string;
  teamPosition?: string;
  individualPosition?: string;
  kills?: number;
  deaths?: number;
  assists?: number;
  totalMinionsKilled?: number;
  neutralMinionsKilled?: number;
  visionScore?: number;
  totalDamageDealtToChampions?: number;
  totalDamageTaken?: number;
  goldEarned?: number;
  gameEndedInEarlySurrender?: boolean;
  item0?: number;
  item1?: number;
  item2?: number;
  item3?: number;
  item4?: number;
  item5?: number;
  perks?: {
    styles?: Array<{
      style?: number;
      selections?: Array<{ perk?: number }>;
    }>;
  };
}

interface RiotLeagueList {
  entries?: Array<{
    puuid?: string;
    leaguePoints?: number;
  }>;
}

interface RiotTeamObjective {
  kills?: number;
}

interface RiotTeam {
  teamId?: number;
  win?: boolean;
  objectives?: {
    baron?: RiotTeamObjective;
    dragon?: RiotTeamObjective;
    tower?: RiotTeamObjective;
  };
}

interface RiotMatch {
  metadata?: { matchId?: string };
  info?: {
    queueId?: number;
    mapId?: number;
    gameVersion?: string;
    gameEndTimestamp?: number;
    gameStartTimestamp?: number;
    gameDuration?: number;
    teams?: RiotTeam[];
    participants?: RiotParticipant[];
  };
}

export interface RankSummary {
  tier: string;
  rank: string;
  lp: number;
  wins: number;
  losses: number;
}

export interface PlayerSummary {
  platform: string;
  regional: RegionalRoute;
  puuid: string;
  gameName: string;
  tagLine: string;
  summonerLevel: number;
  profileIconId: number;
  solo: RankSummary | null;
  flex: RankSummary | null;
  matchIds: string[];
  fetchedAt: number;
}

export interface TeamObjectives {
  kills: number;
  gold: number;
  towers: number;
  dragons: number;
  barons: number;
}

export interface MatchParticipant {
  teamId: number;
  win: boolean;
  gameName: string;
  tagLine: string;
  championId: number;
  championName: string;
  champLevel: number;
  position: string;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  vision: number;
  damage: number;
  damageTaken: number;
  gold: number;
  items: number[];
  isMe: boolean;
}

export interface MatchSummary {
  id: string;
  queueId: number;
  gameEndMs: number;
  durationSecs: number;
  win: boolean;
  remake: boolean;
  championId: number;
  championName: string;
  position: string;
  kills: number;
  deaths: number;
  assists: number;
  cs: number;
  vision: number;
  damageDealt: number;
  maxDamage: number;
  damageShare: number;
  killParticipation: number;
  goldEarned: number;
  items: number[];
  blueObjectives: TeamObjectives;
  redObjectives: TeamObjectives;
  participants: MatchParticipant[];
}

interface ProxyError extends Error {
  status: number;
  code: string;
  retryAfter?: string;
}

function makeError(status: number, code: string, message: string, retryAfter?: string): ProxyError {
  const err = new Error(message) as ProxyError;
  err.status = status;
  err.code = code;
  if (retryAfter) {
    err.retryAfter = retryAfter;
  }
  return err;
}

function jsonResponse(
  body: unknown,
  status = 200,
  extraHeaders: Record<string, string> = {},
): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "x-content-type-options": "nosniff",
      ...extraHeaders,
    },
  });
}

function parsePositiveInt(raw: string | undefined, fallback: number, max: number): number {
  const parsed = Number.parseInt(raw ?? "", 10);
  if (!Number.isFinite(parsed) || parsed <= 0) {
    return fallback;
  }
  return Math.min(parsed, max);
}

async function hashShort(value: string): Promise<string> {
  const bytes = new TextEncoder().encode(value);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest).slice(0, 6), (b) =>
    b.toString(16).padStart(2, "0"),
  ).join("");
}

function logEvent(event: Record<string, unknown>): void {
  console.log(JSON.stringify({ service: "chercio-riot-proxy", ...event }));
}

function extractRank(entries: RiotLeagueEntry[], queueType: string): RankSummary | null {
  const hit = entries.find((e) => e.queueType === queueType && e.tier);
  if (!hit || !hit.tier) {
    return null;
  }
  return {
    tier: hit.tier,
    rank: hit.rank ?? "",
    lp: hit.leaguePoints ?? 0,
    wins: hit.wins ?? 0,
    losses: hit.losses ?? 0,
  };
}

function roleOrder(position: string): number {
  switch (position) {
    case "TOP":
      return 0;
    case "JUNGLE":
      return 1;
    case "MIDDLE":
    case "MID":
      return 2;
    case "BOTTOM":
    case "BOT":
      return 3;
    case "UTILITY":
    case "SUPPORT":
      return 4;
    default:
      return 5;
  }
}

function extractItems(p: RiotParticipant): number[] {
  return [p.item0 ?? 0, p.item1 ?? 0, p.item2 ?? 0, p.item3 ?? 0, p.item4 ?? 0, p.item5 ?? 0];
}

function normalizePosition(p: RiotParticipant): string {
  const rawPos = p.teamPosition && p.teamPosition !== "" ? p.teamPosition : p.individualPosition;
  return rawPos && rawPos !== "Invalid" ? rawPos : "";
}

function buildTeamObjectives(
  teamId: number,
  teams: RiotTeam[] | undefined,
  participants: RiotParticipant[],
): TeamObjectives {
  const members = participants.filter((p) => p.teamId === teamId);
  const meta = teams?.find((t) => t.teamId === teamId);
  return {
    kills: members.reduce((sum, p) => sum + (p.kills ?? 0), 0),
    gold: members.reduce((sum, p) => sum + (p.goldEarned ?? 0), 0),
    towers: meta?.objectives?.tower?.kills ?? 0,
    dragons: meta?.objectives?.dragon?.kills ?? 0,
    barons: meta?.objectives?.baron?.kills ?? 0,
  };
}

function trimMatch(matchId: string, puuid: string, payload: RiotMatch): MatchSummary | null {
  const info = payload.info;
  const participants = info?.participants;
  if (!info || !Array.isArray(participants)) {
    return null;
  }
  const me = participants.find((p) => p.puuid === puuid);
  if (!me) {
    return null;
  }
  const team = participants.filter((p) => p.teamId === me.teamId);
  const teamDamage = team.reduce((sum, p) => sum + (p.totalDamageDealtToChampions ?? 0), 0);
  const teamKills = team.reduce((sum, p) => sum + (p.kills ?? 0), 0);
  const myDamage = me.totalDamageDealtToChampions ?? 0;
  const myKills = me.kills ?? 0;
  const myAssists = me.assists ?? 0;
  const durationSecs = Math.max(0, Math.round(info.gameDuration ?? 0));
  const maxDamage = participants.reduce(
    (max, p) => Math.max(max, p.totalDamageDealtToChampions ?? 0),
    0,
  );
  const trimmedParticipants: MatchParticipant[] = participants
    .map((p) => {
      const pos = normalizePosition(p);
      return {
        teamId: p.teamId ?? 0,
        win: Boolean(p.win),
        gameName: p.riotIdGameName || p.summonerName || "Unknown",
        tagLine: p.riotIdTagline || "",
        championId: p.championId ?? 0,
        championName: p.championName ?? "",
        champLevel: p.champLevel ?? 0,
        position: pos,
        kills: p.kills ?? 0,
        deaths: p.deaths ?? 0,
        assists: p.assists ?? 0,
        cs: (p.totalMinionsKilled ?? 0) + (p.neutralMinionsKilled ?? 0),
        vision: p.visionScore ?? 0,
        damage: p.totalDamageDealtToChampions ?? 0,
        damageTaken: p.totalDamageTaken ?? 0,
        gold: p.goldEarned ?? 0,
        items: extractItems(p),
        isMe: p.puuid === puuid,
      };
    })
    .sort((a, b) => a.teamId - b.teamId || roleOrder(a.position) - roleOrder(b.position));

  return {
    id: payload.metadata?.matchId ?? matchId,
    queueId: info.queueId ?? 0,
    gameEndMs: info.gameEndTimestamp ?? info.gameStartTimestamp ?? 0,
    durationSecs,
    win: Boolean(me.win),
    remake: durationSecs < 300,
    championId: me.championId ?? 0,
    championName: me.championName ?? "",
    position: normalizePosition(me),
    kills: myKills,
    deaths: me.deaths ?? 0,
    assists: myAssists,
    cs: (me.totalMinionsKilled ?? 0) + (me.neutralMinionsKilled ?? 0),
    vision: me.visionScore ?? 0,
    damageDealt: myDamage,
    maxDamage,
    damageShare: teamDamage > 0 ? Math.round((myDamage * 100) / teamDamage) : 0,
    killParticipation:
      teamKills > 0 ? Math.min(100, Math.round(((myKills + myAssists) * 100) / teamKills)) : 0,
    goldEarned: me.goldEarned ?? 0,
    items: extractItems(me),
    blueObjectives: buildTeamObjectives(100, info.teams, participants),
    redObjectives: buildTeamObjectives(200, info.teams, participants),
    participants: trimmedParticipants,
  };
}

async function riotFetch<T>(
  url: string,
  apiKey: string,
  fetchImpl: typeof fetch,
): Promise<T> {
  const res = await fetchImpl(url, {
    headers: {
      "X-Riot-Token": apiKey,
      Accept: "application/json",
    },
  });
  if (res.status === 404) {
    throw makeError(404, "not_found", "Requested player or match was not found.");
  }
  if (res.status === 429) {
    const retryAfter = res.headers.get("retry-after") ?? "120";
    throw makeError(429, "rate_limited", "Riot API rate limit reached.", retryAfter);
  }
  if (res.status === 401 || res.status === 403) {
    throw makeError(502, "api_key_invalid", "Proxy Riot API key is missing, expired, or rejected.");
  }
  if (!res.ok) {
    throw makeError(502, "upstream_error", `Riot API returned HTTP ${res.status}.`);
  }
  return (await res.json()) as T;
}

function getDefaultCache(): Cache | null {
  if (typeof caches === "undefined" || !("default" in caches)) {
    return null;
  }
  return (caches as unknown as { default: Cache }).default;
}

async function handlePlayer(
  url: URL,
  env: WorkerEnv,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<Response> {
  const platform = (url.searchParams.get("platform") ?? "").trim().toUpperCase();
  const regional = PLATFORM_REGIONS[platform];
  if (!regional) {
    return jsonResponse({ error: "invalid_platform", message: "Unsupported Riot platform." }, 400);
  }
  const name = (url.searchParams.get("name") ?? "").trim();
  const tag = (url.searchParams.get("tag") ?? "").trim();
  if (name.length === 0 || [...name].length > 16 || tag.length === 0 || [...tag].length > 5) {
    return jsonResponse(
      { error: "invalid_riot_id", message: "Provide a Riot ID with name (1-16) and tag (1-5)." },
      400,
    );
  }
  const apiKey = env.RIOT_API_KEY?.trim();
  if (!apiKey) {
    return jsonResponse(
      { error: "server_unconfigured", message: "RIOT_API_KEY secret is not set on the proxy." },
      503,
    );
  }

  const refresh = url.searchParams.get("refresh") === "1";
  const cacheKey = new Request(
    `https://chercio-cache.internal/player/${platform}/${encodeURIComponent(name.toLowerCase())}/${encodeURIComponent(tag.toLowerCase())}`,
  );
  if (!refresh && cache) {
    const cached = await cache.match(cacheKey);
    if (cached) {
      const headers = new Headers(cached.headers);
      headers.set("X-Cache", "HIT");
      return new Response(cached.body, { status: cached.status, headers });
    }
  }

  const matchCount = parsePositiveInt(env.DEFAULT_MATCH_IDS, 20, 40);
  const accountUrl = `https://${regional}.api.riotgames.com/riot/account/v1/accounts/by-riot-id/${encodeURIComponent(name)}/${encodeURIComponent(tag)}`;
  const account = await riotFetch<RiotAccount>(accountUrl, apiKey, fetchImpl);
  if (!account.puuid) {
    throw makeError(502, "upstream_error", "Account response missing puuid.");
  }

  const platformHost = `https://${platform.toLowerCase()}.api.riotgames.com`;
  const regionalHost = `https://${regional}.api.riotgames.com`;
  const [summoner, leagues, matchIds] = await Promise.all([
    riotFetch<RiotSummoner>(
      `${platformHost}/lol/summoner/v4/summoners/by-puuid/${encodeURIComponent(account.puuid)}`,
      apiKey,
      fetchImpl,
    ),
    riotFetch<RiotLeagueEntry[]>(
      `${platformHost}/lol/league/v4/entries/by-puuid/${encodeURIComponent(account.puuid)}`,
      apiKey,
      fetchImpl,
    ),
    riotFetch<string[]>(
      `${regionalHost}/lol/match/v5/matches/by-puuid/${encodeURIComponent(account.puuid)}/ids?start=0&count=${matchCount}`,
      apiKey,
      fetchImpl,
    ),
  ]);

  const summary: PlayerSummary = {
    platform,
    regional,
    puuid: account.puuid,
    gameName: account.gameName ?? name,
    tagLine: account.tagLine ?? tag,
    summonerLevel: summoner.summonerLevel ?? 0,
    profileIconId: summoner.profileIconId ?? 0,
    solo: Array.isArray(leagues) ? extractRank(leagues, "RANKED_SOLO_5x5") : null,
    flex: Array.isArray(leagues) ? extractRank(leagues, "RANKED_FLEX_SR") : null,
    matchIds: Array.isArray(matchIds) ? matchIds.filter((id) => MATCH_ID_RE.test(id)) : [],
    fetchedAt: Math.floor(Date.now() / 1000),
  };

  const response = jsonResponse(summary, 200, {
    "cache-control": "public, max-age=120",
    "x-cache": "MISS",
  });
  if (cache) {
    ctx.waitUntil(cache.put(cacheKey, response.clone()));
  }
  logEvent({ route: "player", platform, regional, matchCount: summary.matchIds.length, cache: "MISS" });
  return response;
}

async function handleMatches(
  url: URL,
  env: WorkerEnv,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<Response> {
  const regional = (url.searchParams.get("regional") ?? "").trim().toLowerCase() as RegionalRoute;
  if (!VALID_REGIONALS.has(regional)) {
    return jsonResponse({ error: "invalid_regional", message: "Unsupported regional route." }, 400);
  }
  const puuid = (url.searchParams.get("puuid") ?? "").trim();
  if (puuid.length < 16 || puuid.length > 128) {
    return jsonResponse({ error: "invalid_puuid", message: "Invalid player puuid." }, 400);
  }
  const rawIds = (url.searchParams.get("ids") ?? "").trim();
  const ids = rawIds
    .split(",")
    .map((id) => id.trim())
    .filter((id) => id.length > 0);
  const maxBatch = parsePositiveInt(env.MAX_MATCH_BATCH, 5, 10);
  if (ids.length === 0 || ids.length > maxBatch || ids.some((id) => !MATCH_ID_RE.test(id))) {
    return jsonResponse(
      { error: "invalid_match_ids", message: `Provide 1 to ${maxBatch} valid match IDs.` },
      400,
    );
  }
  const apiKey = env.RIOT_API_KEY?.trim();
  if (!apiKey) {
    return jsonResponse(
      { error: "server_unconfigured", message: "RIOT_API_KEY secret is not set on the proxy." },
      503,
    );
  }

  const puuidTag = await hashShort(puuid);
  let cacheHits = 0;
  const results = await Promise.all(
    ids.map(async (id): Promise<MatchSummary | null> => {
      const cacheKey = new Request(
        `https://chercio-cache.internal/match/v2/${regional}/${id}/${puuidTag}`,
      );
      if (cache) {
        const hit = await cache.match(cacheKey);
        if (hit) {
          cacheHits += 1;
          return (await hit.json()) as MatchSummary;
        }
      }
      const raw = await riotFetch<RiotMatch>(
        `https://${regional}.api.riotgames.com/lol/match/v5/matches/${encodeURIComponent(id)}`,
        apiKey,
        fetchImpl,
      );
      const trimmed = trimMatch(id, puuid, raw);
      if (trimmed && cache) {
        const stored = jsonResponse(trimmed, 200, {
          "cache-control": "public, max-age=31536000, immutable",
        });
        ctx.waitUntil(cache.put(cacheKey, stored));
      }
      return trimmed;
    }),
  );

  const matches = results.filter((m): m is MatchSummary => m !== null);
  logEvent({ route: "matches", regional, requested: ids.length, returned: matches.length, cacheHits });
  return jsonResponse({ matches, cacheHits }, 200, {
    "cache-control": "public, max-age=31536000, immutable",
    "x-cache-hits": String(cacheHits),
  });
}

async function getLatestDdragonVersion(
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<string> {
  const now = Date.now();
  if (cachedDdragonVersion && cachedDdragonVersion.expiresAt > now) {
    return cachedDdragonVersion.value;
  }
  const cacheKey = new Request("https://chercio-cache.internal/ddragon/version");
  if (cache) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const ver = (await hit.text()).trim();
      if (DDRAGON_VERSION_RE.test(ver)) {
        cachedDdragonVersion = { value: ver, expiresAt: now + 3_600_000 };
        return ver;
      }
    }
  }
  try {
    const res = await fetchImpl("https://ddragon.leagueoflegends.com/api/versions.json", {
      headers: { Accept: "application/json" },
    });
    if (res.ok) {
      const versions = (await res.json()) as unknown;
      if (Array.isArray(versions) && typeof versions[0] === "string" && DDRAGON_VERSION_RE.test(versions[0])) {
        const ver = versions[0];
        cachedDdragonVersion = { value: ver, expiresAt: now + 3_600_000 };
        if (cache) {
          ctx.waitUntil(
            cache.put(
              cacheKey,
              new Response(ver, {
                status: 200,
                headers: {
                  "content-type": "text/plain; charset=utf-8",
                  "cache-control": "public, max-age=3600",
                },
              }),
            ),
          );
        }
        return ver;
      }
    }
  } catch {
    // Fall back to known-good patch version.
  }
  return FALLBACK_DDRAGON_VERSION;
}

async function handleProfileIcon(
  url: URL,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<Response> {
  const id = (url.searchParams.get("id") ?? "").trim();
  if (!PROFILE_ICON_ID_RE.test(id)) {
    return jsonResponse({ error: "invalid_icon_id", message: "Provide a numeric profile icon ID." }, 400);
  }
  const cacheKey = new Request(`https://chercio-cache.internal/profile-icon/${id}`);
  if (cache) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const headers = new Headers(hit.headers);
      headers.set("x-cache", "HIT");
      return new Response(hit.body, { status: hit.status, headers });
    }
  }
  const version = await getLatestDdragonVersion(ctx, fetchImpl, cache);
  const res = await fetchImpl(
    `https://ddragon.leagueoflegends.com/cdn/${version}/img/profileicon/${id}.png`,
  );
  if (res.status === 404) {
    return jsonResponse({ error: "not_found", message: "Profile icon not found." }, 404);
  }
  if (!res.ok) {
    return jsonResponse({ error: "upstream_error", message: `Data Dragon returned HTTP ${res.status}.` }, 502);
  }
  const bytes = await res.arrayBuffer();
  const response = new Response(bytes, {
    status: 200,
    headers: {
      "content-type": "image/png",
      "cache-control": "public, max-age=31536000, immutable",
      "x-content-type-options": "nosniff",
      "x-cache": "MISS",
    },
  });
  if (cache) {
    ctx.waitUntil(cache.put(cacheKey, response.clone()));
  }
  logEvent({ route: "profile-icon", id, version, cache: "MISS" });
  return response;
}

async function handleItemIcon(
  url: URL,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<Response> {
  const id = (url.searchParams.get("id") ?? "").trim();
  if (!PROFILE_ICON_ID_RE.test(id)) {
    return jsonResponse({ error: "invalid_item_id", message: "Provide a numeric item ID." }, 400);
  }
  const cacheKey = new Request(`https://chercio-cache.internal/item-icon/${id}`);
  if (cache) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const headers = new Headers(hit.headers);
      headers.set("x-cache", "HIT");
      return new Response(hit.body, { status: hit.status, headers });
    }
  }
  const version = await getLatestDdragonVersion(ctx, fetchImpl, cache);
  const res = await fetchImpl(
    `https://ddragon.leagueoflegends.com/cdn/${version}/img/item/${id}.png`,
  );
  if (res.status === 404) {
    return jsonResponse({ error: "not_found", message: "Item icon not found." }, 404);
  }
  if (!res.ok) {
    return jsonResponse({ error: "upstream_error", message: `Data Dragon returned HTTP ${res.status}.` }, 502);
  }
  const bytes = await res.arrayBuffer();
  const response = new Response(bytes, {
    status: 200,
    headers: {
      "content-type": "image/png",
      "cache-control": "public, max-age=31536000, immutable",
      "x-content-type-options": "nosniff",
      "x-cache": "MISS",
    },
  });
  if (cache) {
    ctx.waitUntil(cache.put(cacheKey, response.clone()));
  }
  logEvent({ route: "item-icon", id, version, cache: "MISS" });
  return response;
}

const META_TIER2_BOOTS = new Set<number>([3006, 3009, 3020, 3047, 3111, 3158]);
const META_NON_LEGENDARIES = new Set<number>([
  1001, 2003, 2010, 2031, 2033, 2055, 2138, 2139, 2140, 2420, 2421, 2422, 2508, 3010, 3011, 3012,
  3024, 3044, 3051, 3057, 3066, 3067, 3070, 3076, 3077, 3082, 3086, 3108, 3113, 3114, 3123, 3133,
  3134, 3140, 3144, 3145, 3147, 3155, 3191, 3211, 3340, 3363, 3364, 3801, 3802, 3803, 3865, 3866,
  3867, 3869, 3870, 3871, 3876, 3877, 3916, 4630, 4632, 4642, 6660, 6670, 6690,
]);

function isCandidateMetaLegendary(id: number): boolean {
  return id >= 2000 && id < 10000 && !META_TIER2_BOOTS.has(id) && !META_NON_LEGENDARIES.has(id);
}

async function sha256Hex(value: string): Promise<string> {
  const bytes = new TextEncoder().encode(value);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, "0")).join("");
}

function addWeighted(map: Map<string, Map<number, number>>, bucket: string, key: number, w: number): void {
  if (key <= 0) return;
  let inner = map.get(bucket);
  if (!inner) {
    inner = new Map<number, number>();
    map.set(bucket, inner);
  }
  inner.set(key, (inner.get(key) ?? 0) + w);
}

function pickTopKey(map: Map<string, Map<number, number>>, bucket: string): number {
  const inner = map.get(bucket);
  if (!inner) return 0;
  let bestKey = 0;
  let bestScore = -1;
  for (const [k, v] of inner.entries()) {
    if (v > bestScore || (v === bestScore && k < bestKey)) {
      bestKey = k;
      bestScore = v;
    }
  }
  return bestKey;
}

async function handleMetaBuilds(
  url: URL,
  env: WorkerEnv,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch,
  cache: Cache | null,
): Promise<Response> {
  const rawPlatform = (url.searchParams.get("platform") ?? "EUW1").trim().toUpperCase();
  const regional = PLATFORM_REGIONS[rawPlatform];
  if (!regional) {
    return jsonResponse({ error: "invalid_platform", message: "Unsupported Riot platform." }, 400);
  }
  const cacheKey = new Request(`https://chercio-cache.internal/meta-builds/${regional}`);
  if (cache) {
    const hit = await cache.match(cacheKey);
    if (hit) {
      const headers = new Headers(hit.headers);
      headers.set("x-cache", "HIT");
      return new Response(hit.body, { status: hit.status, headers });
    }
  }
  const apiKey = env.RIOT_API_KEY?.trim();
  if (!apiKey) {
    return jsonResponse(
      { error: "server_unconfigured", message: "RIOT_API_KEY secret is not set on the proxy." },
      503,
    );
  }

  const platHost = `https://${rawPlatform.toLowerCase()}.api.riotgames.com`;
  const regHost = `https://${regional}.api.riotgames.com`;
  const league = await riotFetch<RiotLeagueList>(
    `${platHost}/lol/league/v4/challengerleagues/by-queue/RANKED_SOLO_5x5`,
    apiKey,
    fetchImpl,
  );
  const puuids = (league.entries ?? [])
    .filter((e): e is { puuid: string; leaguePoints?: number } => typeof e.puuid === "string" && e.puuid.length > 0)
    .sort((a, b) => (b.leaguePoints ?? 0) - (a.leaguePoints ?? 0))
    .slice(0, 12)
    .map((e) => e.puuid);

  const matchIdSet = new Set<string>();
  for (const puuid of puuids) {
    try {
      const ids = await riotFetch<string[]>(
        `${regHost}/lol/match/v5/matches/by-puuid/${encodeURIComponent(puuid)}/ids?queue=420&start=0&count=4`,
        apiKey,
        fetchImpl,
      );
      if (Array.isArray(ids)) {
        for (const id of ids) {
          if (MATCH_ID_RE.test(id)) {
            matchIdSet.add(id);
            if (matchIdSet.size >= 24) break;
          }
        }
      }
    } catch {
      // Skip individual player errors to keep subrequest budget resilient.
    }
    if (matchIdSet.size >= 24) break;
  }

  const matches: RiotMatch[] = [];
  for (const mid of matchIdSet) {
    try {
      const m = await riotFetch<RiotMatch>(
        `${regHost}/lol/match/v5/matches/${encodeURIComponent(mid)}`,
        apiKey,
        fetchImpl,
      );
      matches.push(m);
    } catch {
      // Skip transient match fetch errors.
    }
  }

  const games = new Map<string, number>();
  const pairWeights = new Map<string, Map<string, number>>();
  const thirdWeights = new Map<string, Map<number, number>>();
  const bootsWeights = new Map<string, Map<number, number>>();
  const ksWeights = new Map<string, Map<number, number>>();
  const secWeights = new Map<string, Map<number, number>>();

  const processMatches = (requirePatch: boolean): number => {
    let validMatches = 0;
    for (const match of matches) {
      const info = match.info;
      const participants = info?.participants;
      if (!info || !Array.isArray(participants) || participants.length !== 10) continue;
      if (info.queueId !== 420 || info.mapId !== 11 || (info.gameDuration ?? 0) < 900) continue;
      if (requirePatch && !String(info.gameVersion ?? "").startsWith("16.24.")) continue;
      if (participants.some((p) => p.gameEndedInEarlySurrender)) continue;
      validMatches += 1;
      for (const p of participants) {
        const cid = p.championId ?? 0;
        if (cid <= 0) continue;
        const pos = roleOrder(normalizePosition(p));
        if (pos >= 5) continue;
        const slots = [p.item0 ?? 0, p.item1 ?? 0, p.item2 ?? 0, p.item3 ?? 0, p.item4 ?? 0, p.item5 ?? 0];
        let boots = 0;
        const legendaries: number[] = [];
        for (const iid of slots) {
          if (META_TIER2_BOOTS.has(iid) && boots === 0) {
            boots = iid;
          } else if (isCandidateMetaLegendary(iid) && !legendaries.includes(iid)) {
            legendaries.push(iid);
          }
        }
        if (legendaries.length < 2) continue;
        const styles = p.perks?.styles ?? [];
        const keystone = styles[0]?.selections?.[0]?.perk ?? 0;
        const secTree = styles[1]?.style ?? 0;
        // Mild internal tie-break weight (no win-rate uplift claims emitted).
        const w = 1 + (p.win ? 0.25 : 0);
        const bucket = `${cid} ${pos}`;
        games.set(bucket, (games.get(bucket) ?? 0) + 1);
        const pairKey = `${legendaries[0]} ${legendaries[1]}`;
        let pw = pairWeights.get(bucket);
        if (!pw) {
          pw = new Map<string, number>();
          pairWeights.set(bucket, pw);
        }
        pw.set(pairKey, (pw.get(pairKey) ?? 0) + w);
        if (legendaries[2]) addWeighted(thirdWeights, bucket, legendaries[2], w);
        if (boots > 0) addWeighted(bootsWeights, bucket, boots, w);
        if (keystone > 0) addWeighted(ksWeights, bucket, keystone, w);
        if (secTree > 0) addWeighted(secWeights, bucket, secTree, w);
      }
    }
    return validMatches;
  };

  let validMatches = processMatches(true);
  if (validMatches === 0) {
    validMatches = processMatches(false);
  }
  if (validMatches === 0) {
    return jsonResponse(
      { error: "no_matches", message: "No eligible ranked matches returned from Riot API." },
      502,
    );
  }

  const buckets = Array.from(games.keys()).sort((a, b) => {
    const [ca, ra] = a.split(" ").map(Number);
    const [cb, rb] = b.split(" ").map(Number);
    return ca - cb || ra - rb;
  });
  const rows = [`CHERCIO_BUILDS2 16.24 ${regional.toUpperCase()} ${validMatches}`];
  for (const bucket of buckets) {
    const pw = pairWeights.get(bucket);
    if (!pw || pw.size === 0) continue;
    let bestPair = "";
    let bestScore = -1;
    for (const [pairKey, score] of pw.entries()) {
      if (score > bestScore || (score === bestScore && pairKey < bestPair)) {
        bestPair = pairKey;
        bestScore = score;
      }
    }
    const g = games.get(bucket) ?? 0;
    const item3 = pickTopKey(thirdWeights, bucket);
    const boots = pickTopKey(bootsWeights, bucket);
    const keystone = pickTopKey(ksWeights, bucket);
    const secTree = pickTopKey(secWeights, bucket);
    rows.push(`${bucket} ${g} ${bestPair} ${item3} ${boots} ${keystone} ${secTree}`);
  }
  const body = `${rows.join("\n")}\n`;
  const digest = await sha256Hex(body);
  const payload = `${digest}\n${body}`;

  const response = new Response(payload, {
    status: 200,
    headers: {
      "content-type": "text/plain; charset=utf-8",
      "cache-control": "public, max-age=21600",
      "x-content-type-options": "nosniff",
      "x-cache": "MISS",
    },
  });
  if (cache) {
    ctx.waitUntil(cache.put(cacheKey, response.clone()));
  }
  logEvent({ route: "meta-builds", platform: rawPlatform, regional, validMatches, rows: buckets.length });
  return response;
}

export async function handleRequest(
  request: Request,
  env: WorkerEnv,
  ctx: ExecutionContext,
  fetchImpl: typeof fetch = fetch,
  cacheImpl?: Cache | null,
): Promise<Response> {
  if (request.method !== "GET") {
    return jsonResponse({ error: "method_not_allowed", message: "Only GET is supported." }, 405, {
      allow: "GET",
    });
  }
  const url = new URL(request.url);
  if (url.pathname === "/api/v1/health") {
    return jsonResponse({ ok: true, service: "chercio-riot-proxy" });
  }
  const cache = cacheImpl === undefined ? getDefaultCache() : cacheImpl;
  try {
    if (url.pathname === "/api/v1/player") {
      return await handlePlayer(url, env, ctx, fetchImpl, cache);
    }
    if (url.pathname === "/api/v1/matches") {
      return await handleMatches(url, env, ctx, fetchImpl, cache);
    }
    if (url.pathname === "/api/v1/profile-icon") {
      return await handleProfileIcon(url, ctx, fetchImpl, cache);
    }
    if (url.pathname === "/api/v1/item-icon") {
      return await handleItemIcon(url, ctx, fetchImpl, cache);
    }
    if (url.pathname === "/api/v1/meta-builds") {
      return await handleMetaBuilds(url, env, ctx, fetchImpl, cache);
    }
    return jsonResponse({ error: "not_found", message: "Unknown endpoint." }, 404);
  } catch (err) {
    const proxyErr = err as Partial<ProxyError>;
    const status = typeof proxyErr.status === "number" ? proxyErr.status : 500;
    const code = typeof proxyErr.code === "string" ? proxyErr.code : "internal_error";
    const message =
      status === 500 ? "Unexpected proxy error." : (proxyErr.message ?? "Request failed.");
    const headers: Record<string, string> = {};
    if (proxyErr.retryAfter) {
      headers["retry-after"] = proxyErr.retryAfter;
    }
    console.error(JSON.stringify({ service: "chercio-riot-proxy", status, code, path: url.pathname }));
    return jsonResponse({ error: code, message }, status, headers);
  }
}

export default {
  fetch(request: Request, env: WorkerEnv, ctx: ExecutionContext): Promise<Response> {
    return handleRequest(request, env, ctx);
  },
} satisfies ExportedHandler<WorkerEnv>;
