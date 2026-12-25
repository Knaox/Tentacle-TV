/**
 * Parité des requêtes du catalogue d'une bibliothèque avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/catalog/query.rs`) : intentions
 * `library.catalogRequest`, `catalogPage`, `catalogNextPage`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import {
  catalogFilterParams, catalogItemTypes, catalogNextPage, prefetchLibraryCatalog, type CatalogFilters,
} from "./useLibraryCatalog";


interface Page {
  Items: MediaItem[];
  TotalRecordCount: number;
  _serverCount: number;
}
type PageFetcher = (context: { pageParam?: unknown }) => Promise<Page>;

/** La page telle que le crochet la demande et la garde : le chemin envoyé, et ce qu'il fait de la réponse. */
async function fetchPage(filters: CatalogFilters, pageStart: number | undefined, response: { Items: MediaItem[]; TotalRecordCount: number }) {
  let path = "";
  let fetcher: PageFetcher | undefined;
  const client = { fetch: <T,>(url: string): Promise<T> => { path = url; return Promise.resolve(response as T); } };
  await prefetchLibraryCatalog(
    { prefetchInfiniteQuery: (options) => { fetcher = options.queryFn as PageFetcher; return Promise.resolve(); } },
    client, "user-1", "lib-1", filters,
  );
  const page = await fetcher?.({ pageParam: pageStart });
  return { path, page };
}

/** Le chemin de comptage de `useLibraryCatalogCounts`, recopié : il est écrit dans le crochet. */
const countPath = (filters: CatalogFilters): string =>
  `/Users/user-1/Items?ParentId=lib-1&IncludeItemTypes=${catalogItemTypes(filters)}&Recursive=true` +
  `&ExcludeLocationTypes=Virtual&IsMissing=false&Limit=1&EnableTotalRecordCount=true` +
  `&EnableImages=false&EnableUserData=false&Fields=` + catalogFilterParams(filters);

const REQUESTS: Array<{ name: string; filters?: CatalogFilters; pageStart?: number }> = [
  { name: "sans filtre" },
  { name: "filtres vides", filters: {} },
  { name: "tri par nom, page de 60, champs de grille", filters: { sortBy: "SortName", sortOrder: "Ascending", limit: 60, fields: "grid" } },
  { name: "champs légers, deuxième page", filters: { fields: "light" }, pageStart: 30 },
  { name: "genres et années", filters: { genreIds: ["g1", "g2"], years: ["2020", "2021"] } },
  { name: "listes vides : aucun paramètre", filters: { genreIds: [], years: [], studioIds: [], audioLanguages: [], subtitleLanguages: [] } },
  { name: "à reprendre : épisodes, pas séries", filters: { statusFilter: "IsResumable" } },
  { name: "non vus, favoris, note minimale", filters: { statusFilter: "IsUnplayed", isFavorite: true, minCommunityRating: 7.5 } },
  { name: "note minimale 0, favori faux", filters: { minCommunityRating: 0, isFavorite: false, statusFilter: "" } },
  { name: "studios et langues à encoder", filters: { studioIds: ["s1"], audioLanguages: ["fre", "zh-Hans", "a b"], subtitleLanguages: ["fr/ca"] } },
  { name: "recherche de deux caractères", filters: { searchTerm: "l'é" } },
  { name: "recherche d'un caractère : ignorée", filters: { searchTerm: "é" } },
  { name: "tranche de lettres", filters: { nameStartsWithOrGreater: "d", nameLessThan: "g", sortBy: "SortName", sortOrder: "Ascending" } },
  { name: "« 0 – 9 » : avant a", filters: { nameLessThan: "a", nameStartsWithOrGreater: "" } },
  { name: "palier de note : tranche 40 → 52", filters: { sortBy: "CommunityRating", offset: 40, maxItems: 12, minCommunityRating: 6 } },
  { name: "tranche : la deuxième page est plus courte", filters: { offset: 40, maxItems: 42, limit: 30 }, pageStart: 70 },
  { name: "tranche épuisée", filters: { offset: 40, maxItems: 12 }, pageStart: 60 },
  { name: "tranche vide", filters: { offset: 5, maxItems: 0 } },
];
const NEXT: Array<{ name: string; filters?: CatalogFilters; total: number; serverCounts: number[] }> = [
  { name: "aucune page", total: 100, serverCounts: [] },
  { name: "une page de 30 sur 100", total: 100, serverCounts: [30] },
  { name: "tout est chargé", total: 60, serverCounts: [30, 30] },
  { name: "dernière page courte", total: 65, serverCounts: [30, 30, 5] },
  { name: "bibliothèque vide", total: 0, serverCounts: [0] },
  { name: "tranche : il en reste", filters: { offset: 40, maxItems: 42 }, total: 500, serverCounts: [30] },
  { name: "tranche : finie", filters: { offset: 40, maxItems: 42 }, total: 500, serverCounts: [30, 12] },
  { name: "tranche qui dépasse le total", filters: { offset: 40, maxItems: 42 }, total: 55, serverCounts: [15] },
  { name: "décalage sans longueur", filters: { offset: 10 }, total: 30, serverCounts: [10] },
];
const RESPONSE: MediaItem[] = [
  { Id: "m", Name: "Film", Type: "Movie" } as MediaItem,
  { Id: "s1", Name: "Série pleine", Type: "Series", RecursiveItemCount: 12 } as MediaItem,
  { Id: "s2", Name: "Série vide", Type: "Series", RecursiveItemCount: 0 } as MediaItem,
  { Id: "s3", Name: "Série sans compte", Type: "Series" } as MediaItem,
  { Id: "e", Name: "Épisode", Type: "Episode", RecursiveItemCount: 0 } as MediaItem,
];

describe("catalogue d'une bibliothèque — parité", async () => {
  const requests = await Promise.all(REQUESTS.map(async ({ name, filters, pageStart }) => ({
    name, input: { userId: "user-1", libraryId: "lib-1", filters, pageStart },
    path: (await fetchPage(filters ?? {}, pageStart, { Items: [], TotalRecordCount: 0 })).path,
  })));
  const pages = await Promise.all([RESPONSE, []].map(async (items, index) => ({
    name: index === 0 ? "une série sans épisode n'est pas montrée" : "réponse vide",
    input: { items, totalRecordCount: 137 },
    page: (await fetchPage({}, undefined, { Items: items, TotalRecordCount: 137 })).page,
  })));

  parityCases("library/catalog-request.cases.json", requests.map(({ name, input }) => ({ name, input })), (input) => ({
    itemTypes: catalogItemTypes(input.filters ?? {}),
    filterParams: catalogFilterParams(input.filters ?? {}),
    pagePath: requests.find((request) => request.input === input)?.path,
    countPath: countPath(input.filters ?? {}),
  }));
  parityCases("library/catalog-page.cases.json", pages.map(({ name, input }) => ({ name, input })), (input) =>
    pages.find((page) => page.input === input)?.page);
  parityCases(
    "library/catalog-next-page.cases.json",
    NEXT.map(({ name, filters, total, serverCounts }): ParityInput<{ filters?: CatalogFilters; total: number; serverCounts: number[] }> => ({ name, input: { filters, total, serverCounts } })),
    ({ filters, total, serverCounts }) => catalogNextPage(filters ?? {}, total, serverCounts.map((_serverCount) => ({ _serverCount }))) ?? null,
  );
});
