/**
 * Parité du CHARGEMENT des passages avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/segments/load.rs`) : intention
 * `playback.loadSegments`, en mode direct. Ce que le serveur demande à
 * Jellyfin pour un titre (quelles routes, dans quel ordre) et le contrat qu'il
 * en tire — sans l'analyse de fin de média, que le mode direct n'a pas.
 */
import { afterAll, describe, vi } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";

vi.mock("./configStore", () => ({
  getJellyfinUrl: () => "http://jellyfin.test",
  getJellyfinApiKey: () => "cle-factice-de-test",
  getConfigValue: (key: string) => (key === "admin_jellyfin_id" ? "compte" : undefined),
}));

import { resolvePlaybackSegments } from "../playback/resolveSegments";
import { clearSegmentSourceCache, getSegmentSourceBundle } from "./jellyfinSegments";

/** Ce que Jellyfin répond à chaque source ; une source ABSENTE répond 404. */
interface Answers {
  item?: unknown;
  native?: unknown;
  ancestors?: unknown;
  dict?: unknown;
  timestamps?: unknown;
}

const RESOLVED_AT = "2026-11-12T00:00:00.000Z";
const ROUTES: Array<[keyof Answers, string]> = [
  ["item", "/Items/titre"],
  ["native", "/MediaSegments/titre"],
  ["ancestors", "/Items/titre/Ancestors"],
  ["dict", "/Episode/titre/IntroSkipperSegments"],
  ["timestamps", "/Episode/titre/Timestamps"],
];

/** Joue le service du serveur sur un Jellyfin de doublure, puis résout comme sa route. */
async function load(answers: Answers) {
  clearSegmentSourceCache();
  const asked: string[] = [];
  vi.stubGlobal("fetch", async (input: RequestInfo | URL) => {
    const path = new URL(String(input)).pathname;
    asked.push(path);
    const route = ROUTES.find(([, known]) => known === path);
    if (!route || !(route[0] in answers)) return new Response("{}", { status: 404 });
    return new Response(JSON.stringify(answers[route[0]]), { status: 200, headers: { "content-type": "application/json" } });
  });
  const bundle = await getSegmentSourceBundle("titre");
  const contract = resolvePlaybackSegments("titre", bundle.runtimeMs, { ...bundle.sources, tail: null }, RESOLVED_AT, bundle.libraryId);
  return { asked, contract };
}

const S = 10_000_000; // une seconde, en ticks
const EPISODE_TICKS = 1_440 * S;
const MOVIE_TICKS = 7_200 * S;
const chapter = (seconds: number, name: unknown) => ({ StartPositionTicks: seconds * S, Name: name, ImageTag: "x" });
const segment = (type: unknown, start: number, end: number) => ({ Id: `${type}-${start}`, ItemId: "titre", Type: type, StartTicks: start * S, EndTicks: end * S });

const ITEMS: Array<[string, Answers]> = [
  ["épisode", { item: { Id: "titre", Type: "Episode", RunTimeTicks: EPISODE_TICKS } }],
  ["épisode à chapitres nommés", { item: { Type: "Episode", RunTimeTicks: EPISODE_TICKS, Chapters: [chapter(0, "Intro"), chapter(85, "Épisode"), chapter(1_330, "Credits")] } }],
  ["film à chapitres de disque", { item: { Type: "Movie", RunTimeTicks: MOVIE_TICKS, Chapters: [chapter(0, "Prologue"), chapter(612, "Acte 1"), chapter(6_760, "End Credits"), chapter(7_100, "Scène finale")] } }],
  ["film à chapitres réguliers", { item: { Type: "Movie", RunTimeTicks: MOVIE_TICKS, Chapters: [0, 600, 1_200, 1_800, 2_400, 3_000, 3_600, 4_200, 4_800, 5_400, 6_000, 6_600].map((s, i) => chapter(s, `Chapter ${i + 1}`)) } }],
  ["film, chapitres sans nom ou mal formés", { item: { Type: "Movie", RunTimeTicks: MOVIE_TICKS, Chapters: [chapter(0, null), { StartPositionTicks: "0", Name: "Intro" }, { Name: "Credits" }, null, chapter(6_900, "Générique de fin")] } }],
  ["film, chapitres qui ne sont pas une liste", { item: { Type: "Movie", RunTimeTicks: MOVIE_TICKS, Chapters: { 0: chapter(0, "Intro") } } }],
  ["épisode sans durée", { item: { Type: "Episode", Chapters: [chapter(0, "Opening"), chapter(90, "Suite")] } }],
  ["épisode de durée nulle", { item: { Type: "Episode", RunTimeTicks: 0 } }],
  ["épisode de durée négative", { item: { Type: "Episode", RunTimeTicks: -EPISODE_TICKS } }],
  ["épisode de durée écrite en texte", { item: { Type: "Episode", RunTimeTicks: String(EPISODE_TICKS) } }],
  ["épisode de durée à la demi-milliseconde", { item: { Type: "Episode", RunTimeTicks: EPISODE_TICKS + 5_000 } }],
  ["type en minuscules", { item: { Type: "episode", RunTimeTicks: EPISODE_TICKS } }],
  ["titre absent", {}],
  ["titre nul", { item: null }],
  ["titre qui est une liste", { item: [{ Type: "Episode" }] }],
];

const NATIVES: Array<[string, Answers]> = [
  ["API native absente", {}],
  ["API native vide", { native: { Items: [], TotalRecordCount: 0 } }],
  ["API native sans liste", { native: {} }],
  ["API native nulle", { native: null }],
  ["intro seule", { native: { Items: [segment("Intro", 10, 70)] } }],
  ["intro et générique", { native: { Items: [segment("Intro", 10, 70), segment("Outro", 1_350, 1_440)] } }],
  ["deux fournisseurs disent la même chose", { native: { Items: [segment("Intro", 10, 70), segment("Intro", 11, 69), segment("Outro", 1_352, 1_440), segment("Outro", 1_351, 1_439)] } }],
  ["un générique de dix-sept secondes collé à la fin", { native: { Items: [segment("Outro", 1_423, 1_440)] } }],
  ["les cinq types", { native: { Items: [segment("Recap", 0, 30), segment("Intro", 30, 90), segment("Commercial", 600, 660), segment("Preview", 1_300, 1_350), segment("Outro", 1_350, 1_440)] } }],
  ["un type inconnu, un type en minuscules, un type absent", { native: { Items: [segment("Chapter", 0, 10), segment("intro", 10, 70), { StartTicks: 0, EndTicks: S }, segment(null, 1, 2)] } }],
  // Des `Items` qui ne sont pas une liste ne sont pas ici : le résolveur du serveur lève (`for … of` d'un objet).
];

const ANCESTORS: Array<[string, Answers]> = [
  ["ancêtres absents", {}],
  ["aucun ancêtre", { ancestors: [] }],
  ["une bibliothèque", { ancestors: [{ Type: "Season", Id: "saison" }, { Type: "Series", Id: "serie" }, { Type: "CollectionFolder", Id: "bib-series" }, { Type: "AggregateFolder", Id: "racine" }] }],
  ["deux bibliothèques", { ancestors: [{ Type: "CollectionFolder", Id: "premiere" }, { Type: "CollectionFolder", Id: "seconde" }] }],
  ["un identifiant qui n'est pas un texte", { ancestors: [null, { Type: "CollectionFolder", Id: 5 }, { Type: "CollectionFolder" }, { Type: "CollectionFolder", Id: "bib" }] }],
  ["des ancêtres qui ne sont pas une liste", { ancestors: { Type: "CollectionFolder", Id: "bib" } }],
];

const DICTS: Array<[string, Answers]> = [
  ["dictionnaire absent", {}],
  ["dictionnaire en majuscules", { dict: { Introduction: { EpisodeId: "titre", Start: 12.5, End: 80.25, Valid: true }, Credits: { EpisodeId: "titre", Start: 1_350, End: 1_440 } } }],
  ["dictionnaire en minuscules", { dict: { introduction: { start: 5, end: 65 }, credits: { start: 1_300, end: 1_430 } } }],
  ["dictionnaire sans fin exploitable", { dict: { Introduction: { Start: 0, End: 0 }, Credits: { Start: 3 } } }],
  ["dictionnaire vide", { dict: {} }],
  ["dictionnaire nul", { dict: null }],
  ["dictionnaire aux entrées nulles ou étrangères", { dict: { Introduction: null, Recap: 5, Credits: { Start: 1_300, End: 1_440 } } }],
  ["dictionnaire qui ne donne que des fins", { dict: { Introduction: { End: 80 }, Preview: { end: 1_300, Start: 1_250 } } }],
];

const TIMESTAMPS: Array<[string, Answers]> = [
  ["propriétés absentes", {}],
  ["propriétés : intro", { timestamps: { introduction: { episodeId: "titre", start: 5, end: 65 }, credits: null } }],
  ["propriétés : générique", { timestamps: { credits: { start: 1_300, end: 1_440 } } }],
  ["propriétés : les cinq", { timestamps: { recap: { start: 0, end: 30 }, introduction: { start: 30, end: 90 }, commercial: { start: 600, end: 660 }, preview: { start: 1_300, end: 1_350 }, credits: { start: 1_350, end: 1_440 } } }],
  ["propriétés vides", { timestamps: {} }],
  ["propriétés sans fin exploitable", { timestamps: { introduction: { start: 0, end: 0 }, credits: 7 } }],
];

type Named = [string, Answers];
const named = (...parts: Named[]): ParityInput<Answers> => ({
  name: parts.map(([name]) => name).join(" · "),
  input: Object.assign({}, ...parts.map(([, answers]) => answers)) as Answers,
});

const CASES: ParityInput<Answers>[] = [
  // Le titre × l'API native, les ancêtres et le greffon tournant d'un cas à l'autre.
  ...ITEMS.flatMap((item, i) => NATIVES.map((native, j) => {
    const turn = i * NATIVES.length + j;
    return named(item, native, ANCESTORS[turn % ANCESTORS.length], DICTS[turn % DICTS.length], TIMESTAMPS[(turn + i) % TIMESTAMPS.length]);
  })),
  // Un épisode que l'API native ignore : le dictionnaire, puis les propriétés nommées.
  ...DICTS.flatMap((dict, i) => TIMESTAMPS.map((timestamps, j) => named(ITEMS[(i + j) % 2], NATIVES[(i + j) % 4], dict, timestamps))),
];

describe("chargement des passages — parité", async () => {
  // Le service journalise un titre illisible : attendu ici, tu.
  const warn = vi.spyOn(console, "warn").mockImplementation(() => undefined);
  const loaded = new Map<Answers, unknown>();
  for (const { input } of CASES) loaded.set(input, await load(input));
  afterAll(() => {
    vi.unstubAllGlobals();
    warn.mockRestore();
  });
  parityCases("playback/segments.load.cases.json", CASES, (input) => loaded.get(input));
});
