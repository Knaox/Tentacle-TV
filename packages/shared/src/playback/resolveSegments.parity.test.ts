/**
 * Parité de la résolution des segments avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/resolve.rs`) : les mêmes
 * entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { resolvePlaybackSegments, type JellyfinMediaSegmentDto, type SegmentSources } from "./resolveSegments";
import type { TailVerdict } from "./tailVerdict";

/** Ce que voit la règle est ce que lit Rust : l'entrée passe par JSON. */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

interface Input {
  itemId: string;
  /** Un nombre, ou "NaN" / "Infinity" / "-Infinity" (JSON ne les porte pas). */
  runtimeMs: number | string;
  sources: SegmentSources;
  resolvedAt?: string;
  libraryId?: string | null;
}

const ticks = (ms: number): number => ms * 10_000;
const minutes = (m: number, s = 0): number => (m * 60 + s) * 1_000;
const R = 1_440_000; // 24 min
const FILM = minutes(126);
const seg = (Type: string | null | undefined, startMs: number, endMs: number): JellyfinMediaSegmentDto =>
  ({ Type, StartTicks: ticks(startMs), EndTicks: ticks(endMs) }) as JellyfinMediaSegmentDto;
const native = (...Items: JellyfinMediaSegmentDto[]): SegmentSources => ({ mediaSegments: { Items } });
const chapters = (names: string[], stepMs = 300_000) => names.map((Name, i) => ({ Name, StartPositionTicks: ticks(i * stepMs) }));
const chapterAt = (ms: number, Name: string) => ({ StartPositionTicks: ticks(ms), Name });
const verdict = (over: Partial<TailVerdict>): TailVerdict => ({ creditsStartMs: minutes(100), scenes: [], crawl: null, audio: false, ...over });

const INPUTS: ParityInput<Input>[] = [];
const add = (name: string, sources: SegmentSources, runtimeMs: number | string = R, extra: Partial<Input> = {}): void => {
  INPUTS.push({ name, input: json({ itemId: "item-1", runtimeMs, sources, resolvedAt: "2026-08-28T00:00:00.000Z", ...extra }) });
};

// ── Source native. ──
add("les cinq types, triés par début", native(
  seg("Recap", 0, 30_000), seg("Intro", 30_000, 120_000), seg("Commercial", 600_000, 630_000),
  seg("Preview", 1_400_000, 1_420_000), seg("Outro", 1_300_000, 1_380_000),
));
add("des Items présents font foi", { ...native(seg("Intro", 0, 90_000)), pluginDict: { Credits: { start: 1_300, end: 1_400 } } });
add("types inconnus : la source native fait foi, vidée", {
  ...native(seg("Unknown", 0, 5_000), seg("intro", 0, 5_000), seg(null, 0, 5_000), seg(undefined, 0, 5_000)),
  pluginDict: { Introduction: { start: 5, end: 60 } }, pluginTimestamps: { credits: { start: 1_350, end: 1_440 } },
});
add("Items vides : le dictionnaire répond", { mediaSegments: { Items: [] }, pluginDict: { Introduction: { Start: 10, End: 95 } } });
add("Items nuls : les propriétés nommées répondent", { mediaSegments: { Items: null }, pluginTimestamps: { introduction: { start: 30, end: 120 } } });
add("ticks absents ou nuls", native(
  { Type: "Intro", EndTicks: ticks(90_000) }, { Type: "Recap", StartTicks: null, EndTicks: ticks(20_000) } as unknown as JellyfinMediaSegmentDto,
  { Type: "Preview", StartTicks: ticks(1_000) }, { Type: "Commercial" },
));
add("même début : l'ordre d'arrivée des types départage", native(seg("Intro", 0, 90_000), seg("Recap", 0, 30_000), seg("Commercial", 0, 10_000)));
add("borne au média, rejette l'inversé, arrondit", native(
  seg("Outro", 1_400_000, 2_000_000), seg("Intro", 90_000, 30_000), seg("Recap", 500.4, 10_000), seg("Preview", -250.5, 500.5), seg("Commercial", 2.5, 3.5),
));
add("doublons : le plus large", native(seg("Intro", 101_000, 190_000), seg("Intro", 101_000, 191_000), seg("Intro", 102_000, 191_000)), minutes(23, 40));

// ── Le générique : crédibilité, accord des fins, révélateur. Chaque seuil, de part et d'autre. ──
for (const end of [R, R - 14_999, R - 15_000, R - 15_001, R - 17_000, R - 19_999, R - 20_000, R - 20_001, R + 5_000]) {
  add(`générique natif qui finit à ${end - R} ms du bout`, native(seg("Outro", 1_300_000, end)));
}
for (const length of [14_399, 14_400, 14_401, 44_999, 45_000]) {
  add(`sitcom : générique de ${length} ms collé à la fin`, native(seg("Outro", R - length, R)));
  add(`film : générique de ${length} ms collé à la fin`, native(seg("Outro", FILM - length, FILM)), FILM);
  add(`film : générique de ${length} ms loin de la fin`, native(seg("Outro", FILM - 60_000 - length, FILM - 60_000)), FILM);
}
for (const gap of [14_999, 15_000, 15_001, 42_000]) {
  add(`deux fins à ${gap} ms d'écart`, native(seg("Outro", minutes(22, 18), minutes(23, 42)), seg("Outro", minutes(22, 18), minutes(23, 42) - gap)), minutes(23, 42));
  add(`deux fins à ${gap} ms d'écart, le court d'abord`, native(seg("Outro", minutes(22, 19), minutes(23, 42) - gap), seg("Outro", minutes(22, 18), minutes(23, 42))), minutes(23, 42));
}
add("révélateur dans la première moitié : écarté", native(seg("Outro", 100_000, R - 30_000), seg("Outro", 100_000, R - 16_000)));
add("révélateur à la moitié pile", native(seg("Outro", R / 2, R - 20_000), seg("Outro", R / 2 - 1, R - 19_000)));
add("durée inconnue : verdict conservateur", native(seg("Outro", 1_300_000, 1_400_000), seg("Intro", 0, 90_000), seg("Outro", 1_300_500, 1_410_000)), 0);

// ── Le second générique — le modèle Plex. ──
add("deux marqueurs disjoints", native(seg("Outro", minutes(119, 49), minutes(126)), seg("Outro", minutes(127), minutes(128))), minutes(128));
add("deux doublons qui se chevauchent", native(seg("Outro", minutes(169, 6), minutes(181, 12)), seg("Outro", minutes(169, 7), minutes(181, 12))), minutes(181, 12));
add("générique final court", native(seg("Outro", minutes(119), minutes(126)), seg("Outro", minutes(127, 30), minutes(128))), minutes(128));
add("trois groupes : le premier et le dernier", native(
  seg("Outro", minutes(127, 30), minutes(128)), seg("Outro", minutes(100), minutes(101)), seg("Outro", minutes(119), minutes(126)), seg("Outro", minutes(119, 1), minutes(125)),
), minutes(128));
add("groupes qui se touchent sans se chevaucher", native(seg("Outro", minutes(100), minutes(110)), seg("Outro", minutes(110), minutes(120))), minutes(128));
add("chaîne de chevauchements", native(seg("Outro", minutes(100), minutes(110)), seg("Outro", minutes(109), minutes(118)), seg("Outro", minutes(117), minutes(128))), minutes(128));
add("solitaire incrédible à côté d'une intro", native(seg("Outro", FILM - 17_000, FILM), seg("Intro", 0, 60_000)), FILM);

// ── Greffon intro-skipper. ──
add("dictionnaire : deux casses", { pluginDict: { Introduction: { Start: 10, End: 95 }, credits: { start: 1_320, end: 1_425 }, recap: { start: 0, end: 10 } } });
add("le dictionnaire prime", { pluginDict: { Introduction: { start: 5, end: 60 } }, pluginTimestamps: { introduction: { start: 99, end: 199 } } });
add("propriétés nommées", { pluginTimestamps: { introduction: { start: 30, end: 120 }, recap: { start: 0, end: 28 }, preview: { start: 1_400, end: 1_430 }, credits: { start: 1_350, end: 1_445.5 } } });
add("dictionnaire sans borne exploitable", { pluginDict: { Introduction: { start: 10, end: 0 } }, pluginTimestamps: { credits: { start: 1_350, end: 1_440 } } });
add("greffon : générique court collé à la fin (aucun filtre)", { pluginDict: { Credits: { start: 1_430, end: 1_440 } } });

// ── Chapitres : combler, affiner. ──
add("chapitre nommé comble l'Outro", { chapters: chapters(["Chapitre 1", "Chapitre 2", "Chapitre 3", "Générique de fin"], 400_000) });
add("comble par type", { ...native(seg("Outro", 1_300_000, R)), chapters: chapters(["Opening", "Épisode", "Fin"]) });
add("générique de début", { chapters: chapters(["Générique de début", "Épisode", "Générique"], 500_000) });
add("opening credits", { chapters: chapters(["Opening Credits", "Scène 1", "End Credits"], 500_000) });
add("le dernier chapitre correspondant", { chapters: chapters(["Credits", "Scène", "Credits"], 500_000) });
add("générique en dernier chapitre", { chapters: chapters(["Scène", "Outro"], 100_000) });
add("intro en dernier chapitre", { chapters: chapters(["Scène", "Intro"]) });
add("aucun chapitre nommé", { chapters: chapters(["Un", "Deux", "Trois"]) });
add("durée inconnue : aucun Outro de chapitre", { chapters: [chapterAt(0, "Scène"), chapterAt(1_300_000, "Credits"), chapterAt(1_400_000, "Après")] }, 0);
add("intro de chapitre en fin de fichier : la garde l'écarte", { chapters: [chapterAt(0, "Scène"), chapterAt(1_200_000, "Intro"), chapterAt(1_300_000, "Credits")] });
add("Deadpool & Wolverine", {
  ...native(seg("Outro", minutes(119, 49), minutes(127, 55))),
  chapters: [0, minutes(7, 13), minutes(28, 30), minutes(53, 10), minutes(90, 24), minutes(119, 49), minutes(126, 47)].map((ms, i) => chapterAt(ms, `Chapter ${i + 1}`)),
}, minutes(127, 55));
add("Endgame", {
  ...native(seg("Outro", minutes(169, 6), minutes(181, 12)), seg("Outro", minutes(169, 6), minutes(181, 12))),
  chapters: [chapterAt(0, "One Last Surprise"), chapterAt(minutes(48, 44), "Assembling The Avengers"), chapterAt(minutes(117, 27), "I Was Made For This"), chapterAt(minutes(154, 38), "Part Of The Journey Is The End"), chapterAt(minutes(169, 6), "End Credits")],
}, minutes(181, 12));
add("chapitres réguliers : rien d'affiné", {
  ...native(seg("Outro", minutes(105), minutes(120))),
  chapters: [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110].map((m) => chapterAt(minutes(m), `Chapter ${m / 10 + 1}`)),
}, minutes(120));

// ── Le corpus mesuré. ──
add("Iron Man", native(seg("Outro", minutes(125, 43), FILM)), FILM);
add("Malcolm", native(seg("Outro", minutes(21, 39), minutes(22, 23))), minutes(22, 23));
add("Jerry Maguire", native(seg("Outro", minutes(138, 14), minutes(138, 34))), minutes(138, 34));
add("One Piece", native(seg("Outro", minutes(21, 27), minutes(23, 7))), minutes(23, 36));
add("Re:Zero S4E4", native(seg("Recap", 0, 36_000), seg("Intro", minutes(19, 12), minutes(20)), seg("Intro", minutes(19, 12), minutes(20)), seg("Outro", minutes(19, 12), minutes(20, 36))), minutes(23, 30));
add("vraie intro en tête", native(seg("Intro", minutes(2, 18), minutes(3, 48)), seg("Outro", minutes(22, 12), minutes(23, 30))), minutes(23, 30));
add("fins qui s'accordent", native(seg("Outro", minutes(22, 18), minutes(23, 15)), seg("Outro", minutes(22, 18), minutes(23, 20))), minutes(23, 42));

// ── L'analyse de fin de média. ──
add("Ultron", { ...native(seg("Outro", minutes(131, 8), minutes(141, 18))), tail: verdict({ creditsStartMs: minutes(131, 8), audio: true, scenes: [{ startMs: minutes(133, 5), endMs: minutes(133, 28) }] }) }, minutes(141, 18));
add("Deadpool", { ...native(seg("Outro", minutes(99, 53), minutes(100, 58)), seg("Outro", minutes(100, 58), minutes(106, 58))), tail: verdict({ creditsStartMs: minutes(100, 58), scenes: [{ startMs: minutes(106, 58), endMs: minutes(107, 55) }] }) }, minutes(108, 6));
add("verdict sans fournisseur", { tail: verdict({ creditsStartMs: minutes(101) }) }, minutes(110));
add("fournisseur jusqu'au bout, verdict muet", { ...native(seg("Outro", minutes(100, 30), minutes(110))), tail: verdict({ creditsStartMs: minutes(101), crawl: [minutes(102), minutes(109)] }) }, minutes(110));
add("scène démentie par le défilement", { ...native(seg("Outro", minutes(100), minutes(104))), tail: verdict({ crawl: [minutes(100, 30), minutes(109, 30)] }) }, minutes(110));
add("Jujutsu Kaisen", { ...native(seg("Outro", minutes(21, 16), minutes(22, 43))), tail: verdict({ creditsStartMs: minutes(21, 16) }) }, minutes(23, 55));
add("One Piece et son aperçu", { ...native(seg("Outro", minutes(22, 48), minutes(23, 5))), tail: verdict({ creditsStartMs: minutes(22, 48), preview: [minutes(23, 5), minutes(23, 35)] }) }, minutes(23, 35));
add("Fullmetal Alchemist", { ...native(seg("Outro", minutes(22, 7), minutes(23, 37))), tail: verdict({ creditsStartMs: minutes(22, 7), preview: [minutes(23, 58), minutes(24, 28)] }) }, minutes(24, 28));
add("Les Indestructibles", { ...native(seg("Outro", minutes(105, 40), minutes(107, 33)), seg("Outro", minutes(107, 33), minutes(115, 27))), tail: verdict({ creditsStartMs: minutes(107, 33), overrides: true }) }, minutes(115, 27));
add("verdict nul", { ...native(seg("Outro", 1_300_000, R)), tail: null });
add("verdict et durée inconnue", { ...native(seg("Outro", 1_300_000, 1_400_000)), tail: verdict({ creditsStartMs: 1_300_000 }) }, 0);
add("verdict qui repose l'Outro après une intro de chapitre", { chapters: chapters(["Opening", "Épisode", "Fin"]), tail: verdict({ creditsStartMs: 1_300_000, scenes: [{ startMs: 1_380_000, endMs: 1_400_000 }] }) });

// ── L'enveloppe : durée, horodatage, bibliothèque. ──
for (const runtimeMs of [0, -5, 0.4, 0.5, 1_439_999.5, 1_440_000.4, "NaN", "Infinity", "-Infinity"]) {
  add(`durée ${runtimeMs}`, { ...native(seg("Intro", 0, 90_000), seg("Outro", 1_300_000, 1_440_000)), chapters: chapters(["Un", "Deux", "Credits"], 500_000) }, runtimeMs);
}
add("aucune source", {});
add("sources nulles", { mediaSegments: null, pluginDict: null, pluginTimestamps: null, chapters: null, tail: null });
add("sans horodatage ni bibliothèque", native(seg("Intro", 0, 90_000)), R, { resolvedAt: undefined });
add("bibliothèque nulle", native(seg("Intro", 0, 90_000)), R, { libraryId: null });
add("bibliothèque posée", native(seg("Intro", 0, 90_000)), R, { libraryId: "lib-séries", itemId: "épisode-42", resolvedAt: "" });

// ── Un balayage pseudo-aléatoire (graine fixe) : des jeux de sources que personne n'a écrits à la main. ──
let seed = 0x2026_1112;
const rand = (): number => {
  seed = (Math.imul(seed, 1_664_525) + 1_013_904_223) >>> 0;
  return seed / 2 ** 32;
};
const pick = <T>(list: readonly T[]): T => list[Math.floor(rand() * list.length)];
const between = (low: number, high: number): number => Math.round(low + rand() * (high - low));
for (let index = 0; index < 120; index++) {
  const runtime = pick([R, R, FILM, FILM, 0]);
  const span = runtime > 0 ? runtime : R;
  const items: JellyfinMediaSegmentDto[] = [];
  const count = between(1, 6);
  for (let i = 0; i < count; i++) {
    const type = pick(["Outro", "Outro", "Outro", "Intro", "Recap", "Preview", "Commercial", "Unknown"]);
    if (type === "Outro") {
      // Des fins et des durées posées SUR les seuils (15 s, 20 s, 45 s, 1 % de la durée).
      const end = span - pick([0, 0, 10_000, 15_000, 15_001, 20_000, 25_000, 60_000, 180_000]);
      items.push(seg(type, end - pick([10_000, 14_000, 17_000, 30_000, 44_999, 45_000, 60_000, 90_000, 400_000, 800_000]), end));
    } else {
      const start = between(0, span);
      items.push(seg(type, start, start + pick([5_000, 30_000, 90_000])));
    }
  }
  const sources: SegmentSources = native(...items);
  if (index % 3 === 0) {
    sources.chapters = [0, between(60_000, 400_000), between(400_000, 900_000), span - between(100_000, 200_000), span - between(21_000, 99_000)]
      .map((ms, i) => chapterAt(ms, `${pick(["Chapter", "Intro", "Credits", "Scène", "Opening", "Générique de fin"])} ${i}`));
  }
  if (index % 4 === 1) {
    const creditsStartMs = span - between(60_000, 300_000);
    const sceneStart = creditsStartMs + between(5_000, 120_000);
    sources.tail = verdict({
      creditsStartMs, audio: rand() < 0.3,
      scenes: rand() < 0.6 ? [{ startMs: sceneStart, endMs: sceneStart + between(10_000, 40_000) }] : [],
      crawl: rand() < 0.5 ? [creditsStartMs + 2_000, span - between(0, 30_000)] : null,
      overrides: rand() < 0.2 ? true : undefined,
      preview: rand() < 0.3 ? [span - 30_000, span] : undefined,
    });
  }
  add(`balayage ${index}`, sources, runtime);
}

describe("résolution des segments — parité", () => {
  parityCases("playback/segments.resolve.cases.json", INPUTS, (input) =>
    resolvePlaybackSegments(input.itemId, Number(input.runtimeMs), input.sources, input.resolvedAt, input.libraryId));
});
