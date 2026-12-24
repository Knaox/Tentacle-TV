/**
 * Parité du regroupement des « Derniers ajouts » avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/home/latest_plan.rs`) : intentions
 * `library.latestPlan` et `library.latestAssemble`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import { assembleLatestItems, type JellyfinItem } from "./latestAssembly";
import { latestCardIds, planLatestCards, type LatestCard, type ScannedAddition } from "./latestGrouping";


const at = (day: number, hour = 12): string => `2026-10-${String(day).padStart(2, "0")}T${String(hour).padStart(2, "0")}:00:00.0000000Z`;
const movie = (id: string, day: number): ScannedAddition => ({ Id: id, Name: id, Type: "Movie", DateCreated: at(day) } as ScannedAddition);
const ep = (id: string, series: string, season: number, number: number, day: number, hour = 12): ScannedAddition =>
  ({ Id: id, Name: id, Type: "Episode", SeriesId: series, SeasonId: `${series}-s${season}`, ParentIndexNumber: season, IndexNumber: number, DateCreated: at(day, hour) } as ScannedAddition);
const season = (series: string, number: number, day: number, hour = 12): ScannedAddition =>
  ({ Id: `${series}-s${number}`, Name: `Saison ${number}`, Type: "Season", SeriesId: series, IndexNumber: number, DateCreated: at(day, hour) } as ScannedAddition);
const series = (id: string, day: number, hour = 12): ScannedAddition => ({ Id: id, Name: id, Type: "Series", DateCreated: at(day, hour) } as ScannedAddition);

// Du plus récent au plus ancien, comme Jellyfin les rend (DateCreated décroissant).
const MIXED: ScannedAddition[] = [
  ep("a-s2e3", "A", 2, 3, 20), ep("a-s2e2", "A", 2, 2, 20, 11), movie("m1", 19), ep("b-s1e1", "B", 1, 1, 18), season("A", 2, 20, 10),
  movie("m2", 17), ep("c-s1e2", "C", 1, 2, 16), ep("c-s1e1", "C", 1, 1, 16, 11), season("C", 1, 16, 10), series("C", 16, 9),
  ep("a-s1e9", "A", 1, 9, 2), season("D", 3, 15), series("E", 14), movie("m3", 13), ep("f-s0e1", "F", 0, 1, 12), season("F", 0, 12, 11),
];
const PLANS: Array<{ name: string; scanned: ScannedAddition[]; cards: number; keepEmptyFolders?: boolean }> = [
  { name: "aucun ajout", scanned: [], cards: 20 },
  { name: "films seuls", scanned: [movie("m1", 3), movie("m2", 2)], cards: 20 },
  { name: "un épisode isolé garde sa carte", scanned: [ep("x-s1e1", "X", 1, 1, 5)], cards: 20 },
  { name: "deux épisodes d'une série : une carte", scanned: [ep("x-s1e2", "X", 1, 2, 5), ep("x-s1e1", "X", 1, 1, 5, 11)], cards: 20 },
  { name: "un épisode et sa saison nouvelle", scanned: [ep("x-s2e1", "X", 2, 1, 5), season("X", 2, 5, 11)], cards: 20 },
  { name: "un épisode et une saison arrivée il y a plus de 24 h", scanned: [ep("x-s2e1", "X", 2, 1, 5), season("X", 2, 3)], cards: 20 },
  { name: "série entière nouvelle", scanned: [ep("x-s1e2", "X", 1, 2, 5), ep("x-s1e1", "X", 1, 1, 5, 11), season("X", 1, 5, 10), series("X", 5, 9)], cards: 20 },
  { name: "un dossier seul n'a pas de carte", scanned: [season("X", 1, 5), series("Y", 4), movie("m", 3)], cards: 20 },
  { name: "dossiers seuls gardés", scanned: [season("X", 1, 5), series("Y", 4), movie("m", 3)], cards: 20, keepEmptyFolders: true },
  { name: "mêlé, vingt cartes", scanned: MIXED, cards: 20 },
  { name: "mêlé, trois cartes : les groupes ouverts se complètent, rien de nouveau n'entre", scanned: MIXED, cards: 3 },
  { name: "mêlé, trois cartes, dossiers gardés : on s'arrête à la rangée pleine", scanned: MIXED, cards: 3, keepEmptyFolders: true },
  { name: "mêlé, une carte", scanned: MIXED, cards: 1 },
  { name: "aucune carte demandée", scanned: MIXED, cards: 0 },
  { name: "sans identifiant, sans série, sans date", scanned: [{ Type: "Movie" } as ScannedAddition, { Id: "e", Type: "Episode" } as ScannedAddition, { Id: "s", Type: "Season", SeriesId: "", IndexNumber: 1 } as ScannedAddition, ep("z-s1e1", "Z", 1, 1, 4), { Id: "z-s1e0", Type: "Episode", SeriesId: "Z" } as ScannedAddition], cards: 20 },
  { name: "spéciaux : la saison 0 n'est jamais « nouvelle saison »", scanned: [ep("f-s0e2", "F", 0, 2, 12), ep("f-s0e1", "F", 0, 1, 12, 11), season("F", 0, 12, 10)], cards: 20 },
];

const DETAILS: JellyfinItem[] = [
  { Id: "A", Name: "Série A", Type: "Series", RecentlyAddedCount: 99 }, { Id: "m1", Name: "Film 1", Type: "Movie" },
  { Id: "C", Name: "Série C", Type: "Series" }, { Id: "b-s1e1", Name: "B 1x01", Type: "Episode", SeriesId: "B" }, { Name: "sans identifiant", Type: "Movie" },
  { Id: "D", Name: "Série D", Type: "Series", RecentlyAddedCount: 7 }, { Id: "m1", Name: "Film 1 (doublon)", Type: "Movie" },
];

describe("regroupement des derniers ajouts — parité", () => {
  parityCases(
    "library/latest-plan.cases.json",
    PLANS.map(({ name, scanned, cards, keepEmptyFolders }): ParityInput<{ scanned: ScannedAddition[]; cards: number; keepEmptyFolders?: boolean }> => ({ name, input: { scanned, cards, keepEmptyFolders } })),
    ({ scanned, cards, keepEmptyFolders }) => {
      const plan = planLatestCards(scanned, cards, { keepEmptyFolders });
      return { plan, ids: latestCardIds(plan) };
    },
  );
  const plans: Array<{ name: string; plan: LatestCard[] }> = [
    { name: "plan mêlé", plan: planLatestCards(MIXED, 20) },
    { name: "plan mêlé, dossiers gardés", plan: planLatestCards(MIXED, 20, { keepEmptyFolders: true }) },
    { name: "plan vide", plan: [] },
  ];
  parityCases(
    "library/latest-assemble.cases.json",
    plans.map(({ name, plan }): ParityInput<{ plan: LatestCard[]; details: JellyfinItem[] }> => ({ name, input: { plan, details: DETAILS } })),
    ({ plan, details }) => assembleLatestItems(plan, details),
  );
});
