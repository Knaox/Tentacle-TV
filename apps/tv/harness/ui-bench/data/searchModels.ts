import type { TFunction } from "i18next";
import { i18n, type MediaItem, type SearchMediaItem, type SearchResponse } from "@tentacle-tv/shared";
import { BASE_REMOTE_HINTS, searchTopTitleId } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../../src/redesign/cards/cardTypes";
import type { SearchContentModel, SearchRestModel, SearchSectionModel } from "../../../src/redesign/screens/search/searchViewModel";
import {
  searchEmpty,
  searchInputLabels,
  searchRest,
  searchSections,
  type SearchModelSources,
} from "../../../src/redesignWiring/search/searchModels";
import type { BenchData } from "./benchData";
import { skinOfArtwork } from "../../../src/redesign/skin/artworkSkin";
import { blurHashOf } from "../../../src/redesignWiring/cards/cardArtwork";
import { cardOf } from "./models";

/**
 * Les props de la vue « Recherche » au banc : le MÊME modèle que l'écran
 * (`src/redesignWiring/search/searchModels.ts`), nourri par l'instantané.
 */

const t = ((key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string) as unknown as TFunction;

function sources(data: BenchData): SearchModelSources {
  return {
    t,
    // L'élément complet de l'instantané (images, empreintes), sinon celui du moteur.
    full: (item: SearchMediaItem) => data.item(item.Id) ?? (item as unknown as MediaItem),
    episode: (item, subtitle) => cardOf(data, item, subtitle),
    poster: (item) => data.image(item.Id, "Primary"),
    skin: (item) => {
      const hash = blurHashOf(item, "Backdrop") ?? blurHashOf(item, "Primary");
      return hash ? skinOfArtwork(hash) : undefined;
    },
    portrait: (person) => data.image(person.id, "Primary"),
  };
}

export const inputLabels = () => searchInputLabels(t, BASE_REMOTE_HINTS);

/** `known` : la fiche du meilleur résultat est lue (son résumé, sa couleur) — sinon, comme à la première seconde. */
export function sectionsOf(
  data: BenchData,
  response: SearchResponse | undefined,
  { episodes = [], absent = [], known = true }: { episodes?: SearchMediaItem[]; absent?: CardModel[]; known?: boolean } = {},
): SearchSectionModel[] {
  const topId = searchTopTitleId(response);
  const src = sources(data);
  if (known) return searchSections(src, { response, episodes, absent, fiche: (topId ? data.item(topId) : undefined) ?? undefined });
  return searchSections({ ...src, full: (item) => item as unknown as MediaItem, skin: () => undefined }, { response, episodes, absent });
}

export const resultsOf = (sections: SearchSectionModel[]): SearchContentModel => ({ kind: "results", sections });
export const emptyOf = (query: string, ready = true): SearchContentModel => ({ kind: "empty", ...searchEmpty(t, query, ready) });

/**
 * Les recherches récentes vivent sur l'appareil (`readRecentSearches`) :
 * l'instantané ne les a pas. On en tire d'exemple de ce que le compte a
 * vraiment cherché et regardé : la requête capturée, des séries en cours,
 * une personne de l'instantané.
 */
function recentsOf(data: BenchData): string[] {
  const captured = (data.snapshot.extras?.search as { query?: string } | undefined)?.query;
  const series = data.list("nextUp").map((ep) => ep.SeriesName ?? "").filter(Boolean);
  const person = data.list("people")[0]?.Name;
  return [...new Set([captured, ...series.slice(0, 3), person].filter((q): q is string => !!q))].slice(0, 5);
}

export function restOf(data: BenchData): SearchRestModel {
  const discover = data.snapshot.extras?.searchDiscover as { genres?: Array<{ name: string; count: number }> } | undefined;
  return searchRest(t, recentsOf(data), discover?.genres ?? []);
}

/** Une page du repos écrite à la main (celle de l'artefact). */
export const restWith = (recents: string[], genres: string[]): SearchRestModel => searchRest(t, recents, genres.map((name) => ({ name })));
