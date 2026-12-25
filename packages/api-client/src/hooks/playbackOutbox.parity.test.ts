/**
 * Parité de la file persistée des rapports avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/outbox.rs` et
 * `outbox_flush.rs`) — cas communs
 * `core/parity/playback/tracking.outbox.cases.json`.
 *
 * Un cas est un SCÉNARIO : une suite de gestes (noter, confirmer, vider,
 * avancer l'horloge, changer de session, écrire le stockage de l'extérieur).
 * Après chaque geste on relève ce qu'il rend et le TEXTE du stockage : c'est
 * lui que les deux moteurs doivent écrire à l'identique.
 */
import { describe } from "vitest";
import type { PlaybackStateDto } from "@tentacle-tv/shared";
import {
  LIVE_NOTE_MS, OUTBOX_KEY, OUTBOX_MAX_AGE_MS, OUTBOX_MAX_ATTEMPTS,
  configurePlaybackOutbox, flushPlaybackOutbox, notePlaybackLive, notePlaybackStop, readPlaybackOutbox, settlePlayback,
  type OutboxOwner,
} from "./playbackOutbox";

import { parityCases } from "@tentacle-tv/core/parity";

/** Ce que Jellyfin répond de la dernière lecture d'un titre ; "throw" : il ne répond pas. */
type Answer = number | null | "gone" | "throw";
type Step =
  | { op: "configure" }
  | { op: "owner"; owner: OutboxOwner | null }
  | { op: "advance"; ms: number }
  | { op: "store"; raw: string | null }
  | { op: "live"; state: PlaybackStateDto; edge: boolean }
  | { op: "stop"; state: PlaybackStateDto }
  | { op: "settle"; itemId: string; recordedAt: number };
/** `during` : ce qui arrive PENDANT que le vidage attend le serveur (« lastPlayedAt:<id> », « sendStop:<id> »). */
type Flush = { op: "flush"; lastPlayedAt: Record<string, Answer>; sendStop: Record<string, boolean>; during: Record<string, Step[]> };
type Op = Step | Flush;

const START = 1_000_000;
const ME: OutboxOwner = { userId: "u1", deviceId: "tv1" };
const OTHER_USER: OutboxOwner = { userId: "u2", deviceId: "tv1" };
const OTHER_DEVICE: OutboxOwner = { userId: "u1", deviceId: "tv2" };
const EXTERNAL = "(écrit de l'extérieur)";

const state = (itemId: string, seconds: number): PlaybackStateDto => ({
  itemId, mediaSourceId: itemId, playMethod: "DirectPlay", positionTicks: seconds * 10_000_000, isPaused: false,
});
const full = (itemId: string, seconds: number): PlaybackStateDto => ({
  itemId, mediaSourceId: `${itemId}-source`, playSessionId: "ps1", playMethod: "Transcode", positionTicks: seconds * 10_000_000,
  isPaused: true, audioStreamIndex: 1, subtitleStreamIndex: -1, canSeek: true,
});
const live = (itemId: string, seconds: number, edge = false): Step => ({ op: "live", state: state(itemId, seconds), edge });
const stop = (itemId: string, seconds: number): Step => ({ op: "stop", state: state(itemId, seconds) });
const advance = (ms: number): Step => ({ op: "advance", ms });
const settle = (itemId: string, recordedAt: number): Step => ({ op: "settle", itemId, recordedAt });
const flush = (over: Partial<Omit<Flush, "op">> = {}): Flush => ({ op: "flush", lastPlayedAt: {}, sendStop: {}, during: {}, ...over });
/** Une entrée telle que la file l'écrit. */
const entry = (itemId: string, seconds: number, over: Record<string, unknown> = {}): Record<string, unknown> => ({
  state: state(itemId, seconds), owner: ME, kind: "stop", recordedAt: START, attempts: 0, ...over,
});

const SCRIPTS: Array<{ name: string; input: Op[] }> = [
  { name: "l'arrêt est gardé jusqu'à ce que le serveur l'ait pris, puis retiré", input: [stop("a", 120), settle("a", START)] },
  { name: "une entrée plus récente survit à la confirmation d'une plus ancienne", input: [stop("a", 120), advance(5_000), live("a", 10), settle("a", START)] },
  { name: "la position en cours : au fil de l'eau, et tout de suite à un bord", input: [live("a", 10), advance(LIVE_NOTE_MS - 1), live("a", 11), live("a", 12, true), advance(LIVE_NOTE_MS), live("a", 14)] },
  { name: "changer de titre note tout de suite", input: [live("a", 10), advance(10), live("b", 3), advance(10), live("a", 11), live("a", 12)] },
  { name: "sans session, rien n'est noté", input: [{ op: "owner", owner: null }, live("a", 10), stop("a", 10), { op: "owner", owner: ME }, stop("a", 11)] },
  { name: "une file reconfigurée oublie la lecture en cours, pas les entrées", input: [live("a", 10), { op: "configure" }, advance(100), live("a", 11), flush()] },
  { name: "rejouer l'arrêt d'une lecture que l'app n'a pas pu finir", input: [live("a", 300), live("b", 50), stop("b", 60), settle("b", START), flush()] },
  { name: "ne jamais écraser une lecture plus récente du titre", input: [stop("a", 300), flush({ lastPlayedAt: { a: START + 60_000 } })] },
  { name: "une lecture du titre à l'instant de la note, ou avant : l'arrêt part", input: [stop("a", 300), stop("b", 30), flush({ lastPlayedAt: { a: START, b: START - 1 } })] },
  { name: "le rapport d'un autre compte est jeté sans être envoyé", input: [stop("a", 300), { op: "owner", owner: OTHER_USER }, stop("b", 30), flush()] },
  { name: "le rapport d'un autre appareil est jeté sans être envoyé", input: [stop("a", 300), { op: "owner", owner: OTHER_DEVICE }, flush()] },
  { name: "le titre en cours de lecture n'est pas touché", input: [live("a", 300), stop("b", 30), flush()] },
  { name: "sans session, le vidage ne fait rien — même d'une entrée périmée", input: [stop("a", 300), advance(OUTBOX_MAX_AGE_MS + 1), { op: "owner", owner: null }, flush(), { op: "owner", owner: ME }, flush()] },
  { name: "serveur muet : tout reste ; envoi refusé : une tentative de plus", input: [stop("a", 300), stop("b", 30), flush({ lastPlayedAt: { a: "throw" } }), flush({ sendStop: { a: false, b: false } }), flush({ sendStop: { a: false } })] },
  { name: "serveur muet au second titre : le premier est parti, le reste attend", input: [stop("a", 300), stop("b", 30), stop("c", 3), flush({ lastPlayedAt: { b: "throw" } })] },
  {
    name: "trop vieux, trop tenté, ou d'un titre disparu : abandonné",
    input: [
      stop("old", 1), advance(OUTBOX_MAX_AGE_MS + 1), stop("gone", 1), stop("tired", 1),
      {
        op: "store",
        raw: JSON.stringify({
          old: entry("old", 1),
          gone: entry("gone", 1, { recordedAt: START + OUTBOX_MAX_AGE_MS + 1 }),
          tired: entry("tired", 1, { recordedAt: START + OUTBOX_MAX_AGE_MS + 1, attempts: OUTBOX_MAX_ATTEMPTS }),
        }),
      },
      flush({ lastPlayedAt: { gone: "gone" } }),
    ],
  },
  { name: "à l'âge limite exactement, le rapport part encore", input: [stop("a", 1), advance(OUTBOX_MAX_AGE_MS), flush()] },
  { name: "vingt envois refusés, puis l'abandon", input: [stop("a", 1), ...Array.from({ length: OUTBOX_MAX_ATTEMPTS }, () => flush({ sendStop: { a: false } })), flush()] },
  { name: "une entrée remplacée pendant l'attente du serveur ne part pas", input: [stop("a", 300), flush({ during: { "lastPlayedAt:a": [advance(1_000), live("a", 5)] } })] },
  { name: "le titre redevenu « en cours » pendant l'attente ne part pas", input: [stop("a", 300), stop("b", 30), flush({ during: { "lastPlayedAt:a": [live("b", 30, true)] } })] },
  { name: "un arrêt plus récent noté pendant l'envoi reste dans la file", input: [stop("a", 300), flush({ during: { "sendStop:a": [advance(500), stop("a", 310)] } })] },
  { name: "un envoi refusé d'une entrée remplacée entre-temps ne compte pas", input: [stop("a", 300), flush({ sendStop: { a: false }, during: { "sendStop:a": [advance(500), stop("a", 310)] } })] },
  { name: "l'horloge avance pendant le vidage : le titre suivant est devenu trop vieux", input: [stop("a", 300), stop("b", 30), flush({ during: { "lastPlayedAt:a": [advance(OUTBOX_MAX_AGE_MS + 1)] } })] },
  { name: "la session change pendant le vidage : celle du départ fait foi", input: [stop("a", 300), stop("b", 30), flush({ during: { "lastPlayedAt:a": [{ op: "owner", owner: OTHER_USER }] } })] },
  { name: "« __proto__ » est une entrée comme une autre", input: [stop("__proto__", 30), stop("a", 10), flush()] },
  { name: "« toString » n'est pas une entrée tant qu'elle n'est pas notée", input: [stop("a", 10), settle("toString", START), stop("toString", 5), settle("toString", START)] },
  { name: "des identifiants numériques : l'ordre des clés de JavaScript", input: [stop("b", 1), stop("10", 2), stop("2", 3), stop("a", 4), flush({ sendStop: { "10": false } }), stop("2", 5)] },
  { name: "confirmer : une marque plus ancienne, égale, plus récente, un titre inconnu", input: [stop("a", 1), advance(10), stop("a", 2), settle("a", START), settle("x", START + 10), settle("a", START + 10), stop("b", 3), settle("b", START + 99)] },
  { name: "un état complet garde tous ses champs, dans l'ordre", input: [{ op: "stop", state: full("a", 1826.5) }, { op: "live", state: full("b", 0.00000015), edge: true }, flush()] },
  { name: "un stockage illisible vaut une file vide", input: [{ op: "store", raw: "{pas du json" }, flush(), stop("a", 1), { op: "store", raw: "null" }, stop("b", 2), { op: "store", raw: "42" }, flush(), { op: "store", raw: "[]" }, stop("c", 3), { op: "store", raw: "" }, stop("d", 4), { op: "store", raw: null }, settle("d", START)] },
  { name: "un stockage écrit de l'extérieur est relu à chaque geste", input: [{ op: "store", raw: JSON.stringify({ z: entry("z", 9), "7": entry("7", 7, { kind: "live" }) }) }, stop("a", 1), settle("z", START), flush()] },
];

// Des scénarios tirés au sort (suite déterministe de Park–Miller) : neuf gestes
// sur quatre titres, l'horloge suivie pour viser des marques qui existent.
let seed = 20261112;
const pick = (bound: number): number => {
  seed = (seed * 48_271) % 2_147_483_647;
  return seed % bound;
};
const IDS = ["a", "b", "7", "__proto__"];
const OWNERS: Array<OutboxOwner | null> = [ME, ME, ME, OTHER_USER, null];
for (let round = 0; round < 36; round++) {
  let now = START;
  const marks: number[] = [START];
  const ops: Op[] = [];
  const simple = (): Step => {
    const id = IDS[pick(IDS.length)];
    switch (pick(7)) {
      case 0: return live(id, pick(600), pick(3) === 0);
      case 1: case 2: marks.push(now); return stop(id, pick(600));
      case 3: { const ms = [1, LIVE_NOTE_MS - 1, LIVE_NOTE_MS, 60_000, OUTBOX_MAX_AGE_MS][pick(5)]; now += ms; return advance(ms); }
      case 4: return settle(id, marks[pick(marks.length)]);
      case 5: return { op: "owner", owner: OWNERS[pick(OWNERS.length)] };
      default: return live(id, pick(600));
    }
  };
  for (let index = 0; index < 9; index++) {
    if (pick(3) !== 0) {
      ops.push(simple());
      continue;
    }
    const lastPlayedAt: Record<string, Answer> = {};
    const sendStop: Record<string, boolean> = {};
    const during: Record<string, Step[]> = {};
    for (const id of IDS) {
      const answer = ([null, null, "gone", "throw", now + 60_000, START - 1, now] as Answer[])[pick(7)];
      if (answer !== null) lastPlayedAt[id] = answer;
      if (pick(3) === 0) sendStop[id] = false;
      if (pick(5) === 0) during[`${pick(2) === 0 ? "lastPlayedAt" : "sendStop"}:${id}`] = [simple(), simple()];
    }
    ops.push(flush({ lastPlayedAt, sendStop, during }));
  }
  SCRIPTS.push({ name: `tirage ${round} : ${ops.map((op) => op.op).join(", ")}`, input: ops });
}

interface Outcome {
  ret: unknown;
  stored: string | null;
  keys: string[];
  asked?: string[];
  sent?: string[];
}

async function play(script: Op[]): Promise<Outcome[]> {
  let now = START;
  let owner: OutboxOwner | null = ME;
  const content = new Map<string, string>();
  const storage = {
    getItem: (key: string) => content.get(key) ?? null,
    setItem: (key: string, value: string) => void content.set(key, value),
    removeItem: (key: string) => void content.delete(key),
  };
  const configure = (): void => configurePlaybackOutbox(storage, () => owner, () => now);
  configure();
  const apply = (step: Step): unknown => {
    switch (step.op) {
      case "configure": configure(); return null;
      case "owner": owner = step.owner; return null;
      case "advance": now += step.ms; return null;
      case "store":
        if (step.raw === null) content.delete(OUTBOX_KEY);
        else content.set(OUTBOX_KEY, step.raw);
        return null;
      case "live": notePlaybackLive(step.state, step.edge); return null;
      case "stop": return notePlaybackStop(step.state);
      case "settle": settlePlayback(step.itemId, step.recordedAt); return null;
    }
  };
  const outcomes: Outcome[] = [];
  for (const op of script) {
    if (op.op !== "flush") {
      const ret = apply(op);
      // Un contenu écrit de l'extérieur n'est pas celui de la file : on ne le compare pas.
      outcomes.push({ ret, stored: op.op === "store" ? EXTERNAL : content.get(OUTBOX_KEY) ?? null, keys: Object.keys(readPlaybackOutbox()) });
      continue;
    }
    const asked: string[] = [];
    const sent: string[] = [];
    const ret = await flushPlaybackOutbox({
      lastPlayedAt: (itemId) => {
        asked.push(itemId);
        for (const step of op.during[`lastPlayedAt:${itemId}`] ?? []) apply(step);
        const answer = op.lastPlayedAt[itemId] ?? null;
        return answer === "throw" ? Promise.reject(new Error("réseau")) : Promise.resolve(answer);
      },
      sendStop: (stopped) => {
        sent.push(stopped.itemId);
        for (const step of op.during[`sendStop:${stopped.itemId}`] ?? []) apply(step);
        return Promise.resolve(op.sendStop[stopped.itemId] ?? true);
      },
    });
    outcomes.push({ ret, asked, sent, stored: content.get(OUTBOX_KEY) ?? null, keys: Object.keys(readPlaybackOutbox()) });
  }
  configurePlaybackOutbox(null, () => null);
  return outcomes;
}

// Le vidage est asynchrone, le harnais ne l'est pas : les scénarios sont joués d'abord.
const PLAYED = new Map<Op[], Outcome[]>();
for (const script of SCRIPTS) PLAYED.set(script.input, await play(script.input));

describe("file persistée des rapports — parité", () => {
  parityCases("playback/tracking.outbox.cases.json", SCRIPTS, (script) => {
    const outcomes = PLAYED.get(script);
    if (!outcomes) throw new Error("scénario non joué");
    return outcomes;
  });
  parityCases("playback/tracking.outboxConstants.cases.json", [{ name: "les constantes de la file", input: null }], () => ({
    key: OUTBOX_KEY, liveNoteMs: LIVE_NOTE_MS, maxAgeMs: OUTBOX_MAX_AGE_MS, maxAttempts: OUTBOX_MAX_ATTEMPTS,
  }));
});
