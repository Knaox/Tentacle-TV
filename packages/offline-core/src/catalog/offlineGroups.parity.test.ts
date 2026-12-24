/**
 * Parité du regroupement du catalogue hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/offline_groups.rs`,
 * et `js_collate/` pour l'ordre des titres) : films, saisons, séries, états de
 * visionnage, recherche, libellés.
 */
import { describe } from "vitest";
import { matchesSearch } from "@tentacle-tv/shared";
import type { DownloadListEntry } from "../core/listing";
import {
  byEpisodeNumber, groupOfflineEntries, groupSeasonsBySeries, groupWatchState, seasonGroupMatches, seasonKeyOf, seasonLabel,
  seriesGroupMatches, seriesKeyOf, watchStateOf,
} from "./offlineGroups";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un flottant calculé s'écrit en texte : le Rust le compare au chiffre près (`parity_exact.rs`). */
const exact = <T>(value: T): unknown =>
  JSON.parse(JSON.stringify(value), (_key, item: unknown) => (typeof item === "number" && !Number.isInteger(item) ? `f64:${item}` : item));

/** Les seuls champs que les règles du catalogue lisent — tous présents, `null` compris. */
interface Entry {
  itemId: string;
  status: string;
  kind: string | null;
  title: string | null;
  seriesName: string | null;
  seriesId: string | null;
  seasonId: string | null;
  indexNumber: number | null;
  parentIndexNumber: number | null;
  runtimeTicks: number | null;
  played: boolean;
  positionTicks: number;
  createdAt: number;
  lastPlayedAt: number | null;
}
const asEntry = (entry: Entry) => entry as unknown as DownloadListEntry;

const TITLES: Array<string | null> = [
  "Le Destin d'un héros", "le destin", "Été indien", "Ete indien", "été", "Zèbre", "zebre", "Àbout de souffle", "A bout de souffle", "Amélie",
  "amelie", "AMÉLIE", "Cœur de pirate", "Coeur de pirate", "Cœurs", "Œil pour œil", "Oeil", "Spider-Man", "Spider Man", "Spiderman",
  "10 Cloverfield Lane", "2 Fast 2 Furious", "2001", "(500) jours ensemble", "[REC]", "…et pour quelques dollars de plus", "¡Ay, Carmela!",
  "Æon Flux", "Aeon Flux", "Straße", "Strasse", "Señor", "Senor", "Ångström", "Angstrom", "naïve", "naive", "L’Avare", "L'Avare", "", null,
  "Pilote", "pilote", "Épisode 1", "Episode 10", "Episode 2", "Émile", "Ça", "Ca", "ça", "Łódź", "Lodz", "Über", "Uber", "Dvořák", "Ñandú",
];
const SERIES: Array<string | null> = ["Les Shadoks", "les shadoks", "Étoiles", "Etoiles", "Æon", null, ""];
const SERIES_IDS: Array<string | null> = ["s1", "s2", null, "", "s1"];
const SEASON_IDS: Array<string | null> = ["sa", "sb", null, "", "sc", null];
const NUMBERS: Array<number | null> = [1, 2, 10, null, 0, 3, 1.5];
const STATUSES = ["complete", "complete", "downloading", "complete", "queued", "error"];

function entryOf(turn: number): Entry {
  const kind = [null, "movie", "episode", "episode", "episode"][turn % 5]!;
  return {
    itemId: `item-${turn}`,
    status: STATUSES[turn % STATUSES.length]!,
    kind,
    title: TITLES[(turn * 7) % TITLES.length]!,
    seriesName: SERIES[(turn * 3) % SERIES.length]!,
    seriesId: SERIES_IDS[(turn * 2 + (turn >> 2)) % SERIES_IDS.length]!,
    seasonId: SEASON_IDS[(turn + (turn >> 1)) % SEASON_IDS.length]!,
    indexNumber: NUMBERS[(turn * 5) % NUMBERS.length]!,
    parentIndexNumber: NUMBERS[(turn + 3) % NUMBERS.length]!,
    runtimeTicks: [36_000_000_000, null, 0, 13_370_000_001, -5][turn % 5]!,
    played: turn % 4 === 1,
    positionTicks: [0, 12_000_000_000, 36_000_000_000, 99_999_999_999, -1, 7][turn % 6]!,
    createdAt: 1_700_000_000_000 + ((turn * 37) % 11) * 1_000,
    lastPlayedAt: [null, 1_700_000_500_000, 1_700_000_100_000, null, 1_700_000_500_000][turn % 5]!,
  };
}

const titled = (title: string | null): Entry => ({ ...entryOf(1), kind: "movie", title, indexNumber: null, parentIndexNumber: null });
const ORDER_INPUTS: Array<{ name: string; input: { a: string | null; b: string | null } }> = [];
TITLES.forEach((a, i) => {
  for (const step of [1, 2, 3, 5, 8, 13, 21, 34]) {
    const b = TITLES[(i + step) % TITLES.length]!;
    ORDER_INPUTS.push({ name: `${JSON.stringify(a)} face à ${JSON.stringify(b)}`, input: { a, b } });
  }
});

const NEEDLES = ["", " ", "shadoks", "étoile", "Spider Man", "zzz", "ete", "CŒUR", "destin heros"];
const GROUP_INPUTS: Array<{ name: string; input: { entries: Entry[]; needle: string } }> = [];
for (let scenario = 0; scenario < 44; scenario += 1) {
  const entries: Entry[] = [];
  for (let i = 0; i < scenario % 11; i += 1) entries.push(entryOf(scenario * 5 + i * (1 + (scenario % 3))));
  GROUP_INPUTS.push({ name: `catalogue ${scenario}`, input: { entries, needle: NEEDLES[scenario % NEEDLES.length]! } });
}

const t = (key: string, options?: Record<string, unknown>) => `${key}|${JSON.stringify(options ?? null)}`;

describe("regroupement du catalogue hors ligne — parité", () => {
  parityCases("offline/catalog.titleOrder.cases.json", ORDER_INPUTS, (input) => Math.sign(byEpisodeNumber(asEntry(titled(input.a)), asEntry(titled(input.b)))));
  parityCases("offline/catalog.offlineGroups.cases.json", GROUP_INPUTS, (input) => {
    const entries = input.entries.map(asEntry);
    const groups = groupOfflineEntries(entries);
    const series = groupSeasonsBySeries(groups.seasons);
    const candidates = [...new Set([...groups.seasons.map((group) => group.seriesName), ...entries.map((entry) => entry.title ?? "")])];
    return exact({
      groups,
      series,
      seasonKeys: entries.map(seasonKeyOf),
      seriesKeys: entries.map((entry) => seriesKeyOf(entry)),
      watch: entries.map(watchStateOf),
      groupWatch: groupWatchState(entries),
      seasonsMatching: groups.seasons.map((group) => seasonGroupMatches(group, input.needle)),
      seriesMatching: series.map((group) => seriesGroupMatches(group, input.needle)),
      // La recherche elle-même (`matchesSearch`, shared) n'est pas du hors ligne : le Rust la reçoit toute faite.
      searched: candidates.map((candidate) => [candidate, matchesSearch(candidate, input.needle)]),
      labels: [2, 0, 1.5, null].map((num) => seasonLabel(t, num)),
    });
  });
});
