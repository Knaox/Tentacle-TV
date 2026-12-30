import type { MediaItem } from "@tentacle-tv/shared";
import { catalogFilterParams, catalogItemTypes, type CatalogFilters } from "./useLibraryCatalog";

/**
 * Une bibliothèque lue EN ENTIER, en entrées légères — ce qu'il faut pour la
 * ranger par couleur, ou pour dire sa durée : Jellyfin ne sait faire ni l'un ni
 * l'autre (aucun de ses champs ne cumule les durées d'une bibliothèque).
 *
 * Par pages de trois cents titres, trois ensemble : les cotes du moteur
 * (`core/…/library/wall/page.rs`). Sans React : le crochet est à côté.
 */

export interface LibraryReader {
  fetch<T>(url: string): Promise<T>;
}

/** L'empreinte floue d'une image, par type puis par tag : jointe par Jellyfin à toute réponse qui porte des images. */
export type WholeLibraryTitle = MediaItem & { ImageBlurHashes?: { Primary?: Record<string, string> } };

const PAGE = 300;
const TOGETHER = 3;
/** Au-delà (30 000 titres), rien n'est supposé. */
const PAGES_MAX = 100;

interface Page<T> {
  Items: T[];
  TotalRecordCount: number;
}

/** Toutes les pages d'une requête, dans leur ordre. */
async function readAll<T>(client: LibraryReader, url: string, keep: (items: T[]) => void): Promise<number> {
  const read = (page: number) => client.fetch<Page<T>>(`${url}&Limit=${PAGE}&StartIndex=${page * PAGE}`);
  const first = await read(0);
  keep(first.Items);
  const pages = Math.min(PAGES_MAX, Math.ceil(first.TotalRecordCount / PAGE));
  for (let page = 1; page < pages; page += TOGETHER) {
    const lot = Array.from({ length: Math.min(TOGETHER, pages - page) }, (_, i) => read(page + i));
    for (const { Items } of await Promise.all(lot)) keep(Items);
  }
  return first.TotalRecordCount;
}

const scope = (userId: string, libraryId: string, types: string) =>
  `/Users/${userId}/Items?ParentId=${libraryId}&IncludeItemTypes=${types}&Recursive=true&ExcludeLocationTypes=Virtual&IsMissing=false`;

/** Ce qu'une affiche du mur garde d'un titre : le reste de la réponse se libère. */
function slim(item: WholeLibraryTitle): WholeLibraryTitle {
  const { Id, Name, Type, ProductionYear, RunTimeTicks, CommunityRating, ChildCount, Genres, ImageTags, ImageBlurHashes, UserData, Studios, ProviderIds, SeriesId, SeriesName, SeriesPrimaryImageTag } = item;
  return { Id, Name, Type, ProductionYear, RunTimeTicks, CommunityRating, ChildCount, Genres, ImageTags, ImageBlurHashes, UserData, Studios, ProviderIds, SeriesId, SeriesName, SeriesPrimaryImageTag };
}

/** Les titres que gardent ces filtres, dans leur tri. `fields: "full"` : avec de quoi reconnaître une plateforme. */
export async function fetchWholeLibrary(client: LibraryReader, userId: string, libraryId: string, filters: CatalogFilters): Promise<WholeLibraryTitle[]> {
  const { sortBy = "DateCreated", sortOrder = "Descending", fields } = filters;
  const titles: WholeLibraryTitle[] = [];
  await readAll<WholeLibraryTitle>(
    client,
    `${scope(userId, libraryId, catalogItemTypes(filters))}&SortBy=${sortBy}&SortOrder=${sortOrder}` +
      `&Fields=RecursiveItemCount,Genres${fields === "full" ? ",ProviderIds,Studios" : ""}` +
      `&EnableImageTypes=Primary&ImageTypeLimit=1&EnableTotalRecordCount=true&EnableUserData=true${catalogFilterParams(filters)}`,
    (items) => {
      for (const item of items) if (item.Type !== "Series" || (item.RecursiveItemCount ?? 0) > 0) titles.push(slim(item));
    },
  );
  return titles;
}

/** Ce qu'une bibliothèque a de plus que ses titres. */
export interface LibraryFacts {
  /** La durée de tous ses films, en minutes ; `null` : ce ne sont pas que des films (une série ne se compte pas). */
  minutes: number | null;
  /** Les décennies où elle a des titres (1950, 1960…). */
  decades: number[];
}

const TICKS_PER_MINUTE = 600_000_000;

/** Un relevé sans image, ni champ, ni visionnage : quelques centaines d'octets par titre, aucun n'est gardé. */
export async function fetchLibraryFacts(client: LibraryReader, userId: string, libraryId: string): Promise<LibraryFacts> {
  let ticks = 0;
  let movies = true;
  let count = 0;
  const decades = new Set<number>();
  await readAll<Pick<MediaItem, "Type" | "RunTimeTicks" | "ProductionYear">>(
    client,
    `${scope(userId, libraryId, "Movie,Series")}&Fields=&EnableImages=false&EnableUserData=false&EnableTotalRecordCount=true`,
    (items) => {
      for (const item of items) {
        count += 1;
        if (item.Type === "Movie") ticks += item.RunTimeTicks ?? 0;
        else movies = false;
        if (item.ProductionYear) decades.add(Math.floor(item.ProductionYear / 10) * 10);
      }
    },
  );
  return { minutes: movies && count > 0 && ticks > 0 ? ticks / TICKS_PER_MINUTE : null, decades: [...decades] };
}

/** Un tirage au hasard dans ce que gardent ces filtres : quelques titres, dans le désordre (`SortBy=Random`). */
export async function fetchRandomTitles(client: LibraryReader, userId: string, libraryId: string, filters: CatalogFilters, limit: number): Promise<MediaItem[]> {
  const page = await client.fetch<Page<MediaItem>>(
    `${scope(userId, libraryId, catalogItemTypes(filters))}&SortBy=Random&Limit=${limit}` +
      `&Fields=RecursiveItemCount${filters.fields === "full" ? ",ProviderIds,Studios" : ""}&EnableImages=false&EnableUserData=true${catalogFilterParams(filters)}`,
  );
  return page.Items.filter((item) => item.Type !== "Series" || (item.RecursiveItemCount ?? 0) > 0);
}
