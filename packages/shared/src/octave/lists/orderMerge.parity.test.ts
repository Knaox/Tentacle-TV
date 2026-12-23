/**
 * Parité de la FUSION d'ordre et de la FILE D'ENVOI des ordres d'Octave avec le
 * cœur Rust (`core/crates/tentacle-core/src/octave/lists/`) — cas communs
 * `core/parity/octave/order-merge.cases.json`, `order-queue.cases.json` et
 * `order-replay.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MusicListPrefs } from "../../music";
import { fnv1a, seededRandom } from "../octaveParityKit.parity.test";
import { mergeOrder, movedKeys, withOccurrences, withoutOccurrence, type OrderMembership } from "./orderMerge";
import {
  deferOrderWrite, enqueueOrderWrite, orderWriteTarget, parseOrderQueue, pendingListPrefs, pendingShelfOrder, replayListPrefs, replayPlaylistOrder, replayShelfOrder,
  settleOrderWrite, type ListPrefsWrite, type OrderWrite, type PlaylistOrderWrite, type QueuedOrderWrite,
} from "./orderOutbox";

interface MergeInput { base: string[] | { count: number }; local: string[] | { seed: number }; remote: string[] | { seed: number }; membership: OrderMembership }

const shuffledBy = (keys: string[], rand: () => number, moves: number): string[] => {
  const out = [...keys];
  for (let i = 0; i < moves && out.length > 1; i += 1) {
    const [key] = out.splice(Math.floor(rand() * out.length), 1);
    out.splice(Math.floor(rand() * (out.length + 1)), 0, key as string);
  }
  return out;
};

/** Une grande liste se décrit par sa graine : les deux côtés la refont (`big` ci-dessous, et son pendant Rust). */
function big(count: number, seed: number): string[] {
  const keys = Array.from({ length: count }, (_, i) => `k${i}`);
  if (seed === 0) return keys;
  const rand = seededRandom(seed);
  for (let i = 0; i < 40; i += 1) {
    const from = Math.floor(rand() * keys.length);
    const [key] = keys.splice(from, 1);
    keys.splice(Math.floor(rand() * (keys.length + 1)), 0, key as string);
  }
  return keys;
}

function randomMerges(): ParityInput<MergeInput>[] {
  const out: ParityInput<MergeInput>[] = [];
  for (let seed = 1; seed <= 160; seed += 1) {
    const rand = seededRandom(seed * 104_729);
    const size = [0, 1, 2, 3, 5, 8, 12, 20][seed % 8] as number;
    const base = Array.from({ length: size }, (_, i) => `k${i}`);
    let local = shuffledBy(base, rand, Math.floor(rand() * 4));
    let remote = shuffledBy(base, rand, Math.floor(rand() * 4));
    if (seed % 3 === 0) remote = remote.filter(() => rand() > 0.2);
    if (seed % 4 === 0) remote.splice(Math.floor(rand() * (remote.length + 1)), 0, `n${seed}`, `m${seed}`);
    if (seed % 5 === 0) local = local.filter(() => rand() > 0.15);
    if (seed % 7 === 0) local.splice(Math.floor(rand() * (local.length + 1)), 0, `l${seed}`);
    if (seed % 11 === 0 && local.length > 0) local.push(local[0] as string);
    const membership: OrderMembership = seed % 2 === 0 ? "union" : "remote";
    out.push({ name: `fusion tirée n° ${seed} — ${size} clés, ${membership}`, input: { base, local, remote, membership } });
  }
  return out;
}

const MERGES: ParityInput<MergeInput>[] = [
  { name: "sans geste concurrent : exactement l'ordre local", input: { base: ["a", "b", "c", "d"], local: ["d", "a", "c", "b"], remote: ["a", "b", "c", "d"], membership: "remote" } },
  { name: "un titre apparu ailleurs reste à sa place", input: { base: ["a", "b", "c"], local: ["c", "a", "b"], remote: ["a", "x", "b", "c"], membership: "remote" } },
  { name: "un titre disparu ailleurs ne revient pas", input: { base: ["a", "b", "c"], local: ["c", "b", "a"], remote: ["a", "c"], membership: "remote" } },
  { name: "union : une clé non citée garde sa place relative", input: { base: ["a", "b", "c"], local: ["a", "z", "b", "c"], remote: ["c", "a"], membership: "union" } },
  { name: "tout vide", input: { base: [], local: [], remote: [], membership: "remote" } },
  { name: "serveur vide, union", input: { base: ["a"], local: ["b", "a"], remote: [], membership: "union" } },
  ...randomMerges(),
  ...[1, 2].flatMap((n) => (["remote", "union"] as const).map((membership) => ({ name: `grande liste de 6 000 clés, graines ${n}/${n + 10}, ${membership}`, input: { base: { count: 6000 }, local: { seed: n }, remote: { seed: n + 10 }, membership } }))),
];

const sized = (list: string[] | { count: number } | { seed: number }, count: number): string[] => (Array.isArray(list) ? list : big(count, "seed" in list ? list.seed : 0));

const prefs = (sort: MusicListPrefs["sort"], custom: MusicListPrefs["custom"]): MusicListPrefs => ({ sort, direction: "asc", custom });
const W1: OrderWrite = { kind: "listPrefs", key: "liked", prefs: prefs("title", null), base: null };
const W2: OrderWrite = { kind: "listPrefs", key: "liked", prefs: prefs("custom", [{ k: "jf:b" }, { k: "jf:a" }]), base: ["jf:a", "jf:b"] };
const W3: OrderWrite = { kind: "listPrefs", key: "liked", prefs: prefs("custom", [{ k: "jf:a" }, { k: "jf:b", r: "rec-b" }]), base: ["jf:b", "jf:a"] };
const P1: OrderWrite = { kind: "playlistOrder", playlistId: "p1", entryIds: ["e2", "e1"], keys: ["jf:b", "jf:a"], base: ["jf:a", "jf:b"] };
const P2: OrderWrite = { kind: "playlistOrder", playlistId: "p1", entryIds: ["e1", "e2"], keys: ["jf:a", "jf:b"], base: ["jf:b", "jf:a"] };
const S1: OrderWrite = { kind: "shelfOrder", section: "albums", keys: ["x", "y"], base: ["y", "x"] };

type QueueOp = { op: "enqueue"; write: OrderWrite; seq: number } | { op: "settle"; target: string; seq: number } | { op: "defer"; target: string } | { op: "parse"; raw: unknown };

const QUEUES: ParityInput<QueueOp[]>[] = [
  { name: "une écriture par cible, la base du premier geste gardée", input: [{ op: "enqueue", write: W2, seq: 1 }, { op: "enqueue", write: W3, seq: 2 }, { op: "enqueue", write: P1, seq: 3 }, { op: "enqueue", write: P2, seq: 4 }] },
  { name: "seul le tri avait changé : le glisser apporte sa base", input: [{ op: "enqueue", write: W1, seq: 1 }, { op: "enqueue", write: W2, seq: 2 }] },
  { name: "un envoi réussi ne retire que l'écriture qu'il portait", input: [{ op: "enqueue", write: S1, seq: 1 }, { op: "enqueue", write: S1, seq: 2 }, { op: "settle", target: "shelf:albums", seq: 1 }, { op: "settle", target: "shelf:albums", seq: 2 }] },
  { name: "un envoi échoué reste différé après un nouveau geste", input: [{ op: "enqueue", write: P1, seq: 1 }, { op: "defer", target: "order:p1" }, { op: "enqueue", write: P2, seq: 2 }, { op: "defer", target: "order:absent" }] },
  { name: "une file relue : le mal formé est ignoré", input: [{ op: "parse", raw: [{ target: "prefs:liked", seq: 1, write: W1 }, { target: 3, seq: 1, write: W1 }, { target: "x", seq: "1", write: W1 }, { target: "x", seq: 2, write: { kind: "other" } }, { target: "x", seq: 2 }, null, "q", { target: "shelf:albums", seq: 9, write: S1, deferred: true, extra: [1] }] }, { op: "enqueue", write: S1, seq: 10 }] },
  { name: "ce qui n'est pas une liste : une file vide", input: [{ op: "parse", raw: { 0: { target: "x", seq: 1, write: W1 } } }, { op: "parse", raw: null }, { op: "parse", raw: "[]" }] },
];

type ReplayInput =
  | { kind: "listPrefs"; write: Omit<ListPrefsWrite, "kind">; remote: MusicListPrefs }
  | { kind: "playlistOrder"; write: Omit<PlaylistOrderWrite, "kind">; fresh: { entryId: string; key: string }[] }
  | { kind: "shelfOrder"; base: string[]; keys: string[]; remote: string[] };

const lp = (base: string[] | null, custom: MusicListPrefs["custom"], sort: MusicListPrefs["sort"] = "custom") => ({ key: "liked", prefs: { sort, direction: "desc" as const, custom }, base });
const fresh = (...keys: string[]) => keys.map((key, i) => ({ entryId: `e${i}`, key }));
const po = (base: string[], keys: string[]) => ({ playlistId: "p", entryIds: keys.map((_, i) => `old${i}`), keys, base });

const REPLAYS: ParityInput<ReplayInput>[] = [
  { name: "seul le tri a changé : l'ordre personnalisé du serveur", input: { kind: "listPrefs", write: lp(null, [{ k: "a" }], "plays"), remote: prefs("custom", [{ k: "b" }, { k: "a" }]) } },
  { name: "seul le tri a changé, serveur jamais réordonné : l'ordre local", input: { kind: "listPrefs", write: lp(null, [{ k: "a" }], "plays"), remote: prefs("added", null) } },
  { name: "ordre local nul", input: { kind: "listPrefs", write: lp(["a", "b"], null), remote: prefs("custom", [{ k: "b" }]) } },
  { name: "jamais réordonnée ailleurs : rien à fusionner", input: { kind: "listPrefs", write: lp(["a", "b"], [{ k: "b" }, { k: "a" }]), remote: prefs("title", null) } },
  { name: "fusion : l'entrée locale l'emporte, l'identité d'une attente suit", input: { kind: "listPrefs", write: lp(["a", "b", "c"], [{ k: "c", r: "rec-c" }, { k: "a" }, { k: "b" }]), remote: prefs("custom", [{ k: "a" }, { k: "x", r: "rec-x" }, { k: "b" }, { k: "c" }]) } },
  { name: "fusion : une clé que ni l'un ni l'autre ne décrit", input: { kind: "listPrefs", write: lp(["a", "b"], [{ k: "b" }, { k: "a" }, { k: "z" }]), remote: prefs("custom", [{ k: "a" }]) } },
  { name: "playlist déjà dans cet ordre : rien à envoyer", input: { kind: "playlistOrder", write: po(["a", "b", "c"], ["a", "b", "c"]), fresh: fresh("a", "b", "c") } },
  { name: "playlist réordonnée hors ligne", input: { kind: "playlistOrder", write: po(["a", "b", "c"], ["c", "a", "b"]), fresh: fresh("a", "b", "c") } },
  { name: "playlist : un titre en double se distingue", input: { kind: "playlistOrder", write: po(["a", "b", "a"], ["a", "a", "b"]), fresh: fresh("a", "b", "a", "d") } },
  { name: "playlist : un titre retiré ailleurs ne revient pas", input: { kind: "playlistOrder", write: po(["a", "b", "c"], ["c", "b", "a"]), fresh: fresh("b", "c") } },
  { name: "playlist vidée ailleurs", input: { kind: "playlistOrder", write: po(["a", "b"], ["b", "a"]), fresh: [] } },
  { name: "rubrique : fusion en union", input: { kind: "shelfOrder", base: ["a", "b", "c"], keys: ["c", "a", "b"], remote: ["b", "a"] } },
  { name: "rubrique : serveur sans ordre", input: { kind: "shelfOrder", base: ["a", "b"], keys: ["b", "a"], remote: [] } },
];

describe("ordre des listes d'Octave — parité", () => {
  parityCases("octave/order-merge.cases.json", MERGES, (input) => {
    const count = Array.isArray(input.base) ? 0 : input.base.count;
    const [base, local, remote] = [sized(input.base, count), sized(input.local, count), sized(input.remote, count)];
    const merged = mergeOrder(base, local, remote, input.membership);
    const occurrences = withOccurrences(local);
    return {
      count: merged.length,
      digest: fnv1a(merged.join("\n")),
      merged: merged.length <= 40 ? merged : null,
      moved: fnv1a([...movedKeys(base, local)].sort().join("\n")),
      occurrences: fnv1a(occurrences.join("\n")),
      back: fnv1a(occurrences.map(withoutOccurrence).join("\n")),
    };
  });

  parityCases("octave/order-queue.cases.json", QUEUES, (ops) => {
    let queue: QueuedOrderWrite[] = [];
    return ops.map((op) => {
      if (op.op === "enqueue") queue = enqueueOrderWrite(queue, op.write, op.seq);
      else if (op.op === "settle") queue = settleOrderWrite(queue, op.target, op.seq);
      else if (op.op === "defer") queue = deferOrderWrite(queue, op.target);
      else queue = parseOrderQueue(op.raw);
      return {
        queue: JSON.parse(JSON.stringify(queue)) as unknown,
        target: op.op === "enqueue" ? orderWriteTarget(op.write) : null,
        pendingLiked: pendingListPrefs(queue, "liked") ?? null,
        pendingAlbums: pendingShelfOrder(queue, "albums") ?? null,
      };
    });
  });

  parityCases("octave/order-replay.cases.json", REPLAYS, (input) => {
    if (input.kind === "listPrefs") return { kind: input.kind, prefs: replayListPrefs({ kind: "listPrefs", ...input.write }, input.remote) };
    if (input.kind === "playlistOrder") return { kind: input.kind, entryIds: replayPlaylistOrder({ kind: "playlistOrder", ...input.write }, input.fresh) };
    return { kind: input.kind, keys: replayShelfOrder({ kind: "shelfOrder", section: "albums", keys: input.keys, base: input.base }, input.remote) };
  });
});
