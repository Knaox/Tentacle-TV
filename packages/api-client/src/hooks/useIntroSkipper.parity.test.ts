/**
 * Parité de la normalisation historique des segments avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/skip_segments.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 * Seule la fonction PURE `normalizeSkipSegments` est en cause, pas le crochet.
 */
import { describe } from "vitest";
import type { ChapterInfo } from "@tentacle-tv/shared";
import { normalizeSkipSegments, type MediaSegmentDto, type PluginSegmentDict, type PluginTimestamps, type RawSkipSources } from "./useIntroSkipper";

import { parityCases } from "@tentacle-tv/core/parity";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

interface Input {
  raw: RawSkipSources;
  chapters?: ChapterInfo[];
}

const ticks = (seconds: number): number => Math.round(seconds * 10_000_000);
const item = (Type: string, start: number, end: number): MediaSegmentDto => ({ Id: `${Type}-${start}`, ItemId: "item-1", Type, StartTicks: ticks(start), EndTicks: ticks(end) });
const native = (...Items: MediaSegmentDto[]): RawSkipSources => ({ mediaSegments: { Items, TotalRecordCount: Items.length } });
const chapters = (names: string[], step = 300, first = 0): ChapterInfo[] =>
  names.map((Name, index) => ({ Name, StartPositionTicks: ticks(first + index * step) }));
const CHAPTERS = chapters(["Intro", "Épisode", "Credits"], 400);

const INPUTS: Array<{ name: string; input: Input }> = [];
const add = (name: string, raw: RawSkipSources, list?: ChapterInfo[]): void => { INPUTS.push({ name, input: json({ raw, chapters: list }) }); };

// ── 1. L'API native : le premier de chaque type, le reste ignoré. ──
add("natif : intro et générique", native(item("Intro", 30, 120), item("Outro", 1_300, 1_420.5)), CHAPTERS);
add("natif : intro seule", native(item("Intro", 0, 89.75)));
add("natif : générique seul", native(item("Outro", 1_300, 1_440)));
add("natif : le premier de chaque type", native(item("Intro", 30, 120), item("Intro", 31, 121), item("Outro", 1_300, 1_420), item("Outro", 1_390, 1_440)));
add("natif : types hors intro et générique", native(item("Recap", 0, 30), item("Preview", 1_400, 1_430), item("Commercial", 600, 630)), CHAPTERS);
add("natif : casse étrangère", native(item("intro", 30, 120), item("OUTRO", 1_300, 1_420)), CHAPTERS);
add("natif : bornes nulles ou inversées (aucune garde)", native(item("Intro", 0, 0), item("Outro", 1_400, 1_300)));
add("natif vide : le dictionnaire répond", { mediaSegments: { Items: [], TotalRecordCount: 0 }, pluginDict: { Introduction: { start: 10, end: 95 } } }, CHAPTERS);
add("natif nul : les chapitres répondent", { mediaSegments: null }, CHAPTERS);
add("natif sans Items", { mediaSegments: {} as RawSkipSources["mediaSegments"] }, CHAPTERS);

// ── 2. Le dictionnaire du greffon. ──
const DICTS: Array<[string, PluginSegmentDict | null]> = [
  ["nul", null],
  ["vide", {}],
  ["PascalCase", { Introduction: { Start: 10, End: 95 }, Credits: { Start: 1_320, End: 1_425 } }],
  ["camelCase", { introduction: { start: 10.5, end: 95.25 }, credits: { start: 1_320, end: 1_425 } }],
  ["les deux casses", { Introduction: { start: 1, end: 2 }, introduction: { start: 3, end: 4 }, credits: { start: 5, end: 6 }, Credits: { start: 7, end: 8 } }],
  ["intro seule", { Introduction: { start: 10, end: 95 } }],
  ["générique seul, fin en majuscule", { credits: { start: 1_320, End: 1_425 } }],
  ["fins nulles : rien d'exploitable", { Introduction: { start: 10, end: 0 }, Credits: { start: 5, End: 0 } }],
  ["fin négative", { Introduction: { start: 10, end: -5 } }],
  ["une autre clé seule a une fin", { Recap: { start: 0, end: 12 } }],
  ["une autre clé a une fin, l'intro n'en a pas", { Recap: { start: 0, end: 12 }, Introduction: { start: 4, end: 0 } }],
  ["minuscule à zéro, majuscule posée", { Introduction: { start: 0, end: 0, End: 70 }, Credits: { start: 1_300, end: 1_400 } }],
  ["champs en trop", { Introduction: { episodeId: "abc", start: 2, end: 60 }, Credits: { episodeId: "abc", start: 1_300, end: 1_390.125 } }],
  ["valeur absente", { Introduction: undefined, Credits: { start: 1_300, end: 1_390 } }],
];
// ── 3. Les propriétés nommées du greffon. ──
const TIMESTAMPS: Array<[string, PluginTimestamps | null]> = [
  ["nul", null],
  ["vide", {}],
  ["intro et générique", { introduction: { start: 30, end: 120 }, credits: { start: 1_350, end: 1_440 } }],
  ["intro seule", { introduction: { start: 30, end: 120.5 } }],
  ["générique seul", { credits: { start: 1_350, end: 1_440 } }],
  ["récap seul : ni intro ni générique", { recap: { start: 0, end: 28 } }],
  ["intro vide : elle répond, sans borne", { introduction: {} }],
  ["fin nulle", { introduction: { start: 30, end: 0 }, credits: { start: 1_350 } }],
];
DICTS.forEach(([dictName, pluginDict], dictIndex) => {
  // Chaque dictionnaire seul, puis face à des propriétés nommées (à tour de rôle) et aux chapitres.
  add(`dictionnaire ${dictName}`, { pluginDict });
  const [tsName, pluginTs] = TIMESTAMPS[dictIndex % TIMESTAMPS.length];
  add(`dictionnaire ${dictName}, propriétés ${tsName}, chapitres`, { pluginDict, pluginTs }, CHAPTERS);
});
for (const [tsName, pluginTs] of TIMESTAMPS) {
  add(`propriétés ${tsName}`, { pluginTs });
  add(`propriétés ${tsName}, chapitres`, { pluginTs }, CHAPTERS);
}

// ── 4. Les chapitres. ──
const CHAPTER_LISTS: Array<[string, ChapterInfo[] | undefined]> = [
  ["absents", undefined],
  ["liste vide", []],
  ["un seul", chapters(["Credits"])],
  ["intro puis générique", CHAPTERS],
  ["générique en dernier : +120 s", chapters(["Scène", "Outro"], 100)],
  ["intro en dernier : pas de suivant", chapters(["Scène", "Intro"])],
  ["intro dont le suivant est à zéro", [{ Name: "Intro", StartPositionTicks: ticks(5) }, { Name: "Suite", StartPositionTicks: 0 }]],
  ["deux intros : la première", chapters(["Opening", "Partie 1", "Intro bis", "Partie 2"], 200)],
  ["deux génériques : le dernier", chapters(["Credits", "Scène", "Ending", "Fin"], 500)],
  ["opening credits : intro ET générique", chapters(["Opening Credits", "Scène 1", "End Credits"], 500)],
  ["casse et sous-chaînes", chapters(["INTRODUCTION", "Reopening", "ACCREDITED", "Outros"], 250)],
  ["sans correspondance", chapters(["Un", "Deux", "Générique de fin", "Crédits"], 300)],
  ["lettres étrangères", chapters(["İntro", "ıntro", "Kredits", "ENDİNG", "Fin"], 150)],
  ["décimales", chapters(["Intro", "Épisode", "Credits"], 433.3125, 1.5)],
  ["générique puis intro", chapters(["Ending", "Intro", "Scène"], 60)],
];
for (const [name, list] of CHAPTER_LISTS) {
  add(`chapitres ${name}`, {}, list);
  add(`chapitres ${name}, sources nulles`, { mediaSegments: null, pluginDict: null, pluginTs: null }, list);
}

describe("normalisation historique des segments — parité", () => {
  parityCases("playback/segments.skipSegments.cases.json", INPUTS, (input) => normalizeSkipSegments(input.raw, input.chapters));
});
