import assert from "node:assert/strict";
import test from "node:test";
import { handleRequest, type MatchSummary, type PlayerSummary, type WorkerEnv } from "../src/index.ts";

function makeCtx(): { ctx: ExecutionContext; pending: Promise<unknown>[] } {
  const pending: Promise<unknown>[] = [];
  const ctx = {
    waitUntil(promise: Promise<unknown>) {
      pending.push(promise);
    },
    passThroughOnException() {},
    props: {},
  } as unknown as ExecutionContext;
  return { ctx, pending };
}

function makeMemoryCache(): Cache {
  const store = new Map<string, Response>();
  return {
    async match(request: RequestInfo | URL): Promise<Response | undefined> {
      const key = request instanceof Request ? request.url : String(request);
      const hit = store.get(key);
      return hit ? hit.clone() : undefined;
    },
    async put(request: RequestInfo | URL, response: Response): Promise<void> {
      const key = request instanceof Request ? request.url : String(request);
      store.set(key, response.clone());
    },
    async delete(request: RequestInfo | URL): Promise<boolean> {
      const key = request instanceof Request ? request.url : String(request);
      return store.delete(key);
    },
  } as unknown as Cache;
}

const TEST_ENV: WorkerEnv = {
  MAX_MATCH_BATCH: "5",
  DEFAULT_MATCH_IDS: "20",
  RIOT_API_KEY: "SYNTHETIC_TEST_TOKEN",
};

const FAKE_PUUID = "synthetic-puuid-0123456789abcdef";

test("health endpoint returns ok", async () => {
  const { ctx } = makeCtx();
  const res = await handleRequest(
    new Request("https://proxy.example/api/v1/health"),
    TEST_ENV,
    ctx,
    fetch,
    null,
  );
  assert.equal(res.status, 200);
  const body = (await res.json()) as { ok: boolean; service: string };
  assert.equal(body.ok, true);
  assert.equal(body.service, "chercio-riot-proxy");
});

test("missing RIOT_API_KEY returns 503", async () => {
  const { ctx } = makeCtx();
  const res = await handleRequest(
    new Request("https://proxy.example/api/v1/player?platform=EUW1&name=Player&tag=EUW"),
    { MAX_MATCH_BATCH: "5", DEFAULT_MATCH_IDS: "20" },
    ctx,
    fetch,
    null,
  );
  assert.equal(res.status, 503);
  const body = (await res.json()) as { error: string };
  assert.equal(body.error, "server_unconfigured");
});

test("validation rejects bad platform and overlong riot id", async () => {
  const { ctx } = makeCtx();
  const badPlatform = await handleRequest(
    new Request("https://proxy.example/api/v1/player?platform=BAD1&name=Test&tag=123"),
    TEST_ENV,
    ctx,
    fetch,
    null,
  );
  assert.equal(badPlatform.status, 400);

  const badBatch = await handleRequest(
    new Request(
      `https://proxy.example/api/v1/matches?regional=europe&puuid=${FAKE_PUUID}&ids=EUW1_1,EUW1_2,EUW1_3,EUW1_4,EUW1_5,EUW1_6`,
    ),
    TEST_ENV,
    ctx,
    fetch,
    null,
  );
  assert.equal(badBatch.status, 400);
});

test("player endpoint maps ME1 to europe and trims profile", async () => {
  const { ctx, pending } = makeCtx();
  const cache = makeMemoryCache();
  const seenUrls: string[] = [];
  const fakeFetch: typeof fetch = async (input) => {
    const url = String(input);
    seenUrls.push(url);
    if (url.includes("/riot/account/v1/")) {
      return Response.json({ puuid: FAKE_PUUID, gameName: "Arash", tagLine: "ME1" });
    }
    if (url.includes("/lol/summoner/v4/")) {
      return Response.json({ summonerLevel: 142, profileIconId: 7 });
    }
    if (url.includes("/lol/league/v4/")) {
      return Response.json([
        { queueType: "RANKED_SOLO_5x5", tier: "EMERALD", rank: "IV", leaguePoints: 64, wins: 30, losses: 24 },
      ]);
    }
    if (url.includes("/lol/match/v5/matches/by-puuid/")) {
      return Response.json(["ME1_1001", "ME1_1002"]);
    }
    return new Response("unexpected", { status: 500 });
  };

  const res = await handleRequest(
    new Request("https://proxy.example/api/v1/player?platform=ME1&name=Arash&tag=ME1"),
    TEST_ENV,
    ctx,
    fakeFetch,
    cache,
  );
  await Promise.all(pending);
  assert.equal(res.status, 200);
  assert.equal(res.headers.get("x-cache"), "MISS");
  assert.ok(seenUrls.some((u) => u.startsWith("https://europe.api.riotgames.com/riot/account/v1/")));
  assert.ok(seenUrls.some((u) => u.startsWith("https://me1.api.riotgames.com/lol/summoner/v4/")));

  const body = (await res.json()) as PlayerSummary;
  assert.equal(body.regional, "europe");
  assert.equal(body.solo?.tier, "EMERALD");
  assert.equal(body.flex, null);
  assert.deepEqual(body.matchIds, ["ME1_1001", "ME1_1002"]);

  // Second request hits edge cache without calling fetch again.
  const hit = await handleRequest(
    new Request("https://proxy.example/api/v1/player?platform=ME1&name=Arash&tag=ME1"),
    TEST_ENV,
    ctx,
    async () => {
      throw new Error("Should not fetch on cache hit");
    },
    cache,
  );
  assert.equal(hit.status, 200);
  assert.equal(hit.headers.get("x-cache"), "HIT");
});

test("matches endpoint trims match payloads, caches immutably, and propagates 429", async () => {
  const { ctx, pending } = makeCtx();
  const cache = makeMemoryCache();
  let calls = 0;

  const fakeFetch: typeof fetch = async () => {
    calls += 1;
    return Response.json({
      metadata: { matchId: "EUW1_9001" },
      info: {
        queueId: 420,
        gameEndTimestamp: 1766200000000,
        gameDuration: 1800,
        teams: [
          { teamId: 100, win: true, objectives: { tower: { kills: 8 }, dragon: { kills: 3 }, baron: { kills: 1 } } },
          { teamId: 200, win: false, objectives: { tower: { kills: 2 }, dragon: { kills: 1 }, baron: { kills: 0 } } },
        ],
        participants: [
          {
            puuid: FAKE_PUUID,
            teamId: 100,
            win: true,
            riotIdGameName: "Sky",
            riotIdTagline: "EUW",
            champLevel: 16,
            championId: 145,
            championName: "Kaisa",
            teamPosition: "BOTTOM",
            kills: 8,
            deaths: 2,
            assists: 6,
            totalMinionsKilled: 210,
            neutralMinionsKilled: 12,
            visionScore: 24,
            totalDamageDealtToChampions: 28000,
            totalDamageTaken: 14000,
            goldEarned: 15200,
          },
          {
            puuid: "ally-puuid",
            teamId: 100,
            win: true,
            riotIdGameName: "Breeze",
            riotIdTagline: "EUW",
            champLevel: 15,
            championId: 103,
            championName: "Ahri",
            teamPosition: "MIDDLE",
            kills: 6,
            deaths: 3,
            assists: 4,
            totalDamageDealtToChampions: 12000,
            totalDamageTaken: 11000,
            goldEarned: 12500,
          },
          {
            puuid: "enemy-puuid",
            teamId: 200,
            win: false,
            riotIdGameName: "Rival",
            riotIdTagline: "EUW",
            champLevel: 15,
            championId: 202,
            championName: "Jhin",
            teamPosition: "BOTTOM",
            kills: 4,
            deaths: 6,
            assists: 2,
            totalDamageDealtToChampions: 19500,
            totalDamageTaken: 16000,
            goldEarned: 11100,
          },
        ],
      },
    });
  };

  const first = await handleRequest(
    new Request(
      `https://proxy.example/api/v1/matches?regional=europe&puuid=${FAKE_PUUID}&ids=EUW1_9001`,
    ),
    TEST_ENV,
    ctx,
    fakeFetch,
    cache,
  );
  await Promise.all(pending);
  assert.equal(first.status, 200);
  assert.equal(calls, 1);
  const firstBody = (await first.json()) as { matches: MatchSummary[]; cacheHits: number };
  assert.equal(firstBody.cacheHits, 0);
  assert.equal(firstBody.matches.length, 1);
  assert.equal(firstBody.matches[0].cs, 222);
  assert.equal(firstBody.matches[0].damageDealt, 28000);
  assert.equal(firstBody.matches[0].maxDamage, 28000);
  assert.equal(firstBody.matches[0].damageShare, 70);
  assert.equal(firstBody.matches[0].killParticipation, 100);
  assert.deepEqual(firstBody.matches[0].blueObjectives, {
    kills: 14,
    gold: 27700,
    towers: 8,
    dragons: 3,
    barons: 1,
  });
  assert.deepEqual(firstBody.matches[0].redObjectives, {
    kills: 4,
    gold: 11100,
    towers: 2,
    dragons: 1,
    barons: 0,
  });
  assert.equal(firstBody.matches[0].participants.length, 3);
  assert.equal(firstBody.matches[0].participants[0].gameName, "Breeze");
  assert.equal(firstBody.matches[0].participants[1].gameName, "Sky");
  assert.equal(firstBody.matches[0].participants[1].isMe, true);
  assert.equal(firstBody.matches[0].participants[2].teamId, 200);

  const second = await handleRequest(
    new Request(
      `https://proxy.example/api/v1/matches?regional=europe&puuid=${FAKE_PUUID}&ids=EUW1_9001`,
    ),
    TEST_ENV,
    ctx,
    async () => {
      throw new Error("Should hit edge cache");
    },
    cache,
  );
  assert.equal(second.status, 200);
  assert.equal(second.headers.get("x-cache-hits"), "1");

  const limited = await handleRequest(
    new Request(
      `https://proxy.example/api/v1/matches?regional=europe&puuid=${FAKE_PUUID}&ids=EUW1_9002`,
    ),
    TEST_ENV,
    ctx,
    async () => new Response("slow down", { status: 429, headers: { "retry-after": "37" } }),
    cache,
  );
  assert.equal(limited.status, 429);
  assert.equal(limited.headers.get("retry-after"), "37");
});

test("profile-icon endpoint validates id, proxies PNG from Data Dragon, and caches", async () => {
  const { ctx, pending } = makeCtx();
  const cache = makeMemoryCache();
  const fakePng = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x01]);
  let iconCalls = 0;

  const bad = await handleRequest(
    new Request("https://proxy.example/api/v1/profile-icon?id=abc"),
    TEST_ENV,
    ctx,
    fetch,
    cache,
  );
  assert.equal(bad.status, 400);

  const fakeFetch: typeof fetch = async (input) => {
    const url = String(input);
    if (url.endsWith("/api/versions.json")) {
      return Response.json(["16.24.1", "16.23.1"]);
    }
    if (url.endsWith("/cdn/16.24.1/img/profileicon/29.png")) {
      iconCalls += 1;
      return new Response(fakePng, { status: 200, headers: { "content-type": "image/png" } });
    }
    return new Response("unexpected", { status: 404 });
  };

  const first = await handleRequest(
    new Request("https://proxy.example/api/v1/profile-icon?id=29"),
    TEST_ENV,
    ctx,
    fakeFetch,
    cache,
  );
  await Promise.all(pending);
  assert.equal(first.status, 200);
  assert.equal(first.headers.get("content-type"), "image/png");
  assert.equal(first.headers.get("x-cache"), "MISS");
  assert.equal(iconCalls, 1);
  assert.deepEqual(new Uint8Array(await first.arrayBuffer()), fakePng);

  const second = await handleRequest(
    new Request("https://proxy.example/api/v1/profile-icon?id=29"),
    TEST_ENV,
    ctx,
    async () => {
      throw new Error("Should hit edge cache");
    },
    cache,
  );
  assert.equal(second.status, 200);
  assert.equal(second.headers.get("x-cache"), "HIT");
});

test("item-icon endpoint validates id, proxies PNG from Data Dragon, and caches", async () => {
  const { ctx, pending } = makeCtx();
  const cache = makeMemoryCache();
  const fakePng = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x02, 0x03]);
  let calls = 0;

  const bad = await handleRequest(
    new Request("https://proxy.example/api/v1/item-icon?id=bad"),
    TEST_ENV,
    ctx,
    fetch,
    cache,
  );
  assert.equal(bad.status, 400);

  const fakeFetch: typeof fetch = async (input) => {
    const url = String(input);
    if (url.endsWith("/api/versions.json")) {
      return Response.json(["16.24.1"]);
    }
    if (url.endsWith("/cdn/16.24.1/img/item/6672.png")) {
      calls += 1;
      return new Response(fakePng, { status: 200, headers: { "content-type": "image/png" } });
    }
    return new Response("unexpected", { status: 404 });
  };

  const first = await handleRequest(
    new Request("https://proxy.example/api/v1/item-icon?id=6672"),
    TEST_ENV,
    ctx,
    fakeFetch,
    cache,
  );
  await Promise.all(pending);
  assert.equal(first.status, 200);
  assert.equal(first.headers.get("content-type"), "image/png");
  assert.equal(first.headers.get("x-cache"), "MISS");
  assert.equal(calls, 1);

  const second = await handleRequest(
    new Request("https://proxy.example/api/v1/item-icon?id=6672"),
    TEST_ENV,
    ctx,
    async () => {
      throw new Error("Should hit edge cache");
    },
    cache,
  );
  assert.equal(second.status, 200);
  assert.equal(second.headers.get("x-cache"), "HIT");
});
