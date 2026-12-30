import type { SearchItemHit, SearchMediaItem, SearchPersonHit, SearchResponse } from "@tentacle-tv/shared";
import { tvSearchFacets, type TvSearchFacet } from "./searchSections";

/**
 * La colonne des résultats de l'Apple TV et d'Android TV (artefact « Mue TV »,
 * `found`), de haut en bas :
 *
 * 1. le MEILLEUR RÉSULTAT, en grande ligne : toujours un titre. Quand le moteur
 *    met une personne en tête (« cary grant »), la grande ligne montre son
 *    meilleur titre, et la personne passe juste dessous ;
 * 2. la PERSONNE, en une ligne ;
 * 3. « Films et séries », en une seule rangée, au classement du moteur ;
 * 4. « À demander », hors de la bibliothèque ;
 * 5. ce que l'artefact ne montre pas et que le moteur trouve aussi : les
 *    collections, les autres personnes, les épisodes, les genres et studios.
 *
 * La LG garde ses propres rangées (`tvSearchSections`). Module pur.
 */

export type SearchPageSection =
  | { key: "top"; hit: SearchItemHit }
  | { key: "person"; person: SearchPersonHit }
  /** `total` : combien d'autres titres répondent, sans celui de la grande ligne. */
  | { key: "titles"; hits: SearchItemHit[]; total: number }
  | { key: "absent" }
  | { key: "collections"; hits: SearchItemHit[]; total: number }
  | { key: "people"; people: SearchPersonHit[]; total: number }
  | { key: "episodes"; episodes: SearchMediaItem[] }
  | { key: "facets"; facets: TvSearchFacet[] };

export type SearchPageKey = SearchPageSection["key"];

export interface SearchPageExtras {
  /** Les épisodes, que le moteur cherche à part. */
  episodes?: readonly SearchMediaItem[];
  /** Des titres hors bibliothèque sont à demander. */
  absent?: boolean;
}

/** Au classement du moteur : films et séries mêlés, le mieux noté d'abord, l'ordre reçu à égalité. */
const ranked = (hits: readonly SearchItemHit[]) => [...hits].sort((a, b) => b.score - a.score);

export function searchPageSections(data: SearchResponse | undefined, { episodes = [], absent = false }: SearchPageExtras = {}): SearchPageSection[] {
  const sections: SearchPageSection[] = [];
  if (data) {
    const best = data.top;
    const titles = ranked([...data.movies, ...data.series]);
    const top = best?.kind === "item" ? best.hit : titles.shift();
    const people = best?.kind === "person" ? [best.hit, ...data.people] : data.people;
    const topIsCollection = top?.item.Type === "BoxSet";
    if (top) sections.push({ key: "top", hit: top });
    if (people[0]) sections.push({ key: "person", person: people[0] });
    if (titles.length > 0) {
      const total = data.totals.movies + data.totals.series - (top && !topIsCollection ? 1 : 0);
      sections.push({ key: "titles", hits: titles, total: Math.max(total, titles.length) });
    }
    if (absent) sections.push({ key: "absent" });
    if (data.collections.length > 0) {
      const total = data.totals.collections - (topIsCollection ? 1 : 0);
      sections.push({ key: "collections", hits: data.collections, total: Math.max(total, data.collections.length) });
    }
    if (people.length > 1) sections.push({ key: "people", people: people.slice(1), total: Math.max(data.totals.people - 1, people.length - 1) });
  } else if (absent) sections.push({ key: "absent" });
  if (episodes.length > 0) sections.push({ key: "episodes", episodes: [...episodes] });
  const facets = data ? tvSearchFacets(data.genres, data.studios) : [];
  if (facets.length > 0) sections.push({ key: "facets", facets });
  return sections;
}

/**
 * Le meilleur titre d'une réponse, celui de la grande ligne : son résumé et sa
 * couleur ne sont pas dans la réponse du moteur, ils viennent de sa fiche.
 */
export function searchTopTitleId(data: SearchResponse | undefined): string | null {
  const [first] = searchPageSections(data);
  return first?.key === "top" ? first.hit.item.Id : null;
}

/**
 * Le temps que le même titre doit rester en tête avant que sa fiche ne se lise.
 * Une fiche déjà lue sert aussitôt ; sinon, jamais une requête par frappe.
 */
export const SEARCH_TOP_SETTLE_MS = 500;
