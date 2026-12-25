/**
 * Parité de la REPRISE d'une session d'Octave avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/resume.rs`) — cas communs
 * `core/parity/octave/resume-save.cases.json` et `resume-revive.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { wrapTracks } from "./queueEntries";
import { createQueue, enqueue, playNext, type QueueState, type RepeatMode } from "./queueModel";
import { revivePlayback, savePlayback, type SavedPlayback } from "./octaveResume";
import { INITIAL_SNAPSHOT } from "./playerState";
import { canonical, expandTracks, fnv1a, seededRandom, trackOf, type TrackSpec } from "./octaveParityKit.parity.test";

/** La file se décrit par sa RECETTE (la parité de la file est prouvée à part) : les cas restent légers. */
interface QueueRecipe {
  uidSeq: number;
  random: number[];
  tracks: TrackSpec[];
  startIndex: number;
  options: { shuffle: boolean; repeat: RepeatMode; contextId: string | null };
  playNext: TrackSpec[];
  enqueue: TrackSpec[];
  /** Le curseur forcé après coup (une file abîmée), sinon `null`. */
  cursor: number | null;
}

interface SaveInput {
  recipe: QueueRecipe;
  hasCurrent: boolean;
  positionMs: number;
  max: number | null;
}

const queues = new Map<QueueRecipe, QueueState>();

function recipe(size: number, cursor: number, shuffle: boolean, seed: number, forced: number | null = null): QueueRecipe {
  const rand = seededRandom(seed);
  const random = Array.from({ length: 8 }, () => rand());
  let draw = 0;
  const made: QueueRecipe = {
    uidSeq: Number.parseInt((wrapTracks([trackOf("jf:probe")])[0] as { uid: string }).uid.slice(1), 36),
    random,
    tracks: [{ range: [0, size], kind: seed % 2 ? "jf" : "ext" }],
    startIndex: cursor,
    options: { shuffle, repeat: seed % 3 === 0 ? "all" : "off", contextId: seed % 4 === 0 ? null : `playlist:p${seed}` },
    playNext: size > 0 && seed % 2 === 0 ? ["jf:u1"] : [],
    enqueue: size > 0 && seed % 2 === 0 ? ["ext:u2|u", "jf:u3"] : [],
    cursor: forced,
  };
  let q = createQueue(expandTracks(made.tracks), cursor, { ...made.options, random: () => random[draw++ % random.length] as number });
  q = enqueue(playNext(q, expandTracks(made.playNext)), expandTracks(made.enqueue));
  queues.set(made, forced === null ? q : { ...q, cursor: forced });
  return made;
}

const SAVES: ParityInput<SaveInput>[] = [
  ...[0, 1, 3, 25, 199, 200, 201, 260, 600, 9000].flatMap((size, s) =>
    [0, Math.floor(size / 2), size - 1].filter((cursor, i, all) => cursor >= 0 && all.indexOf(cursor) === i).map((cursor, c) => ({
      name: `file de ${size}, titre n° ${cursor}${(s + c) % 2 ? ", aléatoire" : ""}`,
      input: { recipe: recipe(size, cursor, (s + c) % 2 === 1, s * 10 + c), hasCurrent: true, positionMs: [0, 1234.4, 1234.5, 99_999.99, -5][(s + c) % 5] as number, max: null },
    }))),
  { name: "file vide", input: { recipe: recipe(0, 0, false, 1), hasCurrent: true, positionMs: 10, max: null } },
  { name: "rien en cours : rien à garder", input: { recipe: recipe(5, 2, false, 2), hasCurrent: false, positionMs: 10, max: null } },
  { name: "curseur hors de la file", input: { recipe: recipe(5, 2, false, 3, 9), hasCurrent: true, positionMs: 10, max: null } },
  { name: "borne de 5 : la fenêtre suit le titre en cours", input: { recipe: recipe(40, 30, true, 4), hasCurrent: true, positionMs: 10, max: 5 } },
  { name: "borne de 30, curseur ramené en tête", input: { recipe: recipe(60, 40, false, 6, 0), hasCurrent: true, positionMs: 2.5, max: 30 } },
  { name: "borne de 1", input: { recipe: recipe(10, 9, false, 8), hasCurrent: true, positionMs: 0.49, max: 1 } },
];

/** Ce qu'on garde, les titres réduits à leur nombre et à leur empreinte (entiers pour une petite file). */
function savedDigest(saved: SavedPlayback | null) {
  if (!saved) return null;
  const { tracks, ...rest } = saved;
  return { ...rest, trackCount: tracks.length, tracksDigest: fnv1a(tracks.map(canonical).join("\n")), tracks: tracks.length <= 6 ? tracks : null };
}

const A = trackOf("jf:a"), B = trackOf("ext:b|u"), C = trackOf("jf:c");
const good: SavedPlayback = { v: 1, tracks: [A, B, C], cursor: 1, original: [0, 2], shuffle: true, repeat: "all", contextId: "album:x", positionMs: 4200 };

const REVIVES: ParityInput<unknown>[] = [
  { name: "sauvegarde entière", input: good },
  { name: "sans `original` : un contexte entier", input: { ...good, original: undefined } },
  { name: "`original` vide", input: { ...good, original: [] } },
  { name: "`original` avec doublons, hors bornes et non entiers", input: { ...good, original: [2, 2, 7, -1, 1.5, "0", 0, 2.0] } },
  { name: "`original` qui n'est pas une liste", input: { ...good, original: "0,1" } },
  { name: "répétition inconnue", input: { ...good, repeat: "twice" } },
  { name: "répéter ce titre", input: { ...good, repeat: "one" } },
  { name: "aléatoire qui n'est pas un booléen", input: { ...good, shuffle: 1 } },
  { name: "contexte qui n'est pas un texte", input: { ...good, contextId: 12 } },
  { name: "contexte vide", input: { ...good, contextId: "" } },
  { name: "position négative", input: { ...good, positionMs: -40 } },
  { name: "position à virgule", input: { ...good, positionMs: 1234.75 } },
  { name: "position qui n'est pas un nombre", input: { ...good, positionMs: "12" } },
  { name: "position absente", input: { ...good, positionMs: undefined } },
  { name: "position au-delà de la durée : reprise au début", input: { ...good, cursor: 0, positionMs: 180_000 } },
  { name: "position juste avant la fin", input: { ...good, cursor: 0, positionMs: 179_999 } },
  { name: "titre sans durée", input: { ...good, positionMs: 999_999_999 } },
  { name: "curseur en fin de file", input: { ...good, cursor: 2 } },
  { name: "curseur hors bornes", input: { ...good, cursor: 3 } },
  { name: "curseur négatif", input: { ...good, cursor: -1 } },
  { name: "curseur à virgule", input: { ...good, cursor: 1.5 } },
  { name: "curseur qui n'est pas un nombre", input: { ...good, cursor: "1" } },
  { name: "version inconnue", input: { ...good, v: 2 } },
  { name: "version absente", input: { ...good, v: undefined } },
  { name: "aucun titre", input: { ...good, tracks: [] } },
  { name: "titres qui ne sont pas une liste", input: { ...good, tracks: { 0: A } } },
  { name: "un titre sans clé", input: { ...good, tracks: [A, { title: "x", artists: [] }] } },
  { name: "un titre sans artistes", input: { ...good, tracks: [A, { key: "jf:z", title: "x" }] } },
  { name: "un titre dont le titre n'est pas un texte", input: { ...good, tracks: [{ key: "jf:z", title: 4, artists: [] }] } },
  { name: "un titre nul", input: { ...good, tracks: [A, null] } },
  { name: "un titre réduit au minimum, avec un champ inconnu", input: { ...good, cursor: 0, tracks: [{ key: "ext:demo:m", title: "m", artists: [], futureField: [1] }] } },
  { name: "pas de sauvegarde", input: null },
  { name: "un texte", input: "v1" },
  { name: "une liste", input: [good] },
  { name: "un objet vide", input: {} },
];

describe("reprise d'une session d'Octave — parité", () => {
  parityCases("octave/resume-save.cases.json", SAVES, (input) =>
    savedDigest(savePlayback({ ...INITIAL_SNAPSHOT, queue: queues.get(input.recipe) as QueueState, current: input.hasCurrent ? A : null }, input.positionMs, ...(input.max === null ? [] : [input.max]))));

  // Les `uid` d'une file refaite sortent d'un compteur du module : les cas se jouent UNE fois, dans l'ordre.
  let reviveSeq = 0;
  const revived = new Map<unknown, unknown>();
  for (const { input } of REVIVES) {
    const out = revivePlayback(JSON.parse(JSON.stringify(input ?? null)));
    const duration = out ? (out.queue.items[out.queue.cursor]?.track.durationMs ?? null) : null;
    revived.set(input, { reviveSeq, revived: out, restoredAt: out ? (duration !== null && out.positionMs >= duration ? 0 : out.positionMs) : null });
    reviveSeq += out?.queue.items.length ?? 0;
  }
  parityCases("octave/resume-revive.cases.json", REVIVES, (input) => revived.get(input));
});
