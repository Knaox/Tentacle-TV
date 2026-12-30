import type { MediaItem } from "@tentacle-tv/shared";
import { oldestFirst } from "@tentacle-tv/tv-core";
import type { TFunction } from "i18next";
import type { BenchData } from "./benchData";
import { libraryOf, type LibraryKind } from "./libraryModels";

/**
 * Parcourir au banc : une vraie filmographie (`credits` de l'instantané, dans
 * l'ordre de la page d'une personne), un genre et un studio tirés du vrai
 * catalogue (les mieux notés d'abord, comme `/api/search/genre|studio`).
 */

export interface BrowseModel {
  kind: "genre" | "studio";
  kicker: string;
  name: string;
  meta: string;
  items: MediaItem[];
}

const byRating = (a: MediaItem, b: MediaItem) => (b.CommunityRating ?? 0) - (a.CommunityRating ?? 0);

/** Les titres d'une personne, du plus ancien au plus récent. */
export function personItems(data: BenchData, personName: string): MediaItem[] {
  const id = data.snapshot.lists.people.find((pid) => data.item(pid)?.Name === personName);
  return oldestFirst(data.items(id ? data.snapshot.credits[id] : undefined));
}

function catalogOf(data: BenchData, kind: LibraryKind): MediaItem[] {
  const lib = libraryOf(data, kind);
  return data.items(lib ? data.snapshot.catalog?.[lib.id] : undefined);
}

export function genreBrowse(data: BenchData, t: TFunction, kind: LibraryKind, genre: string): BrowseModel {
  const items = catalogOf(data, kind).filter((item) => (item.Genres ?? []).includes(genre)).sort(byRating);
  return {
    kind: "genre",
    kicker: t("search:genre"),
    name: genre,
    meta: `${t("search:countTitles", { count: items.length })} · ${t("search:sortedByRating")}`,
    items,
  };
}

export function studioBrowse(data: BenchData, t: TFunction, kind: LibraryKind, studio: string): BrowseModel {
  const items = catalogOf(data, kind)
    .filter((item) => (item.Studios ?? []).some((s) => s.Name === studio))
    .sort(byRating);
  return {
    kind: "studio",
    kicker: t("search:studio"),
    name: studio,
    meta: `${t("search:countTitles", { count: items.length })} · ${t("search:sortedByRating")}`,
    items,
  };
}
