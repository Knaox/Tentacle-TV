import {
  formatEpisodeCode,
  initials,
  personRoles,
  type MediaItem,
  type SearchItemHit,
  type SearchMediaItem,
  type SearchPersonHit,
  type SearchResponse,
} from "@tentacle-tv/shared";
import { searchPageSections, tvRuntime, type RemoteHints } from "@tentacle-tv/tv-core";
import type { TFunction } from "i18next";
import { EMPTY_MARKERS, type CardModel } from "../../redesign/cards/cardTypes";
import type { Skin } from "../../redesign/skin/skin";
import type {
  SearchInputLabels,
  SearchPersonModel,
  SearchRestModel,
  SearchSectionModel,
  SearchTopModel,
} from "../../redesign/screens/search/searchViewModel";
import { plainText } from "../detail/detailModels";

/**
 * Les props de la vue « Recherche », tirées d'une réponse du moteur
 * (`/api/search`) : l'ordre des sections est la règle de tv-core
 * (`searchPageSections`), les mots viennent d'ici. Pur : ce qui dépend de l'app
 * (cartes, images, couleur) arrive par `SearchModelSources` (l'écran les tire du
 * client Jellyfin, le banc de son instantané).
 */

export interface SearchModelSources {
  t: TFunction;
  /** Le titre complet quand on l'a ; sinon le résultat du moteur, qui en est un sous-ensemble. */
  full: (item: SearchMediaItem) => MediaItem;
  /** La vignette d'un épisode : image, marqueurs, légende. */
  episode: (item: MediaItem, subtitle: string) => CardModel;
  /** Une affiche, à la taille de sa place. */
  poster: (item: MediaItem, place: "tile" | "top") => string | undefined;
  /** La couleur d'un titre, quand on a l'empreinte de son image. */
  skin: (item: MediaItem) => Skin | undefined;
  portrait: (person: { id: string; imageTag: string | null }) => string | undefined;
}

/** `hints` : les mots qui nomment une touche, selon la télécommande. */
export function searchInputLabels(t: TFunction, hints: Pick<RemoteHints, "searchDictation">): SearchInputLabels {
  return {
    placeholder: t("search:tvFieldHint"),
    field: t("search:launcher"),
    dictation: t(hints.searchDictation),
    space: t("common:space"),
    delete: t("search:tvBackspace"),
    clear: t("search:clear"),
    clearKey: t("search:tvClearKey"),
    mic: t("common:voiceOrType"),
  };
}

/** « 1959 · 2 h 16 · Thriller » ; une série dit ses saisons, une collection ses titres. */
export function searchTopMeta(t: TFunction, item: MediaItem): string {
  const year = item.ProductionYear ? String(item.ProductionYear) : null;
  const genre = item.Genres?.[0] ?? null;
  if (item.Type === "BoxSet") return item.ChildCount ? t("search:titles", { count: item.ChildCount }) : (year ?? "");
  const length = item.Type === "Series" ? (item.ChildCount ? t("common:seasonsCount", { count: item.ChildCount }) : null) : tvRuntime(item.RunTimeTicks);
  return [year, length, genre].filter(Boolean).join(" · ");
}

/** `fiche` : la fiche complète du titre, quand elle est lue. */
function topOf(src: SearchModelSources, hit: SearchItemHit, fiche: MediaItem | undefined): SearchTopModel {
  const item = src.full(hit.item);
  const known = fiche?.Id === hit.item.Id ? fiche : item;
  return {
    id: hit.item.Id,
    title: hit.item.Name,
    posterUri: src.poster(item, "top"),
    meta: searchTopMeta(src.t, { ...item, ChildCount: known.ChildCount ?? item.ChildCount }),
    overview: plainText(known.Overview),
    skin: src.skin(known),
  };
}

/** Une affiche nue : son nom ne se dit qu'au lecteur d'écran, ou quand elle manque. */
function posterCard(src: SearchModelSources, hit: SearchItemHit): CardModel {
  const item = src.full(hit.item);
  return { id: hit.item.Id, title: hit.item.Name, posterUri: src.poster(item, "tile"), markers: EMPTY_MARKERS };
}

function personOf(src: SearchModelSources, person: SearchPersonHit): SearchPersonModel {
  const { t } = src;
  return {
    id: person.id,
    name: person.name,
    imageUri: src.portrait(person),
    initials: initials(person.name),
    detail: [...personRoles(t, person), t("search:titles", { count: person.count })].join(", "),
  };
}

/** « S1E2 · Le nom de l'épisode ». */
function episodeLabel(item: MediaItem): string {
  const code = formatEpisodeCode(item.ParentIndexNumber, item.IndexNumber);
  return item.Name ? `${code} · ${item.Name}` : code;
}

export interface SearchSectionsInput {
  response: SearchResponse | undefined;
  episodes?: readonly SearchMediaItem[];
  /** Les titres hors bibliothèque qu'on peut demander. */
  absent?: readonly CardModel[];
  /** La fiche du meilleur résultat. */
  fiche?: MediaItem;
}

/** La colonne de droite, dans l'ordre de tv-core. */
export function searchSections(src: SearchModelSources, { response, episodes = [], absent = [], fiche }: SearchSectionsInput): SearchSectionModel[] {
  const { t } = src;
  return searchPageSections(response, { episodes, absent: absent.length > 0 }).map((section): SearchSectionModel => {
    switch (section.key) {
      case "top":
        return { key: "top", top: topOf(src, section.hit, fiche) };
      case "person":
        return { key: "person", person: personOf(src, section.person) };
      case "titles":
        return { key: "titles", title: t("search:tv.titles"), count: String(section.total), cards: section.hits.map((hit) => posterCard(src, hit)) };
      case "absent":
        return { key: "absent", title: t("requests:searchRow"), cards: [...absent] };
      case "collections":
        return { key: "collections", title: t("search:collections"), count: String(section.total), cards: section.hits.map((hit) => posterCard(src, hit)) };
      case "people":
        return { key: "people", title: t("search:people"), count: String(section.total), people: section.people.map((p) => personOf(src, p)) };
      case "episodes":
        return {
          key: "episodes",
          title: t("search:episodes"),
          cards: section.episodes.map((episode) => {
            const item = src.full(episode);
            return src.episode(item, episodeLabel(item));
          }),
        };
      case "facets":
        return {
          key: "facets",
          title: t("search:facets"),
          facets: section.facets.map((f) => ({
            kind: f.kind,
            name: f.name,
            detail: `${t(`search:${f.kind}`)} · ${t("search:countTitles", { count: f.count })}`,
          })),
        };
    }
  });
}

/** Rien de tapé : les recherches récentes de l'appareil, et les genres les plus fournis. */
export function searchRest(t: TFunction, recents: string[], genres: ReadonlyArray<{ name: string }>): SearchRestModel {
  return {
    recentsTitle: t("search:recent"),
    recents,
    genresTitle: t("search:browseGenres"),
    genres: genres.map((genre) => genre.name),
  };
}

/** Rien ne répond. Un index qui se construit encore le dit : la même recherche trouvera plus tard. */
export function searchEmpty(t: TFunction, query: string, ready: boolean): { title: string; hint: string } {
  return { title: t("search:noResults", { query }), hint: ready ? t("search:tv.noResultsHint") : t("search:indexing") };
}
