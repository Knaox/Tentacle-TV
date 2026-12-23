/**
 * Parité de la mesure du débit avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/plan/bitrate_measure.rs`). La
 * mesure est asynchrone, tient un état de module et parle à `fetch` : chaque
 * cas est un SCÉNARIO — ce que chaque requête met à répondre, et comment —,
 * joué d'abord ici sous une horloge simulée (résultats calculés avant le harnais).
 */
import { describe, vi } from "vitest";
import type { JellyfinClient } from "../jellyfin";

import { parityCases } from "@tentacle-tv/core/parity";

/** Une requête du scénario : le délai de la réponse, son issue, et la durée de lecture du corps. */
interface RequestPlan { ms: number; status: "ok" | "error" | "throw"; bodyMs: number }
interface Scenario {
  /** `bufferedFetch` : la réponse n'arrive qu'avec le corps entier. */
  buffered: boolean;
  /** Dans l'ordre des requêtes ; la dernière sert aussi les suivantes. */
  requests: RequestPlan[];
  preferDirect: boolean;
  /** La voie directe ouverte au moment de la mesure (son adresse), ou `null`. */
  measuredDirect: string | null;
  /** L'âge de la mesure quand on la relit, et la voie directe ouverte à ce moment-là. */
  ageMs: number;
  readDirect: string | null;
}
interface Outcome {
  bps: number | null;
  /** Les tailles demandées (`?size=N`), dans l'ordre. */
  sizes: number[];
  /** La voie mesurée : `proxy`, ou `direct:<adresse>`. */
  route: string;
  /** La mesure relue pour la voie du client, puis sans client. */
  cachedForClient: number | null;
  cachedAny: number | null;
}

const PROXY = "https://tentacle.test/api/jellyfin";

async function play(scenario: Scenario): Promise<Outcome> {
  vi.resetModules();
  vi.useFakeTimers();
  const urls: string[] = [];
  vi.stubGlobal("fetch", vi.fn(async (url: string) => {
    const plan = scenario.requests[Math.min(urls.length, scenario.requests.length - 1)];
    urls.push(url);
    await new Promise((resolve) => setTimeout(resolve, plan.ms));
    if (plan.status === "throw") throw new Error("réseau");
    return {
      ok: plan.status === "ok",
      arrayBuffer: () => new Promise((resolve) => setTimeout(() => resolve(new ArrayBuffer(0)), plan.bodyMs)),
      text: async () => "",
    };
  }));
  const direct = { current: scenario.measuredDirect };
  const client = {
    getDirectStreaming: () => (direct.current ? { enabled: true, mediaBaseUrl: direct.current, jellyfinToken: "jeton-factice-de-test" } : null),
    getAuthHeader: () => 'MediaBrowser Token="jeton-factice-de-test"',
    getAccessToken: () => "jeton-factice-de-test",
    getBaseUrl: () => PROXY,
    useCredentials: false,
  } as unknown as JellyfinClient;
  const options = { preferDirect: scenario.preferDirect, bufferedFetch: scenario.buffered };
  try {
    const { measureBitrate, cachedBitrate } = await import("./bitrateMeasure");
    let doneAt = 0;
    const pending = measureBitrate(client, options).then((bps) => {
      doneAt = Date.now();
      return bps;
    });
    await vi.runAllTimersAsync();
    const bps = await pending;
    // La mesure est datée de sa fin : on la relit `ageMs` plus tard, sur la voie du moment.
    vi.setSystemTime(doneAt + scenario.ageMs);
    direct.current = scenario.readDirect;
    const first = urls[0] ?? "";
    return {
      bps,
      sizes: urls.map((url) => Number(new URL(url).searchParams.get("size"))),
      route: first.startsWith(`${PROXY}/`) ? "proxy" : `direct:${first.split("/Playback/")[0]}`,
      cachedForClient: cachedBitrate(client, options),
      cachedAny: cachedBitrate(),
    };
  } finally {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  }
}

const ok = (ms: number, bodyMs = 0): RequestPlan => ({ ms, status: "ok", bodyMs });
const failed = (ms: number, status: "error" | "throw"): RequestPlan => ({ ms, status, bodyMs: 0 });
const LAN = "http://jf.lan:8096";
const base = { preferDirect: false, measuredDirect: null, ageMs: 60_000, readDirect: null };

const SCENARIOS: Array<{ name: string; input: Scenario }> = [];

// ── Sous un fetch qui attend le corps entier : deux sondes, puis le témoin, deux passes ──
const PROBE_1 = [ok(20), ok(300), failed(20, "error"), failed(25, "throw"), ok(9_000)];
const PROBE_2 = [ok(10), ok(400), failed(15, "error"), ok(9_000), failed(30, "throw")];
// 8 001 ms : hors délai ; 15 et 5 ms : plus vite que la latence ou que le plausible.
const WITNESS_1 = [ok(120), ok(2_400), ok(7_999), ok(8_001), ok(12_000), failed(50, "error"), failed(60, "throw"), ok(15), ok(5), ok(310)];
const WITNESS_2 = [ok(100), ok(3_000), failed(40, "error"), ok(9_000), failed(45, "throw"), ok(7_000)];
WITNESS_1.forEach((witness1, i) => {
  PROBE_1.forEach((probe1, j) => {
    const requests = [probe1, PROBE_2[(i + j) % PROBE_2.length], witness1, WITNESS_2[(i * 2 + j) % WITNESS_2.length]];
    SCENARIOS.push({ name: `tamponné ${SCENARIOS.length}`, input: { ...base, buffered: true, requests } });
  });
});
PROBE_2.forEach((probe2, i) => {
  WITNESS_2.forEach((witness2, j) => {
    const requests = [PROBE_1[(i + j) % 2], probe2, WITNESS_1[(i + j * 3) % WITNESS_1.length], witness2];
    SCENARIOS.push({ name: `tamponné ${SCENARIOS.length}`, input: { ...base, buffered: true, requests } });
  });
});

// ── La mesure d'origine : le corps seul, compté à l'arrivée des en-têtes — deux passes ──
// Corps de 0 ou 1 ms : durée nulle, ou débit invraisemblable ; 300 + 7 800 ms : hors délai.
const PASS_1 = [ok(30, 240), ok(30, 2_400), ok(100, 7_800), ok(300, 7_800), ok(30, 0), ok(30, 1), failed(30, "error"), failed(30, "throw"), ok(9_000, 100), ok(20, 240_000)];
const PASS_2 = [ok(10, 200), ok(10, 3_000), ok(10, 0), failed(10, "error"), failed(10, "throw"), ok(500, 7_600), ok(10, 24)];
PASS_1.forEach((pass1) => {
  PASS_2.forEach((pass2) => {
    SCENARIOS.push({ name: `en flux ${SCENARIOS.length}`, input: { ...base, buffered: false, requests: [pass1, pass2] } });
  });
});

// ── La voie mesurée, et la mesure relue : son âge, la voie du moment ──
const GOOD = { buffered: [ok(20), ok(10), ok(490), ok(310)], stream: [ok(30, 480), ok(10, 300)] };
[60_000, 600_000, 600_001].forEach((ageMs, a) => {
  [false, true].forEach((preferDirect) => {
    [null, LAN].forEach((measuredDirect) => {
      [null, LAN, "http://autre.lan:8096"].forEach((readDirect, r) => {
        const buffered = (a + r + Number(preferDirect)) % 2 === 0;
        const requests = buffered ? GOOD.buffered : GOOD.stream;
        SCENARIOS.push({ name: `voie ${SCENARIOS.length}`, input: { buffered, requests, preferDirect, measuredDirect, ageMs, readDirect } });
      });
    });
  });
});

const played = new Map<Scenario, Outcome>();
for (const scenario of SCENARIOS) played.set(scenario.input, await play(scenario.input));

describe("mesure du débit — parité", () => {
  parityCases("playback/bitrateMeasure.cases.json", SCENARIOS, (scenario) => played.get(scenario) ?? null);
});
