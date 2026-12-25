/**
 * Parité du VIDAGE de la file des rapports PAR LE RÉSEAU avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/reporter/`) : intention
 * `playback.flushReports`. Un cas : ce que le stockage porte, ce que Jellyfin
 * répond de chaque titre, et les arrêts qu'il refuse ; on relève le bilan, le
 * TEXTE laissé dans le stockage et ce qui a été demandé au serveur, dans l'ordre.
 */
import { describe, vi } from "vitest";

interface Asked { path: string; body: string }
const net = vi.hoisted(() => ({ asked: [] as Array<{ path: string; body: string }>, refused: [] as string[] }));

vi.mock("./playbackTransport", async (original) => ({
  ...(await original<typeof import("./playbackTransport")>()),
  sessionPost: (_client: unknown, path: string, body: Record<string, unknown>) => {
    net.asked.push({ path, body: JSON.stringify(body) });
    return Promise.resolve(!net.refused.includes(String(body.ItemId)));
  },
}));

import { JellyfinError } from "../jellyfin/types";
import { OUTBOX_KEY, OUTBOX_MAX_AGE_MS, configurePlaybackOutbox, type OutboxEntry, type OutboxFlushResult } from "./playbackOutbox";
import { flushPlaybackOutboxFor } from "./playbackOutboxFlush";
import type { JfClient } from "./playbackTransport";

import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";

/** Ce que Jellyfin répond de `GET /Users/<compte>/Items/<titre>`. */
type Played =
  | { kind: "item"; body: unknown }
  /** 204, ou un corps vide. */
  | { kind: "empty" }
  | { kind: "status"; status: number };

interface Input {
  /** Le texte du stockage avant le vidage (`null` : rien). */
  stored: string | null;
  played: Record<string, Played>;
  /** Les titres dont Jellyfin refuse l'arrêt. */
  refused: string[];
}

interface Output { result: OutboxFlushResult; stored: string | null; asked: Asked[] }

/** Le compte et l'appareil de la session : le test Rust y met ceux de la sienne. */
const USER = "compte-de-la-session";
const DEVICE = "appareil-de-la-session";
const NOW = 1_794_441_600_000;

async function flush(input: Input): Promise<Output> {
  const content = new Map<string, string>();
  if (input.stored !== null) content.set(OUTBOX_KEY, input.stored);
  configurePlaybackOutbox(
    { getItem: (key) => content.get(key) ?? null, setItem: (key, value) => void content.set(key, value), removeItem: (key) => void content.delete(key) },
    () => ({ userId: USER, deviceId: DEVICE }),
    () => NOW,
  );
  net.asked.length = 0;
  net.refused = input.refused;
  const client = {
    fetch: (path: string) => {
      net.asked.push({ path, body: "" });
      const played = input.played[path.split("/").pop() ?? ""] ?? { kind: "status", status: 404 };
      if (played.kind === "status") return Promise.reject(new JellyfinError(played.status, "", path));
      return Promise.resolve(played.kind === "item" ? played.body : undefined);
    },
  } as unknown as JfClient;
  const result = await flushPlaybackOutboxFor(client, USER);
  configurePlaybackOutbox(null, () => null);
  return { result, stored: content.get(OUTBOX_KEY) ?? null, asked: [...net.asked] };
}

type Entry = (itemId: string) => OutboxEntry;
const entry = (kind: "live" | "stop", age: number, over: Partial<OutboxEntry> = {}): Entry => (itemId) => ({
  state: { itemId, mediaSourceId: `${itemId}-source`, playSessionId: "session-1", playMethod: "DirectPlay", positionTicks: 1_200_000_000, isPaused: false, audioStreamIndex: 1, subtitleStreamIndex: -1, canSeek: true },
  owner: { userId: USER, deviceId: DEVICE },
  kind,
  recordedAt: NOW - age,
  attempts: 0,
  ...over,
});

const ENTRIES: Array<[string, Entry]> = [
  ["un arrêt", entry("stop", 60_000)],
  ["une position laissée par l'app tuée", entry("live", 5_000)],
  ["un arrêt sans source ni session", (itemId) => ({ ...entry("stop", 1_000)(itemId), state: { itemId, playMethod: "Transcode", positionTicks: 0, isPaused: true } })],
  ["un autre compte", entry("stop", 1_000, { owner: { userId: "un-autre-compte", deviceId: DEVICE } })],
  ["un autre appareil", entry("stop", 1_000, { owner: { userId: USER, deviceId: "un-autre-appareil" } })],
  ["sept jours, pile", entry("stop", OUTBOX_MAX_AGE_MS)],
  ["plus de sept jours", entry("stop", OUTBOX_MAX_AGE_MS + 1)],
  ["dix-neuf tentatives", entry("stop", 1_000, { attempts: 19 })],
  ["vingt tentatives", entry("stop", 1_000, { attempts: 20 })],
];

const iso = (ms: number): string => new Date(ms).toISOString();
const PLAYED: Array<[string, Played]> = [
  ["jamais lu", { kind: "item", body: { Id: "x", UserData: { PlayCount: 0 } } }],
  ["sans données du compte", { kind: "item", body: { Id: "x" } }],
  ["réponse vide", { kind: "empty" }],
  ["lu bien avant", { kind: "item", body: { UserData: { LastPlayedDate: "2026-11-01T10:00:00.0000000Z" } } }],
  ["lu à la milliseconde du rapport", { kind: "item", body: { UserData: { LastPlayedDate: iso(NOW - 1_000) } } }],
  ["lu une milliseconde après", { kind: "item", body: { UserData: { LastPlayedDate: iso(NOW - 999) } } }],
  ["lu depuis", { kind: "item", body: { UserData: { LastPlayedDate: "2026-11-12T08:30:00.1234567Z" } } }],
  ["une date illisible", { kind: "item", body: { UserData: { LastPlayedDate: "hier soir" } } }],
  ["une date vide", { kind: "item", body: { UserData: { LastPlayedDate: "" } } }],
  ["le titre n'existe plus", { kind: "status", status: 404 }],
  ["le serveur refuse", { kind: "status", status: 500 }],
  ["le jeton n'est plus pris", { kind: "status", status: 401 }],
];

const CASES: ParityInput<Input>[] = [
  { name: "rien dans le stockage", input: { stored: null, played: {}, refused: [] } },
  { name: "un stockage illisible", input: { stored: "{pas du JSON", played: {}, refused: [] } },
  // Chaque sorte d'entrée devant chaque réponse de Jellyfin ; un arrêt sur trois est refusé.
  ...ENTRIES.flatMap(([entryName, make], i) => PLAYED.map(([playedName, played], j): ParityInput<Input> => ({
    name: `${entryName} — ${playedName}${(i + j) % 3 === 0 ? ", arrêt refusé" : ""}`,
    input: { stored: JSON.stringify({ titre: make("titre") }), played: { titre: played }, refused: (i + j) % 3 === 0 ? ["titre"] : [] },
  }))),
  // Trois titres qui attendent ensemble : chacun son sort, dans l'ordre du stockage.
  ...PLAYED.map(([playedName, played], i): ParityInput<Input> => {
    const [first, second, third] = [ENTRIES[i % 3], ENTRIES[(i + 3) % ENTRIES.length], ENTRIES[(i + 1) % 3]];
    return {
      name: `trois titres — ${first[0]}, ${second[0]}, ${third[0]} ; le deuxième : ${playedName}`,
      input: {
        stored: JSON.stringify({ a: first[1]("a"), b: second[1]("b"), c: third[1]("c") }),
        played: { a: PLAYED[i % 3][1], b: played, c: PLAYED[(i + 2) % 4][1] },
        refused: i % 4 === 0 ? ["c"] : [],
      },
    };
  }),
];

describe("vidage de la file par le réseau — parité", async () => {
  const flushed = new Map<Input, Output>();
  for (const { input } of CASES) flushed.set(input, await flush(input));
  parityCases("playback/tracking.outboxNetwork.cases.json", CASES, (input) => flushed.get(input));
});
