/**
 * Parité des règles de chapitres avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/chapters.rs` et
 * `chapter_names.rs`, où les deux motifs sont écrits à la main) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { SegmentType } from "./segmentTypes";
import {
  fillFromChapters, isCreditsChapterName, meaningfulChapterStarts, refineOutroWithChapters,
  type BoundsByType, type ChapterMarker, type RawBounds,
} from "./segmentChapters";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON (et la règle travaille sur une copie). */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;
type Entries = Array<[SegmentType, RawBounds[]]>;
const toMap = (entries: Entries): BoundsByType => new Map(json(entries));

const ticks = (ms: number): number => ms * 10_000;
const minutes = (m: number, s = 0): number => (m * 60 + s) * 1_000;

// ── Les noms : chaque branche des deux motifs, et les pièges de `/i` sans drapeau `u`. ──
const NAMES: string[] = [
  "Intro", "intro", "INTRO", "Introduction", "INTRODUCTION", "Intros", "Intro_1", "intro-2", "1intro", "Intro 1",
  "introé", "éintro", "ıntro", "İntro", "Introducción", "Opening", "opening credits", "Opening Credits", "Reopening",
  "openings", "The opening", "OPENING", "Générique de début", "generique de debut", "GÉNÉRIQUE DE DÉBUT",
  "Générique  de   début", "Générique\tde\ndébut", "Générique de début", "Générique﻿de début",
  "Générique\u0085de début", "Génériquede début", "Générique dedébut", "Générique de fin", "Générique", "générique de",
  "Générique de début de saison", "Le générique", "Generique", "GENERIQUE", "Genérique", "Génerique", "Généri que",
  "Générique", "Générique de DÉBUT", "générique de dèbut", "Générique de fin de début",
  "générique générique de début", "Générique de début / End Credits", "Générique de débuts", "Générique des débuts",
  "End Credits", "EndCredits", "end   credits", "End Credits", "END CREDITS", "End Titles", "endtitles",
  "End-Credits", "End Credit", "Credits", "credit", "CREDITS", "Credit roll", "credits2", "accredits", "credit_s",
  "post-credits scene", "Crédits", "creditſ", "Outro", "outro", "outros", "OUTRO", "Ending", "ending", "endings",
  "The Ending", "endıng", "ENDİNG", "Happy end", "Weekend credits", "Weekend", "Fin", "The End", "", " ", "Chapter 1",
  "Chapitre 3", "Scène 1", "null", "undefined", "𝐈ntro", "Intro 🎬", "Kredits", "Credıts",
  "Avant-générique", "Pré-générique de début", "Opening/Ending", "ending intro", "Mid-credits", "No credits here",
];
// Un balayage pseudo-aléatoire (graine fixe) : des noms que personne n'a écrits à la main, faits des morceaux des
// deux motifs — frontières de mot, blancs, casse, accents — collés dans le désordre.
const FRAGMENTS = [
  "intro", "Intro", "INTRO", "introduction", "opening", "Opening", "générique", "Générique", "generique", "GÉNÉRIQUE",
  "génerique", "g", "de", "DE", "début", "debut", "DÉBUT", "dèbut", "fin", "end", "End", "credits", "Credits", "credit",
  "titles", "outro", "ending", "s", " ", " ", " ", "  ", "\t", " ", "-", "_", "é", "x", "1", ".",
];
let seed = 0x2026_1112;
const rand = (): number => {
  seed = (Math.imul(seed, 1_664_525) + 1_013_904_223) >>> 0;
  return seed / 2 ** 32;
};
const known = new Set(NAMES);
while (known.size < NAMES.length + 260) {
  const pieces = 1 + Math.floor(rand() * 6);
  let name = "";
  for (let piece = 0; piece < pieces; piece++) name += FRAGMENTS[Math.floor(rand() * FRAGMENTS.length)];
  known.add(name);
}
const NAME_INPUTS: ParityInput<{ name: string }>[] = [...known].map((name) => ({
  name: `nom ${JSON.stringify(name)}`, input: { name },
}));

/** Ce que les deux motifs disent d'un nom, vu par la seule règle qui les emploie tous les deux. */
function classify(name: string): "intro" | "outro" | "rien" {
  const bounds: BoundsByType = new Map();
  fillFromChapters(bounds, [{ Name: name, StartPositionTicks: 0 }, { Name: "x", StartPositionTicks: ticks(60_000) }], 600_000);
  return bounds.has("Intro") ? "intro" : bounds.has("Outro") ? "outro" : "rien";
}

// ── Les jeux de chapitres. ──
const named = (names: Array<string | null>, stepMs: number): ChapterMarker[] =>
  names.map((Name, index) => ({ Name: Name as string, StartPositionTicks: ticks(index * stepMs) }));
const at = (starts: number[], names: string[] = []): ChapterMarker[] =>
  starts.map((ms, index) => ({ Name: names[index] ?? `Chapter ${index + 1}`, StartPositionTicks: ticks(ms) }));

const CHAPTERS: Array<[string, ChapterMarker[] | null]> = [
  ["aucun chapitre", null],
  ["liste vide", []],
  ["un seul chapitre", named(["Credits"], 0)],
  ["générique de fin en dernier", named(["Chapitre 1", "Chapitre 2", "Chapitre 3", "Générique de fin"], 400_000)],
  ["opening puis épisode", named(["Opening", "Épisode", "Fin"], 300_000)],
  ["générique de début et générique", named(["Générique de début", "Épisode", "Générique"], 500_000)],
  ["opening credits et end credits", named(["Opening Credits", "Scène 1", "End Credits"], 500_000)],
  ["deux génériques nommés", named(["Credits", "Scène", "Credits"], 500_000)],
  ["intro en dernier", named(["Scène", "Intro"], 300_000)],
  ["deux intros", at([0, 60_000, 150_000, 400_000, 1_250_000, 1_330_000], ["Intro", "Part 1", "Opening", "Part 2", "Ending", "Credits"])],
  ["chapitre sans nom", named(["Intro", null, "Credits", null], 350_000)],
  ["réguliers (machine)", at([0, 300_000, 600_000, 900_000, 1_200_000])],
  ["presque réguliers (3 %)", at([0, 300_000, 600_000, 910_000])],
  ["irréguliers (6 %)", at([0, 300_000, 600_000, 920_000])],
  ["trois chapitres réguliers", at([0, 400_000, 800_000])],
  ["tous au même instant", at([0, 0, 0, 0])],
  ["désordonnés, un négatif", at([1_390_000, -5_000, 0, 700_000, 1_300_000])],
  ["scène dans le générique", at([0, 433_000, 1_000_000, 1_310_000, 1_395_000])],
  ["deux scènes dans le générique", at([0, 433_000, 1_000_000, 1_365_000, 1_372_500.5, 1_410_000])],
  ["marque trop près du début du générique", at([0, 433_000, 1_000_000, 1_320_000])],
  ["marque trop près de la fin", at([0, 433_000, 1_000_000, 1_425_000])],
];

// ── Les bornes déjà posées, relatives à la durée. ──
const bound = (startMs: number, endMs: number, source: RawBounds["source"] = "jellyfin"): RawBounds => ({ startMs, endMs, source });
const boundsFor = (runtimeMs: number): Array<[string, Entries]> => {
  const end = runtimeMs > 0 ? runtimeMs : 1_440_000;
  return [
    ["rien", []],
    ["intro déjà là", [["Intro", [bound(5_000, 95_000)]]]],
    ["générique jusqu'au bout", [["Outro", [bound(end - 140_000, end)]]]],
    ["générique presque au bout", [["Outro", [bound(end - 140_000, end - 19_999)]]]],
    ["générique qui laisse une scène", [["Outro", [bound(end - 140_000, end - 20_000)]]]],
    ["deux génériques", [["Outro", [bound(end - 240_000, end - 100_000), bound(end - 60_000, end)]]]],
    ["générique puis intro", [["Outro", [bound(end - 140_000, end, "chapters")]], ["Intro", [bound(0, 90_000, "frames")]]]],
    ["liste de génériques vide", [["Outro", []], ["Recap", [bound(0, 10_000, "audio")]]]],
  ];
};

interface ChapterInput {
  bounds: Entries;
  chapters: ChapterMarker[] | null;
  runtimeMs: number;
}
const CHAPTER_INPUTS: ParityInput<ChapterInput>[] = [];
CHAPTERS.forEach(([chaptersName, chapters], chapterIndex) => {
  for (const runtimeMs of [1_440_000, 0]) {
    const all = boundsFor(runtimeMs);
    // Durée connue : toutes les bornes ; inconnue : deux à tour de rôle.
    const picked = runtimeMs > 0 ? all : [all[chapterIndex % all.length], all[(chapterIndex + 3) % all.length]];
    for (const [boundsName, bounds] of picked) {
      CHAPTER_INPUTS.push({ name: `${chaptersName} · ${boundsName} · durée ${runtimeMs}`, input: json({ bounds, chapters, runtimeMs }) });
    }
  }
});
// Deadpool & Wolverine : le chapitre dans le générique EST la scène post-générique.
CHAPTER_INPUTS.push({
  name: "Deadpool & Wolverine",
  input: json({
    bounds: [["Outro", [bound(minutes(119, 49), minutes(127, 55))]]] as Entries,
    chapters: at([0, minutes(7, 13), minutes(28, 30), minutes(53, 10), minutes(90, 24), minutes(119, 49), minutes(126, 47)]),
    runtimeMs: minutes(127, 55),
  }),
});
CHAPTER_INPUTS.push({
  name: "durée négative",
  input: json({ bounds: [["Outro", [bound(1_300_000, 1_440_000)]]] as Entries, chapters: CHAPTERS[17][1], runtimeMs: -1 }),
});

describe("chapitres — parité", () => {
  parityCases("playback/segments.chapterNames.cases.json", NAME_INPUTS, (input) => ({
    credits: isCreditsChapterName(input.name),
    motif: classify(input.name),
  }));

  parityCases("playback/segments.chapters.cases.json", CHAPTER_INPUTS, (input) => {
    const filled = toMap(input.bounds);
    fillFromChapters(filled, input.chapters, input.runtimeMs);
    const refined = toMap(input.bounds);
    refineOutroWithChapters(refined, input.chapters, input.runtimeMs);
    return {
      filled: [...filled.entries()],
      starts: meaningfulChapterStarts(input.chapters),
      refined: [...refined.entries()],
    };
  });
});
