/**
 * Parité des collections en mémoire avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/collection/`) : intentions
 * `library.collectionFilter`, `collectionGenres`, `favoritesOverview`.
 * Les tris par nom y sont rendus par l'hôte ; les titres choisis ici se
 * classent de la même façon avec `localeCompare` et avec l'hôte de test.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem, UserItemData } from "@tentacle-tv/shared";
import { collectionGenres, filterCollection, type CollectionFilterInput } from "./collectionFilter";
import {
  favoritesGroupLabel, groupFavorites, summarizeFavorites, type FavoritesGroupMode,
} from "./favoritesOverview";

const it = (id: string, type: string, name: string, extra: Partial<MediaItem> = {}, user?: Partial<UserItemData>): MediaItem =>
  ({ Id: id, Name: name, Type: type, ...extra,
    ...(user ? { UserData: { PlaybackPositionTicks: 0, PlayCount: 0, IsFavorite: true, Played: false, ...user } } : {}) }) as MediaItem;
const MIN = 600_000_000;
const ITEMS: MediaItem[] = [
  it("m1", "Movie", "Zorro", { Genres: ["Aventure", "Action"], ProductionYear: 1998, CommunityRating: 6.8, RunTimeTicks: 136 * MIN }, { Played: true }),
  it("m2", "Movie", "amélie", { Genres: ["Comédie"], ProductionYear: 2001, CommunityRating: 8.3, RunTimeTicks: 122 * MIN }, {}),
  it("s1", "Series", "Élite", { Genres: ["Drame", "Comédie"], ProductionYear: 2018, CommunityRating: 7.2 }, { PlayCount: 4 }),
  it("m3", "Movie", "Alien 10", { Genres: ["Action"], ProductionYear: 2030 }, { PlaybackPositionTicks: 40 * MIN }),
  it("m4", "Movie", "Alien 2", { Genres: ["Action", ""], ProductionYear: 1986, CommunityRating: 8.4, RunTimeTicks: 137.4 * MIN }, { PlayedPercentage: 55 }),
  it("s2", "Series", "Dark", { ProductionYear: 2017, CommunityRating: 8.7 }, { Played: true, PlayCount: 26 }),
  it("m5", "Movie", "Brazil", { Genres: ["", "Drame"], CommunityRating: 0 }),
  it("b1", "BoxSet", "Alien", { Genres: ["Action,Horreur", "Saga"], ProductionYear: 0 }),
];
const base: CollectionFilterInput = { search: "", type: "all", genres: [], yearFrom: null, yearTo: null, ratingMin: null, statusFilter: null, sortBy: "DateCreated", sortOrder: "Descending" };
const FILTERS: Array<{ name: string; filter: Partial<CollectionFilterInput> }> = [
  { name: "rien à filtrer : la liste telle quelle", filter: {} },
  { name: "tri vide, recherche d'un caractère : neutre", filter: { sortBy: "", search: " a " } },
  { name: "du plus ancien au plus récent", filter: { sortOrder: "Ascending" } },
  { name: "par nom, croissant (accents, casse, nombres)", filter: { sortBy: "SortName", sortOrder: "Ascending" } },
  { name: "par nom, décroissant", filter: { sortBy: "SortName" } },
  { name: "par année, décroissant : sans année en dernier", filter: { sortBy: "ProductionYear" } },
  { name: "par année, croissant : sans année en dernier", filter: { sortBy: "ProductionYear", sortOrder: "Ascending" } },
  { name: "par note, décroissant", filter: { sortBy: "CommunityRating" } },
  { name: "par note, croissant", filter: { sortBy: "CommunityRating", sortOrder: "Ascending" } },
  { name: "tri inconnu : l'ordre reçu", filter: { sortBy: "Random", type: "Movie" } },
  { name: "films seuls", filter: { type: "Movie" } },
  { name: "séries seules, par nom", filter: { type: "Series", sortBy: "SortName", sortOrder: "Ascending" } },
  { name: "recherche « alien »", filter: { search: "  alien " } },
  { name: "recherche sans accent « elite »", filter: { search: "elite" } },
  { name: "un genre", filter: { genres: ["Action"] } },
  { name: "deux genres : l'un ou l'autre", filter: { genres: ["Drame", "Aventure"] } },
  { name: "à partir de 2001", filter: { yearFrom: 2001 } },
  { name: "jusqu'à 2001", filter: { yearTo: 2001 } },
  { name: "entre 1986 et 2018, par nom", filter: { yearFrom: 1986, yearTo: 2018, sortBy: "SortName", sortOrder: "Ascending" } },
  { name: "note d'au moins 8", filter: { ratingMin: 8 } },
  { name: "note d'au moins 0", filter: { ratingMin: 0 } },
  { name: "non vus", filter: { statusFilter: "IsUnplayed" } },
  { name: "à reprendre", filter: { statusFilter: "IsResumable" } },
  { name: "état inconnu : tous", filter: { statusFilter: "IsFavorite" } },
  { name: "tout à la fois", filter: { search: "alien", type: "Movie", genres: ["Action"], yearFrom: 1980, ratingMin: 1, statusFilter: "IsUnplayed", sortBy: "CommunityRating" } },
];
const MODES: Array<FavoritesGroupMode | undefined> = [undefined, "none", "type", "status", "genre", "decade"];

describe("collections en mémoire — parité", () => {
  parityCases(
    "library/collection-filter.cases.json",
    FILTERS.map(({ name, filter }): ParityInput<{ items: MediaItem[]; filter: CollectionFilterInput }> => ({ name, input: { items: ITEMS, filter: { ...base, ...filter } } })),
    ({ items, filter }) => filterCollection(items, filter),
  );
  parityCases(
    "library/collection-genres.cases.json",
    [{ name: "genres d'une collection", input: { items: ITEMS } }, { name: "collection vide", input: { items: [] as MediaItem[] } }],
    ({ items }) => collectionGenres(items),
  );
  parityCases(
    "library/favorites-overview.cases.json",
    [
      ...MODES.map((mode): ParityInput<{ items: MediaItem[]; mode?: FavoritesGroupMode }> => ({ name: `groupes par ${String(mode)}`, input: { items: ITEMS, mode } })),
      { name: "aucun favori", input: { items: [], mode: "none" as const } },
      { name: "aucun favori, par genre", input: { items: [], mode: "genre" as const } },
    ],
    ({ items, mode }) => ({
      summary: summarizeFavorites(items),
      groups: groupFavorites(items, mode ?? "none").map((group) => ({ ...group, label: favoritesGroupLabel(group) })),
    }),
  );
});
