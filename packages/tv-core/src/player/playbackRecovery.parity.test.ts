/**
 * Parité de la reprise des téléviseurs avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/playback_recovery.rs`) :
 * `decideRecovery`, `nudge` et `networkShortfall` — les cas des tests voisins,
 * puis un balayage rejouable de chaque champ à ses bornes. Cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { networkShortfall } from "./networkShortfall";
import {
  decideRecovery, MAX_VAIN_RESTARTS, NO_PROGRESS_MS, NUDGE_AFTER_MS, nudge, PROBE_EVERY_MS, RESTART_COOLDOWN_MS,
  SLOW_RESTART_AFTER_MS, STALL_GRACE_MS, STARVING_PROBE_MS, type Culprit, type Health, type RecoveryInput,
} from "./playbackRecovery";

import { parityCases } from "@tentacle-tv/core/parity";

const T = 1_000_000;
const MB = 1_000_000;

/** Une lecture qui avance, tous serveurs joignables, rien en cours. */
function playing(over: Partial<RecoveryInput> = {}): RecoveryInput {
  return {
    now: T, started: true, paused: false, ended: false,
    stalledSince: null, lostSince: null, openSince: null, ahead: 10, starvingSince: null,
    tentacle: "ok", source: "unknown", sourceCulprit: null, sourceCheckedAt: null, probing: false,
    downSince: null, downWhat: null,
    restarting: false, lastRestartAt: null, vainRestarts: 0,
    transcoding: false, lastProgressAt: null, measuredBps: null, neededBps: null, retryAsked: false, lastReloadAt: null,
    ...over,
  };
}

/** Un transcodage arrêté depuis `ms`, chemin du flux joignable et sondé depuis. */
function transcodeStalled(ms: number, over: Partial<RecoveryInput> = {}): RecoveryInput {
  return playing({
    stalledSince: T - ms, ahead: 0, source: "ok", sourceCheckedAt: T - ms + STALL_GRACE_MS + 100,
    transcoding: true, lastProgressAt: T - ms, ...over,
  });
}

const back = playing({ stalledSince: T - 60_000, source: "ok", sourceCheckedAt: T - 10, downSince: T - 70_000, downWhat: "media" });
const down = transcodeStalled(30_000, { source: "down", sourceCulprit: "media", downSince: T - 30_000, downWhat: "media", sourceCheckedAt: T - 1000 });

/** Les cas de `playbackRecovery.test.ts`, `playbackRecovery.transcode.test.ts` et `serverOutage.test.ts`. */
const SCRIPTED: Array<[string, RecoveryInput]> = [
  ["la lecture avance : rien à dire", playing()],
  ["avant la première image", playing({ started: false, stalledSince: T - 60_000 })],
  ["après la fin", playing({ ended: true, lostSince: T - 1 })],
  ["ce qui est chargé fond : pas encore de sonde", playing({ starvingSince: T - STARVING_PROBE_MS + 1 })],
  ["ce qui est chargé fond : une sonde", playing({ starvingSince: T - STARVING_PROBE_MS })],
  ["Jellyfin à terre, la lecture continue", playing({ source: "down", sourceCulprit: "media", sourceCheckedAt: T - PROBE_EVERY_MS, ahead: 34, downSince: T - 9000 })],
  ["Tentacle seul à terre, flux direct", playing({ tentacle: "down", source: "ok", sourceCheckedAt: T - 60_000 })],
  ["Tentacle à terre derrière le proxy", playing({ tentacle: "down", source: "down", sourceCulprit: "tentacle", sourceCheckedAt: T - 100, ahead: 22 })],
  ["un arrêt bref ne dit rien", playing({ stalledSince: T - STALL_GRACE_MS + 1 })],
  ["une pause ne dit rien", playing({ stalledSince: T - 60_000, paused: true })],
  ["arrêt sans sonde récente", playing({ stalledSince: T - STALL_GRACE_MS, source: "ok", sourceCheckedAt: T - 60_000 })],
  ["une sonde en vol n'en relance pas une autre", playing({ stalledSince: T - 5000, probing: true })],
  ["source à terre : on attend", playing({ stalledSince: T - 30_000, source: "down", sourceCulprit: "media", downSince: T - 40_000, downWhat: "media", sourceCheckedAt: T - 1000 })],
  ["source à terre : sondes espacées", playing({ stalledSince: T - 30_000, source: "down", sourceCulprit: "media", downSince: T - 40_000, downWhat: "media", sourceCheckedAt: T - PROBE_EVERY_MS })],
  ["Tentacle à terre derrière le proxy, arrêtée", playing({ stalledSince: T - 10_000, source: "down", sourceCulprit: "tentacle", sourceCheckedAt: T - 100 })],
  ["le serveur revient : relance immédiate", back],
  ["une sonde d'avant l'arrêt ne vaut rien", playing({ stalledSince: T - 8000, source: "ok", sourceCheckedAt: T - 9000, downSince: T - 20_000, downWhat: "media" })],
  ["la source perdue, serveur joignable", playing({ lostSince: T - 500, source: "ok", sourceCheckedAt: T - 100 })],
  ["un arrêt sans coupable : le remplissage d'abord", playing({ stalledSince: T - SLOW_RESTART_AFTER_MS + 1, source: "ok", sourceCheckedAt: T - 100 })],
  ["un arrêt sans coupable : la relance ensuite", playing({ stalledSince: T - SLOW_RESTART_AFTER_MS, source: "ok", sourceCheckedAt: T - 100 })],
  ["une relance à la fois", { ...back, restarting: true }],
  ["le flux relancé a besoin de temps", { ...back, lastRestartAt: T - RESTART_COOLDOWN_MS + 1 }],
  ["le temps laissé est passé", { ...back, lastRestartAt: T - RESTART_COOLDOWN_MS }],
  ["une relance garde l'incident ouvert", playing({ openSince: T - 30_000, source: "ok", sourceCheckedAt: T - 100, lastRestartAt: T - RESTART_COOLDOWN_MS })],
  ["le flux relancé n'a pas encore avancé", playing({ openSince: T - 5000, restarting: true, downSince: T - 60_000, downWhat: "media", source: "ok", sourceCheckedAt: T - 5000 })],
  ["relances vaines : la main à l'utilisateur", playing({ lostSince: T - 60_000, source: "ok", sourceCheckedAt: T - 10, vainRestarts: MAX_VAIN_RESTARTS })],
  ["transcodage : avant la sonde", transcodeStalled(STALL_GRACE_MS, { source: "unknown", sourceCheckedAt: null })],
  ["transcodage : la patience (grâce)", transcodeStalled(STALL_GRACE_MS)],
  ["transcodage : la patience (12 s)", transcodeStalled(SLOW_RESTART_AFTER_MS)],
  ["transcodage : la patience (30 s moins un)", transcodeStalled(NUDGE_AFTER_MS - 1)],
  ["transcodage : une minute, rechargé il y a peu", transcodeStalled(60_000, { lastReloadAt: T - 1000 })],
  ["transcodage : presque deux minutes, rechargé il y a peu", transcodeStalled(NO_PROGRESS_MS - 1, { lastReloadAt: T - 1000 })],
  ["transcodage : trente secondes, la même session rechargée", transcodeStalled(NUDGE_AFTER_MS)],
  ["transcodage : rechargé il y a moins d'une période", transcodeStalled(90_000, { lastReloadAt: T - NUDGE_AFTER_MS + 1 })],
  ["transcodage : rechargé il y a une période", transcodeStalled(90_000, { lastReloadAt: T - NUDGE_AFTER_MS })],
  ["transcodage : des données arrivent", transcodeStalled(90_000, { lastProgressAt: T - 5000 })],
  ["transcodage : deux minutes sans rien", transcodeStalled(NO_PROGRESS_MS)],
  ["transcodage : la mémoire qui grossit repousse l'échéance", transcodeStalled(200_000, { lastProgressAt: T - 30_000 })],
  ["transcodage : une progression d'avant l'arrêt ne compte pas (avant)", transcodeStalled(NO_PROGRESS_MS - 1, { lastProgressAt: T - 600_000 })],
  ["transcodage : une progression d'avant l'arrêt ne compte pas (à l'échéance)", transcodeStalled(NO_PROGRESS_MS, { lastProgressAt: T - 600_000 })],
  ["transcodage : le réseau mesuré sous le palier", transcodeStalled(30_000, { measuredBps: 3 * MB, neededBps: 8 * MB, lastProgressAt: T - 2000 })],
  ["transcodage : le réseau mesuré assez large", transcodeStalled(30_000, { measuredBps: 90 * MB, neededBps: 8 * MB })],
  ["transcodage : « Réessayer » avant la sonde", transcodeStalled(NO_PROGRESS_MS + 5000, { retryAsked: true, sourceCheckedAt: null })],
  ["transcodage : « Réessayer », serveur joignable", transcodeStalled(NO_PROGRESS_MS + 5000, { retryAsked: true })],
  ["transcodage : la source perdue n'est pas de la patience", transcodeStalled(5000, { lostSince: T - 500, sourceCheckedAt: T - 100 })],
  ["transcodage : Jellyfin à terre", down],
  ["transcodage : Jellyfin de retour", { ...down, source: "ok", sourceCheckedAt: T - 10 }],
  ["direct : un arrêt sans mesure", transcodeStalled(SLOW_RESTART_AFTER_MS, { transcoding: false })],
  ["direct : le réseau mesuré sous le débit du fichier", transcodeStalled(60_000, { transcoding: false, measuredBps: 12 * MB, neededBps: 40 * MB })],
  ["direct : « Réessayer » relance même un réseau trop lent", transcodeStalled(60_000, { transcoding: false, measuredBps: 12 * MB, neededBps: 40 * MB, retryAsked: true })],
  ["transcodage : le réseau trop lent, deux minutes sans rien", transcodeStalled(NO_PROGRESS_MS, { measuredBps: 3 * MB, neededBps: 8 * MB })],
  ["transcodage : le réseau trop lent, la même session rechargée", transcodeStalled(NUDGE_AFTER_MS, { measuredBps: 3 * MB, neededBps: 8 * MB })],
  ["direct : un arrêt relancé, pas encore reparti", playing({ openSince: T - 5000, restarting: true, source: "ok", sourceCheckedAt: T - 100 })],
  ["panne dite par le serveur, l'image tient", playing({ transcoding: true, ahead: 20, source: "down", sourceCulprit: "media", sourceCheckedAt: T, downSince: T, downWhat: "media" })],
  ["retour dit par le serveur, image arrêtée au bout de sa réserve", playing({ transcoding: true, stalledSince: T - 10_000, source: "ok", sourceCheckedAt: T, downSince: T - 50_000, downWhat: "media" })],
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
/** `rare` une fois sur `one`, sinon `usual`. */
const mostly = <V,>(usual: V, rare: V, one = 8): V => (random() * one < 1 ? rare : usual);
const ago = (list: ReadonlyArray<number | null>): number | null => {
  const ms = pick(list);
  return ms === null ? null : T - ms;
};

const HEALTH: Health[] = ["ok", "ok", "down", "unknown"];
const CULPRITS: Array<Culprit | null> = [null, null, "media", "tentacle"];
const BPS: Array<[number | null, number | null]> = [
  [null, null], [null, null], [3 * MB, 8 * MB], [90 * MB, 8 * MB], [8 * MB, 8 * MB], [0, 8 * MB], [3 * MB, null], [null, 8 * MB], [3 * MB, 0], [-1, 8 * MB], [2.5 * MB, 2.5 * MB + 0.5],
];

const RANDOM: Array<[string, RecoveryInput]> = [];
for (let i = 0; i < 330; i++) {
  const [measuredBps, neededBps] = pick(BPS);
  const input: RecoveryInput = {
    now: T,
    started: mostly(true, false, 25), paused: mostly(false, true, 12), ended: mostly(false, true, 25),
    stalledSince: ago([null, STALL_GRACE_MS - 1, STALL_GRACE_MS, 8000, SLOW_RESTART_AFTER_MS - 1, SLOW_RESTART_AFTER_MS, 30_000, 60_000, NO_PROGRESS_MS - 1, NO_PROGRESS_MS, 200_000]),
    lostSince: ago([null, null, null, 500, 60_000]),
    openSince: ago([null, null, null, 5000, 30_000]),
    ahead: pick([0, 10, 34.5]),
    starvingSince: ago([null, STARVING_PROBE_MS - 1, STARVING_PROBE_MS, 45_000]),
    tentacle: pick(HEALTH), source: pick(HEALTH), sourceCulprit: pick(CULPRITS),
    sourceCheckedAt: ago([null, 0, 10, 100, 1000, PROBE_EVERY_MS - 1, PROBE_EVERY_MS, 9000, 29_999, 30_000, 60_000, 130_000]),
    probing: mostly(false, true, 6),
    downSince: ago([null, null, 9000, 70_000]), downWhat: pick(CULPRITS),
    restarting: mostly(false, true, 8),
    lastRestartAt: ago([null, RESTART_COOLDOWN_MS - 1, RESTART_COOLDOWN_MS, 45_000]),
    vainRestarts: pick([0, 0, 1, MAX_VAIN_RESTARTS, 3]),
    transcoding: random() < 0.5,
    lastProgressAt: ago([null, 2000, NUDGE_AFTER_MS - 1, NUDGE_AFTER_MS, 600_000]),
    measuredBps, neededBps,
    retryAsked: mostly(false, true, 7),
    lastReloadAt: ago([null, null, 1000, NUDGE_AFTER_MS - 1, NUDGE_AFTER_MS]),
  };
  RANDOM.push([`balayage ${i}`, input]);
}

const INPUTS = [...SCRIPTED, ...RANDOM].map(([name, input]) => ({ name, input }));

describe("reprise d'une lecture (téléviseurs) — parité", () => {
  parityCases("playback/recovery.playbackRecovery.cases.json", INPUTS, (input) => ({
    decision: decideRecovery(input),
    shortfall: networkShortfall(input.measuredBps, input.neededBps),
    // « Rien depuis » : la dernière progression, sinon l'arrêt, sinon l'heure même.
    nudge: nudge(input.now, input.lastProgressAt ?? input.stalledSince ?? input.now, input.lastReloadAt),
  }));
});
