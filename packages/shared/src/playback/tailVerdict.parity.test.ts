/**
 * Parité du verdict de fin de média avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/tail_verdict.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { SegmentType } from "./segmentTypes";
import type { BoundsByType, RawBounds } from "./segmentChapters";
import { applyTailVerdict, tailOutros, type TailScene, type TailVerdict } from "./tailVerdict";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON (et la règle travaille sur une copie). */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
type Entries = Array<[SegmentType, RawBounds[]]>;

const min = (m: number, s = 0): number => (m * 60 + s) * 1000;
const RUNTIME = min(110);
const bound = (startMs: number, endMs: number, source: RawBounds["source"] = "jellyfin"): RawBounds => ({ startMs, endMs, source });

const SCENES: Array<[string, TailScene[]]> = [
  ["sans scène", []],
  ["une scène", [{ startMs: min(102), endMs: min(103) }]],
  ["une scène collée au début", [{ startMs: min(100, 10), endMs: min(101) }]],
  ["deux scènes", [{ startMs: min(102), endMs: min(102, 47) }, { startMs: min(108, 30), endMs: min(109, 20) }]],
  ["scène jusqu'au bout", [{ startMs: min(104), endMs: RUNTIME }]],
  ["scène à 19 999 ms du début", [{ startMs: min(100) + 19_999, endMs: min(109) }]],
  ["scène à 20 000 ms du début", [{ startMs: min(100) + 20_000, endMs: min(109, 30) }]],
  ["scènes qui se recouvrent", [{ startMs: min(102), endMs: min(106) }, { startMs: min(104), endMs: min(105) }]],
];
const CRAWLS: Array<[string, [number, number] | null]> = [
  ["sans défilement", null],
  ["défilement qui survit de 10 001 ms", [min(100, 30), min(104) + 10_001]],
  ["défilement qui survit de 10 000 ms", [min(100, 30), min(104) + 10_000]],
  ["défilement commencé après la fin du fournisseur", [min(104) + 1, min(109, 30)]],
  ["défilement commencé à la fin du fournisseur", [min(104), min(109, 30)]],
];
const PREVIEWS: Array<[string, [number, number] | undefined]> = [
  ["sans aperçu", undefined],
  ["aperçu à 20 000 ms", [min(104) + 20_000, RUNTIME]],
  ["aperçu à 20 001 ms", [min(104) + 20_001, RUNTIME]],
  ["aperçu qui finit à la fin du fournisseur", [min(103), min(104)]],
  ["aperçu qui contient la fin du fournisseur", [min(103), min(104) + 1]],
];
const EXISTING: Array<[string, Entries]> = [
  ["aucun générique", []],
  ["générique jusqu'au bout", [["Outro", [bound(min(100, 30), RUNTIME)]]]],
  ["générique qui promet une scène", [["Outro", [bound(min(100), min(104))]]]],
  ["générique à 19 999 ms du bout", [["Intro", [bound(0, 90_000)]], ["Outro", [bound(min(100), RUNTIME - 19_999)]]]],
  ["deux génériques, le dernier promet", [["Outro", [bound(min(99), min(100)), bound(min(100), min(104), "chapters")]], ["Recap", [bound(0, 5_000)]]]],
  ["liste de génériques vide", [["Outro", []]]],
];

interface Input {
  bounds: Entries;
  verdict: TailVerdict | null;
  runtimeMs: number;
}
const verdict = (over: Partial<TailVerdict>): TailVerdict => ({ creditsStartMs: min(100), scenes: [], crawl: null, audio: false, ...over });

const INPUTS: ParityInput<Input>[] = [];
// Chaque jeu de scènes face à chaque état des bornes ; défilement, aperçu, audio et dérogation à tour de rôle.
SCENES.forEach(([scenesName, scenes], sceneIndex) => {
  EXISTING.forEach(([existingName, bounds], existingIndex) => {
    const turn = sceneIndex + existingIndex;
    const [crawlName, crawl] = CRAWLS[turn % CRAWLS.length];
    const [previewName, preview] = PREVIEWS[(turn >> 1) % PREVIEWS.length];
    const overrides = [undefined, true, false][turn % 3];
    INPUTS.push({
      name: `${scenesName} · ${existingName} · ${crawlName} · ${previewName} · dérogation ${overrides}`,
      input: json({ bounds, verdict: verdict({ scenes, crawl, audio: turn % 2 === 0, preview, overrides }), runtimeMs: RUNTIME }),
    });
  });
});
// Sans scène, face à un fournisseur qui en promet une : chaque défilement et chaque aperçu.
for (const [existingName, bounds] of EXISTING) {
  for (const [crawlName, crawl] of CRAWLS) {
    INPUTS.push({ name: `sans scène · ${existingName} · ${crawlName}`, input: json({ bounds, verdict: verdict({ crawl }), runtimeMs: RUNTIME }) });
  }
  for (const [previewName, preview] of PREVIEWS) {
    INPUTS.push({ name: `sans scène · ${existingName} · ${previewName}`, input: json({ bounds, verdict: verdict({ preview }), runtimeMs: RUNTIME }) });
  }
}
// Les bords : verdict absent, durée inconnue, générique final trop court, début du générique au bout.
INPUTS.push({ name: "verdict absent", input: json({ bounds: EXISTING[2][1], verdict: null, runtimeMs: RUNTIME }) });
INPUTS.push({ name: "durée nulle", input: json({ bounds: EXISTING[2][1], verdict: verdict({}), runtimeMs: 0 }) });
INPUTS.push({ name: "durée négative", input: json({ bounds: [], verdict: verdict({}), runtimeMs: -5 }) });
INPUTS.push({ name: "générique final de 29 999 ms", input: json({ bounds: [], verdict: verdict({ creditsStartMs: RUNTIME - 29_999 }), runtimeMs: RUNTIME }) });
INPUTS.push({ name: "générique final de 30 000 ms", input: json({ bounds: [], verdict: verdict({ creditsStartMs: RUNTIME - 30_000, audio: true }), runtimeMs: RUNTIME }) });
INPUTS.push({ name: "début du générique après la fin", input: json({ bounds: EXISTING[1][1], verdict: verdict({ creditsStartMs: RUNTIME + 1 }), runtimeMs: RUNTIME }) });
INPUTS.push({
  name: "Avengers : deux scènes, deux génériques",
  input: json({
    bounds: [["Outro", [bound(min(133, 8), min(142, 56))]]] as Entries,
    verdict: verdict({
      creditsStartMs: min(133, 8), audio: true,
      scenes: [{ startMs: min(135, 8), endMs: min(135, 55) }, { startMs: min(142, 12), endMs: min(142, 50) }],
    }),
    runtimeMs: min(142, 56),
  }),
});
INPUTS.push({
  name: "Les Indestructibles : dérogation sans scène",
  input: json({
    bounds: [["Outro", [bound(min(105, 40), min(107, 33)), bound(min(107, 33), min(115, 27))]]] as Entries,
    verdict: verdict({ creditsStartMs: min(107, 33), overrides: true }),
    runtimeMs: min(115, 27),
  }),
});

describe("verdict de fin de média — parité", () => {
  parityCases("playback/segments.tailVerdict.cases.json", INPUTS, (input) => {
    const bounds: BoundsByType = new Map(json(input.bounds));
    applyTailVerdict(bounds, input.verdict, input.runtimeMs);
    return {
      outros: input.verdict === null ? null : tailOutros(input.verdict, input.runtimeMs),
      applied: [...bounds.entries()],
    };
  });
});
