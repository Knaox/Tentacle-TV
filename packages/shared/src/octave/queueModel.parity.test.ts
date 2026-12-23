/**
 * Parité de la FILE de lecture d'Octave avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/queue/`) : la même suite de gestes,
 * rejouée des deux côtés — cas communs `core/parity/octave/queue.cases.json`.
 *
 * Les gestes désignent des entrées par leur `uid` : les cas sont donc
 * FABRIQUÉS en jouant le TypeScript (un tirage reproductible choisit le geste
 * d'après la file du moment), et ce qu'il rend est retenu avec eux.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicPlayableReason, MusicTrack } from "../music";
import { wrapTracks } from "./queueEntries";
import {
  advance, carryUserQueue, clearUserQueue, createQueue, cycleRepeat, enqueue, extendWith, followWith, jumpTo, moveUpcoming, patchTracks, playNext,
  previous, queueSections, removeItem, replaceTrack, setShuffle, type QueueState, type RepeatMode,
} from "./queueModel";
import { announcePlayability, refusedQueue, resetLearnedPlayability, setKeptPlayabilityLookup, type PlayabilityPatch } from "./playabilityPatch";
import { expandTracks, queueDigest, seededRandom, trackOf, type TrackSpec } from "./octaveParityKit.parity.test";

type Gesture =
  | { type: "advance"; auto: boolean }
  | { type: "previous"; positionMs: number }
  | { type: "cycleRepeat" }
  | { type: "setShuffle"; on: boolean }
  | { type: "playNext" | "enqueue"; tracks: TrackSpec[] }
  | { type: "clearUserQueue" }
  | { type: "remove" | "jumpTo"; uid: string }
  | { type: "move"; uid: string; toIndex: number }
  | { type: "followWith"; uid: string; tracks: TrackSpec[]; contextId: string }
  | { type: "extendWith"; contextId: string; tracks: TrackSpec[] }
  | { type: "patchTracks"; key: string; patch: Partial<MusicTrack> }
  | { type: "replaceTrack"; key: string; track: TrackSpec }
  | { type: "refuse"; key: string; reason: string | null }
  | { type: "launch"; tracks: TrackSpec[]; startIndex: number; contextId: string | null };

interface Scenario {
  uidSeq: number;
  random: number[];
  learned: [string, PlayabilityPatch][];
  kept: string[];
  start: { tracks: TrackSpec[]; startIndex: number; options: { shuffle?: boolean; repeat?: RepeatMode; contextId?: string | null } };
  gestures: Gesture[];
}

interface Expected {
  created: string;
  steps: string[];
  /** La file entière au bout (petits cas) : le contenu des titres aussi traverse à l'identique. */
  final: QueueState | null;
}

function apply(q: QueueState, g: Gesture, random: () => number): { queue: QueueState; outcome: string } {
  const told = (queue: QueueState) => ({ queue, outcome: queue === q ? "unchanged" : "changed" });
  switch (g.type) {
    case "advance": {
      const moved = advance(q, g.auto);
      return moved === null ? { queue: q, outcome: "end" } : { queue: moved, outcome: moved === q ? "replay" : "moved" };
    }
    case "previous": {
      const out = previous(q, g.positionMs);
      return out.kind === "restart" ? { queue: q, outcome: "restart" } : { queue: out.queue, outcome: "moved" };
    }
    case "cycleRepeat": return told({ ...q, repeat: cycleRepeat(q.repeat) });
    case "setShuffle": return told(setShuffle(q, g.on, random));
    case "playNext": return told(playNext(q, expandTracks(g.tracks)));
    case "enqueue": return told(enqueue(q, expandTracks(g.tracks)));
    case "clearUserQueue": return told(clearUserQueue(q));
    case "remove": return told(removeItem(q, g.uid));
    case "move": return told(moveUpcoming(q, g.uid, g.toIndex));
    case "jumpTo": return told(jumpTo(q, g.uid));
    case "followWith": return told(followWith(q, g.uid, expandTracks(g.tracks), g.contextId));
    case "extendWith": return told(extendWith(q, g.contextId, expandTracks(g.tracks)));
    case "patchTracks": return told(patchTracks(q, g.key, g.patch));
    case "replaceTrack": return told(replaceTrack(q, (t) => t.key === g.key, expandTracks([g.track])[0] as MusicTrack));
    case "refuse": return told(refusedQueue(q, g.key, g.reason as MusicPlayableReason | null));
    case "launch": {
      const next = createQueue(expandTracks(g.tracks), g.startIndex, { shuffle: q.shuffle, repeat: q.repeat, contextId: g.contextId, random });
      return told(carryUserQueue(q, next));
    }
  }
}

/** Le numéro du dernier `uid` donné (le prochain sera le suivant). */
function uidSeqNow(): number {
  return Number.parseInt((wrapTracks([trackOf("jf:probe")])[0] as { uid: string }).uid.slice(1), 36);
}

const pick = <T,>(rand: () => number, list: readonly T[]): T => list[Math.floor(rand() * list.length)] as T;

function someSpecs(rand: () => number, max: number): TrackSpec[] {
  const marks = ["", "", "", "|u", "|n", "|k", "|y"];
  return Array.from({ length: Math.floor(rand() * (max + 1)) }, () => {
    const id = Math.floor(rand() * 40);
    return rand() < 0.5 ? `jf:${id}` : `ext:${id}${pick(rand, marks)}`;
  });
}

function nextGesture(rand: () => number, q: QueueState): Gesture {
  const sections = queueSections(q);
  const anyUid = () => (q.items.length === 0 || rand() < 0.08 ? "q-absent" : (pick(rand, q.items) as { uid: string }).uid);
  const upcomingUid = () => {
    const pool = rand() < 0.5 && sections.userQueue.length > 0 ? sections.userQueue : sections.contextQueue.length > 0 ? sections.contextQueue : q.items;
    return pool.length === 0 ? "q-absent" : (pick(rand, pool) as { uid: string }).uid;
  };
  const anyKey = () => (q.items.length === 0 || rand() < 0.1 ? "jf:absent" : (pick(rand, q.items) as { track: MusicTrack }).track.key);
  const roll = rand();
  if (roll < 0.16) return { type: "advance", auto: rand() < 0.5 };
  if (roll < 0.26) return { type: "previous", positionMs: pick(rand, [0, 1200, 3000, 3001, 45_000]) };
  if (roll < 0.31) return { type: "cycleRepeat" };
  if (roll < 0.4) return { type: "setShuffle", on: rand() < 0.5 ? !q.shuffle : q.shuffle };
  if (roll < 0.49) return { type: "playNext", tracks: someSpecs(rand, 3) };
  if (roll < 0.58) return { type: "enqueue", tracks: someSpecs(rand, 3) };
  if (roll < 0.61) return { type: "clearUserQueue" };
  if (roll < 0.67) return { type: "remove", uid: anyUid() };
  if (roll < 0.74) return { type: "move", uid: upcomingUid(), toIndex: Math.floor(rand() * 8) - 1 };
  if (roll < 0.82) return { type: "jumpTo", uid: anyUid() };
  if (roll < 0.86) return { type: "followWith", uid: rand() < 0.8 ? (sections.current?.uid ?? "q-absent") : anyUid(), tracks: someSpecs(rand, 5), contextId: `radio:${Math.floor(rand() * 3)}` };
  if (roll < 0.9) return { type: "extendWith", contextId: rand() < 0.8 ? (q.contextId ?? "radio:0") : "radio:other", tracks: someSpecs(rand, 5) };
  if (roll < 0.93) return { type: "patchTracks", key: anyKey(), patch: { favorite: rand() < 0.5 } };
  if (roll < 0.95) return { type: "replaceTrack", key: anyKey(), track: `jf:${Math.floor(rand() * 40)}` };
  if (roll < 0.98) return { type: "refuse", key: anyKey(), reason: pick(rand, [null, "region", "futureReason"]) };
  return { type: "launch", tracks: someSpecs(rand, 6), startIndex: Math.floor(rand() * 6), contextId: pick(rand, [null, "album:a1", "playlist:liked"]) };
}

const results = new Map<Scenario, Expected>();

function play(name: string, seed: number, start: Scenario["start"], steps: number | Gesture[], env: Pick<Scenario, "learned" | "kept"> = { learned: [], kept: [] }): ParityInput<Scenario> {
  const rand = seededRandom(seed);
  const random = Array.from({ length: 16 }, () => rand());
  let draw = 0;
  const drawn = () => random[draw++ % random.length] as number;
  resetLearnedPlayability();
  announcePlayability(new Map(env.learned));
  setKeptPlayabilityLookup((key) => env.kept.includes(key));
  const uidSeq = uidSeqNow();
  let queue = createQueue(expandTracks(start.tracks), start.startIndex, { ...start.options, random: drawn });
  const expected: Expected = { created: queueDigest(queue), steps: [], final: null };
  const gestures: Gesture[] = [];
  const count = typeof steps === "number" ? steps : steps.length;
  for (let i = 0; i < count; i += 1) {
    const gesture = typeof steps === "number" ? nextGesture(rand, queue) : (steps[i] as Gesture);
    const out = apply(queue, gesture, drawn);
    gestures.push(gesture);
    queue = out.queue;
    expected.steps.push(`${out.outcome} ${queueDigest(queue)}`);
  }
  if (queue.items.length <= 12) expected.final = queue;
  const scenario: Scenario = { uidSeq, random, ...env, start, gestures };
  results.set(scenario, expected);
  return { name, input: scenario };
}

const SIZES = [0, 1, 2, 3, 5, 8, 13, 30, 60];
const REPEATS: RepeatMode[] = ["off", "all", "one"];

function randomScenarios(): ParityInput<Scenario>[] {
  const out: ParityInput<Scenario>[] = [];
  for (let seed = 1; seed <= 90; seed += 1) {
    const rand = seededRandom(seed * 7919);
    const size = SIZES[seed % SIZES.length] as number;
    const greyEvery = seed % 4 === 0 ? 3 : undefined;
    const kind = seed % 3 === 0 ? "jf" : "ext";
    const tracks: TrackSpec[] = [{ range: [100, size], kind, ...(greyEvery ? { greyEvery } : {}) }];
    const options = { shuffle: seed % 2 === 0, repeat: REPEATS[seed % 3] as RepeatMode, contextId: pick(rand, [null, "album:a1", "playlist:p1", "radio:0", "liked"]) };
    const env = seed % 5 === 0
      ? { learned: [["ext:demo:101", { playable: "no", reason: "region" }], ["ext:demo:103", { playable: "yes" }], ["ext:demo:7", { playable: "no" }]] as [string, PlayabilityPatch][], kept: ["ext:demo:102", "ext:demo:101"] }
      : { learned: [], kept: [] };
    out.push(play(`suite tirée n° ${seed} — ${size} titres ${kind}${greyEvery ? ", un sur trois grisé" : ""}${options.shuffle ? ", aléatoire" : ""}, répétition ${options.repeat}`, seed, { tracks, startIndex: Math.floor(rand() * (size + 2)) - 1, options }, 24, env));
  }
  return out;
}

/** Une grande playlist : la file de milliers d'entrées se compare par ses empreintes. */
function largeScenarios(): ParityInput<Scenario>[] {
  return [1500, 9000].flatMap((size, n) => [false, true].map((shuffle) =>
    play(`grande playlist de ${size} titres${shuffle ? ", en aléatoire" : ""}`, 5000 + n * 2 + (shuffle ? 1 : 0), { tracks: [{ range: [0, size], kind: "ext", greyEvery: 11 }], startIndex: Math.floor(size / 3), options: { shuffle, repeat: "all", contextId: "playlist:big" } }, 24)));
}

const A = "jf:a", B = "jf:b", C = "jf:c", D = "jf:d";
const HAND: ParityInput<Scenario>[] = [
  play("file vide : chaque geste la laisse vide ou la fait naître", 9001, { tracks: [], startIndex: 0, options: { repeat: "all", shuffle: true } }, [
    { type: "advance", auto: true }, { type: "previous", positionMs: 0 }, { type: "clearUserQueue" }, { type: "setShuffle", on: false }, { type: "playNext", tracks: [] },
    { type: "enqueue", tracks: [A, B] }, { type: "advance", auto: false }, { type: "advance", auto: false },
  ]),
  play("répéter ce titre : la fin le rejoue, « Suivant » passe", 9002, { tracks: [A, B, C], startIndex: 1, options: { repeat: "one" } }, [
    { type: "advance", auto: true }, { type: "advance", auto: false }, { type: "advance", auto: true }, { type: "advance", auto: false },
  ]),
  play("tout répéter reboucle sur le contexte seul", 9003, { tracks: [A, B], startIndex: 1, options: { repeat: "all", contextId: "album:x" } }, [
    { type: "playNext", tracks: [C] }, { type: "enqueue", tracks: [D] }, { type: "advance", auto: true }, { type: "advance", auto: true }, { type: "advance", auto: true }, { type: "advance", auto: true },
  ]),
  play("rien de lisible : la file s'arrête au lieu de tourner", 9004, { tracks: ["ext:1|u", "ext:2|n", "ext:3|u"], startIndex: 1, options: { repeat: "all" } }, [
    { type: "advance", auto: true }, { type: "advance", auto: false }, { type: "previous", positionMs: 0 },
  ]),
  play("« Précédent » : après 3 s le titre reprend, avant il recule, en boucle il repart de la fin", 9005, { tracks: [A, "ext:1|u", B, C], startIndex: 2, options: { repeat: "all" } }, [
    { type: "previous", positionMs: 3001 }, { type: "previous", positionMs: 3000 }, { type: "previous", positionMs: 0 }, { type: "previous", positionMs: 0 },
  ]),
  play("un titre appris illisible se saute, un titre gardé se lit", 9006, { tracks: ["ext:1", "ext:2", "ext:3|u", "ext:4"], startIndex: 0, options: {} }, [
    { type: "advance", auto: true }, { type: "advance", auto: true }, { type: "refuse", key: "ext:demo:4", reason: "premium" }, { type: "advance", auto: true },
  ], { learned: [["ext:demo:2", { playable: "no", reason: "age" }]], kept: ["ext:demo:3"] }),
  play("titres riches : un champ inconnu traverse, un favori se pose partout", 9007, {
    tracks: [
      { ...trackOf("jf:r1"), album: { title: "Été", mbid: null, jellyfinId: "al1" }, futureField: { deep: [1, 2.5, "é"] } } as unknown as MusicTrack,
      { ...trackOf("ext:r2"), explicit: true, source: "soundcloud", format: null } as MusicTrack,
    ],
    startIndex: 0, options: { contextId: "search" },
  }, [
    { type: "enqueue", tracks: ["jf:r1"] }, { type: "patchTracks", key: "jf:r1", patch: { favorite: true } }, { type: "replaceTrack", key: "ext:demo:r2", track: "jf:r9" },
    { type: "refuse", key: "jf:r1", reason: null },
  ]),
];

const INPUTS = [...HAND, ...randomScenarios(), ...largeScenarios()];

describe("file de lecture d'Octave — parité", () => {
  parityCases("octave/queue.cases.json", INPUTS, (input) => results.get(input) as Expected);
});
