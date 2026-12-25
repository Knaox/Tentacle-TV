/**
 * Parité d'Octave avec le cœur Rust — l'outillage commun des cas : des titres
 * ABRÉGÉS (un fichier de cas avec 9 000 titres entiers pèserait des mégaoctets)
 * et des EMPREINTES (une file de milliers d'entrées se compare par son empreinte).
 * Le test Rust refait exactement les mêmes (`octave/parity_kit.rs`).
 *
 *   « jf:12 »      un titre de la bibliothèque
 *   « ext:7 »      un titre d'extension (extension « demo »)
 *   « ext:7|u »    … marqué `unavailable` (extension d'avant)
 *   « ext:7|n »    … `playable: "no"`, raison « region »
 *   « ext:7|k »    … `playable: "unknown"`      « ext:7|y » … `playable: "yes"`
 *   « jf:12|l »    un titre de la bibliothèque qui DIT sa disponibilité (`availability: "library"`)
 *   { range: [from, count], kind, greyEvery? }  une série de titres
 */
import { describe, expect, it } from "vitest";
import type { MusicTrack } from "../music";
import { currentItem, peekNext, queueSections, type QueueState } from "./queueModel";

export type TrackSpec = string | MusicTrack | { range: [number, number]; kind: "jf" | "ext"; greyEvery?: number };

const MARKS: Record<string, Partial<MusicTrack>> = {
  u: { unavailable: "notStreamable" },
  n: { playable: "no", playableReason: "region", unavailable: "notStreamable" },
  k: { playable: "unknown" },
  y: { playable: "yes" },
  l: { availability: "library" },
};

export function trackOf(spec: string): MusicTrack {
  const [head = "", mark] = spec.split("|");
  const id = head.slice(head.indexOf(":") + 1);
  const base = head.startsWith("jf:")
    ? { key: `jf:${id}`, jellyfinId: id, external: null, title: id, artists: [], durationMs: 180_000, favorite: false }
    : { key: `ext:demo:${id}`, jellyfinId: null, external: { pluginId: "demo", id }, title: id, artists: [] };
  return { ...base, ...(mark ? MARKS[mark] : {}) } as unknown as MusicTrack;
}

export function expandTracks(specs: readonly TrackSpec[]): MusicTrack[] {
  return specs.flatMap((spec) => {
    if (typeof spec === "string") return [trackOf(spec)];
    if (!("range" in spec)) return [spec];
    const [from, count] = spec.range;
    return Array.from({ length: count }, (_, i) => trackOf(`${spec.kind}:${from + i}${spec.greyEvery && i % spec.greyEvery === spec.greyEvery - 1 ? "|u" : ""}`));
  });
}

/** FNV-1a 32 bits sur l'UTF-8, en hexadécimal. */
export function fnv1a(text: string): string {
  let hash = 0x811c9dc5;
  for (const byte of new TextEncoder().encode(text)) hash = Math.imul(hash ^ byte, 0x01000193) >>> 0;
  return hash.toString(16).padStart(8, "0");
}

/** JSON aux clés triées : le même texte que `serde_json` rend d'une valeur. */
export function canonical(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
  if (value && typeof value === "object") {
    const fields = Object.entries(value as Record<string, unknown>).filter(([, v]) => v !== undefined).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
    return `{${fields.map(([k, v]) => `${JSON.stringify(k)}:${canonical(v)}`).join(",")}}`;
  }
  return JSON.stringify(value);
}

/** Une file en une ligne : curseur, réglages, empreintes de l'ordre, du contexte, des titres, des deux files. */
export function queueDigest(q: QueueState): string {
  const sections = queueSections(q);
  const uids = (items: readonly { uid: string }[]) => items.map((item) => item.uid).join(",");
  return [
    `c=${q.cursor}`,
    `s=${q.shuffle ? 1 : 0}`,
    `r=${q.repeat}`,
    `ctx=${q.contextId ?? "-"}`,
    `n=${q.items.length}`,
    `i=${fnv1a(q.items.map((item) => `${item.uid}=${item.track.key}`).join("\n"))}`,
    `o=${fnv1a(q.original.join("\n"))}`,
    `t=${fnv1a(q.items.map((item) => canonical(item.track)).join("\n"))}`,
    `sec=${fnv1a(`${uids(sections.userQueue)}|${uids(sections.contextQueue)}`)}`,
    `cur=${currentItem(q)?.uid ?? "-"}`,
    `na=${peekNext(q, true)?.uid ?? "-"}`,
    `nm=${peekNext(q, false)?.uid ?? "-"}`,
  ].join(" ");
}

/** Un tirage reproductible (mulberry32) pour fabriquer des cas. */
export function seededRandom(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

describe("outillage de parité d'Octave", () => {
  it("abrège un titre et tient ses empreintes", () => {
    expect(trackOf("ext:7|n")).toMatchObject({ key: "ext:demo:7", playable: "no", playableReason: "region" });
    expect(expandTracks([{ range: [3, 4], kind: "ext", greyEvery: 2 }]).map((t) => t.unavailable ?? null)).toEqual([null, "notStreamable", null, "notStreamable"]);
    expect(fnv1a("")).toBe("811c9dc5");
    expect(fnv1a("a")).toBe("e40c292c");
    expect(canonical({ b: 1, a: [null, "é"] })).toBe('{"a":[null,"é"],"b":1}');
  });
});
