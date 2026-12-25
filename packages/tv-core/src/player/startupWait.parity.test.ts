/**
 * Parité de l'ouverture d'un transcodage qui se fait attendre avec le cœur
 * Rust (`core/crates/tentacle-core/src/playback/recovery/startup_wait.rs`) :
 * les cas du test voisin, puis un balayage rejouable — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { NO_PROGRESS_MS, NUDGE_AFTER_MS, type Health } from "./playbackRecovery";
import { decideStartupWait, STARTUP_HINT_AFTER_MS, STARTUP_PROBE_EVERY_MS, type StartupWaitInput } from "./startupWait";

import { parityCases } from "@tentacle-tv/core/parity";

const T = 1_000_000;
const MB = 1_000_000;

/** Un transcodage émis depuis `ms`, rien de prêt, aucune sonde. */
function opening(ms: number, over: Partial<StartupWaitInput> = {}): StartupWaitInput {
  return {
    now: T, transcoding: true, emittedAt: T - ms, lastProgressAt: null, failed: false,
    source: "unknown", sourceCheckedAt: null, probing: false, measuredBps: null, neededBps: null, lastReloadAt: null,
    ...over,
  };
}

const SCRIPTED: Array<[string, StartupWaitInput]> = [
  ["une ouverture ordinaire ne dit rien", opening(STARTUP_HINT_AFTER_MS - 1)],
  ["au-delà : la ligne discrète et une sonde", opening(STARTUP_HINT_AFTER_MS)],
  ["hors transcodage", opening(60_000, { transcoding: false })],
  ["sans flux", opening(60_000, { emittedAt: null })],
  ["déjà en échec", opening(60_000, { failed: true })],
  ["sonde récente", opening(60_000, { source: "ok", sourceCheckedAt: T - STARTUP_PROBE_EVERY_MS + 1 })],
  ["sonde d'une période", opening(60_000, { source: "ok", sourceCheckedAt: T - STARTUP_PROBE_EVERY_MS })],
  ["sonde d'avant ce flux", opening(60_000, { source: "ok", sourceCheckedAt: T - 70_000 })],
  ["une sonde en vol", opening(60_000, { probing: true })],
  ["chemin du flux à terre pendant l'ouverture", opening(20_000, { source: "down", sourceCheckedAt: T - 100 })],
  ["panne vue avant ce flux", opening(20_000, { source: "down", sourceCheckedAt: T - 30_000 })],
  ["presque deux minutes sans rien", opening(NO_PROGRESS_MS - 1)],
  ["deux minutes sans rien", opening(NO_PROGRESS_MS)],
  ["la mémoire qui grossit : l'échéance repart", opening(NO_PROGRESS_MS + 60_000, { lastProgressAt: T - 20_000 })],
  ["trente secondes moins une", opening(NUDGE_AFTER_MS - 1)],
  ["trente secondes : la même session rechargée", opening(NUDGE_AFTER_MS)],
  ["rechargée il y a peu", opening(70_000, { lastReloadAt: T - 10_000 })],
  ["des données arrivent", opening(70_000, { lastProgressAt: T - 3000 })],
  ["le réseau mesuré sous le palier", opening(10_000, { measuredBps: 2 * MB, neededBps: 4.5 * MB })],
];

/** Un hasard REJOUABLE (mulberry32) : les mêmes cas à chaque passage. */
function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const random = seeded(20261112);
const pick = <V,>(list: readonly V[]): V => list[Math.floor(random() * list.length)];
const ago = (list: ReadonlyArray<number | null>): number | null => {
  const ms = pick(list);
  return ms === null ? null : T - ms;
};
const HEALTH: Health[] = ["ok", "down", "unknown"];
const BPS: Array<[number | null, number | null]> = [[null, null], [null, null], [2 * MB, 4.5 * MB], [40 * MB, 8 * MB], [8 * MB, 8 * MB], [0, 8 * MB], [null, 8 * MB]];

const RANDOM: Array<[string, StartupWaitInput]> = [];
for (let i = 0; i < 260; i++) {
  const [measuredBps, neededBps] = pick(BPS);
  RANDOM.push([`balayage ${i}`, {
    now: T,
    transcoding: random() < 0.9,
    emittedAt: ago([null, STARTUP_HINT_AFTER_MS - 1, STARTUP_HINT_AFTER_MS, 10_000, 20_000, NUDGE_AFTER_MS - 1, NUDGE_AFTER_MS, 60_000, 70_000, NO_PROGRESS_MS - 1, NO_PROGRESS_MS, 180_000]),
    lastProgressAt: ago([null, null, 3000, 20_000, NUDGE_AFTER_MS, NO_PROGRESS_MS, 400_000]),
    failed: random() < 0.08,
    source: pick(HEALTH),
    sourceCheckedAt: ago([null, 0, 100, STARTUP_PROBE_EVERY_MS - 1, STARTUP_PROBE_EVERY_MS, 30_000, 70_000, 200_000]),
    probing: random() < 0.2,
    measuredBps, neededBps,
    lastReloadAt: ago([null, null, 10_000, NUDGE_AFTER_MS - 1, NUDGE_AFTER_MS]),
  }]);
}

const INPUTS = [...SCRIPTED, ...RANDOM].map(([name, input]) => ({ name, input }));

describe("ouverture d'un transcodage qui se fait attendre — parité", () => {
  parityCases("playback/recovery.startupWait.cases.json", INPUTS, decideStartupWait);
});
