import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useSearchDiscover, useSearchEpisodes, useTentacleSearch } from "@tentacle-tv/api-client";
import { foldForSearch, type MediaItem, type SearchMediaItem, type SearchResponse } from "@tentacle-tv/shared";
import { searchFirstResultKey, searchSubmitAnswer, searchTopTitleId, type SearchSubmitAnswer } from "@tentacle-tv/tv-core";
import { useStableHandler } from "../../hooks/useStableHandler";
import type { SearchContentModel } from "../../redesign/screens/search/searchViewModel";
import { searchEmpty, searchRest, searchSections, type SearchModelSources } from "./searchModels";
import type { AbsentTitle } from "../vigie/absentTitle";
import { useSearchAbsent } from "../vigie/useSearchAbsent";
import { useSearchGaps, type SearchGap } from "../vigie/useSearchGaps";
import type { VigieGate } from "../vigie/useVigieGate";
import type { SearchInput } from "./useSearchInput";
import { createStableSectionsMemory, stabilizeSections } from "./stableSections";
import { useTopFiche } from "./useTopFiche";

const RESULTS_LIMIT = 12;
/** Une réponse qui tarde plus que cela se dit : d'ici là, la page du repos reste. */
const SLOW_MS = 400;

export interface SearchResults {
  content: SearchContentModel;
  /** « Rechercher » au clavier système : où mener le focus (`searchSubmitAnswer`), à la dernière réponse… */
  submitAnswer: SearchSubmitAnswer;
  /** … et à l'instant même : une lettre qui vient d'être tapée ne redessine pas la page. */
  submitAnswerNow: () => SearchSubmitAnswer;
  /** La clé du premier résultat (le meilleur), ou rien. */
  firstKey: string | null;
  /** Le titre derrière une carte ou le meilleur résultat : navigation, feuille d'actions. */
  itemOf: (id: string) => MediaItem | undefined;
  /** Le titre absent derrière une carte de la rangée « À demander ». */
  absentOf: (id: string) => AbsentTitle | undefined;
  /** La série incomplète derrière une carte de la rangée « À demander ». */
  gapOf: (id: string) => SearchGap | undefined;
}

const NO_ABSENT = () => undefined;
const NO_GAP = () => undefined;

/** Tous les titres d'une réponse, par identifiant : ce qu'une carte désigne. */
function titlesOf(data: SearchResponse | undefined, episodes: SearchMediaItem[]): Map<string, SearchMediaItem> {
  const titles = new Map<string, SearchMediaItem>();
  if (data?.top?.kind === "item") titles.set(data.top.hit.item.Id, data.top.hit.item);
  for (const hit of [...(data?.movies ?? []), ...(data?.series ?? []), ...(data?.collections ?? [])]) titles.set(hit.item.Id, hit.item);
  for (const episode of episodes) titles.set(episode.Id, episode);
  return titles;
}

/** Vrai quand `on` tient depuis `ms`. */
function useLasting(on: boolean, ms: number): boolean {
  const [lasting, setLasting] = useState(false);
  useEffect(() => {
    if (!on) return undefined;
    const timer = setTimeout(() => setLasting(true), ms);
    return () => {
      clearTimeout(timer);
      setLasting(false);
    };
  }, [on, ms]);
  return on && lasting;
}

/**
 * La colonne de droite de la recherche, tirée du moteur de Tentacle : rien de
 * tapé → les recherches récentes et les genres ; réponse → les sections de
 * tv-core, celles de la frappe précédente tant que la suivante n'est pas là ;
 * rien trouvé → la phrase qui le dit. La première réponse ne se fait pas
 * attendre : la page du repos reste jusqu'à elle, et une réponse qui tarde
 * vraiment prend la forme d'aplats.
 */
export function useSearchResults(src: SearchModelSources, input: SearchInput, gate: VigieGate | null): SearchResults {
  const { source, debounced, recents } = input;
  const search = useTentacleSearch(debounced, { limit: RESULTS_LIMIT });
  const episodes = useSearchEpisodes(debounced, { limit: RESULTS_LIMIT });
  const discover = useSearchDiscover(true);
  const data = search.data;
  const episodeItems = episodes.data?.episodes;
  const genres = discover.data?.genres;
  // La réponse montrée peut être celle d'une frappe précédente, gardée pendant
  // la requête suivante.
  const current = data !== undefined && foldForSearch(data.query) === foldForSearch(debounced);

  // Hors bibliothèque, ce qu'on peut demander (l'entrée « recherche » des
  // demandes) — rien tant que la garde Vigie est fermée.
  const owned = useMemo(() => libraryTitlesOf(data), [data]);
  const absent = useSearchAbsent(gate, debounced, owned);
  // Les séries de la bibliothèque à qui il manque des saisons, en tête de la
  // même rangée (`useSearchGaps`) — leur affiche, celle de la bibliothèque.
  const posterOf = useCallback((item: SearchMediaItem) => src.poster(src.full(item), "tile"), [src]);
  const gaps = useSearchGaps(gate, data, posterOf);
  const fiche = useTopFiche(useMemo(() => searchTopTitleId(data), [data]));
  // Ce qui n'a pas changé depuis la frappe précédente garde son modèle
  // (`stabilizeSections`) : seules les cartes neuves se dessinent.
  const memory = useRef(createStableSectionsMemory());
  const sections = useMemo(() => {
    const cards = [...(gaps?.cards ?? []), ...(absent?.cards ?? [])];
    return stabilizeSections(memory.current, searchSections(src, { response: data, episodes: episodeItems, absent: cards, fiche }));
  }, [src, data, episodeItems, gaps, absent, fiche]);

  const idle = debounced.length === 0;
  const loading = !idle && data === undefined && search.isFetching;
  const slow = useLasting(loading, SLOW_MS);
  // Un moteur injoignable ne dit rien de plus qu'une recherche vaine.
  const empty = !idle && ((current && !search.isFetching && sections.length === 0) || (data === undefined && search.isError));
  const { t } = src;
  const ready = data?.ready ?? true;
  const content = useMemo<SearchContentModel>(() => {
    if (empty) return { kind: "empty", ...searchEmpty(t, debounced, ready) };
    if (slow) return { kind: "loading", label: t("search:searching") };
    if (idle || loading) return { kind: "idle", rest: searchRest(t, recents, genres ?? []) };
    return { kind: "results", sections };
  }, [idle, empty, loading, slow, t, debounced, ready, recents, genres, sections]);

  const titles = useMemo(() => titlesOf(data, episodeItems ?? []), [data, episodeItems]);
  const itemOf = useCallback((id: string) => {
    const title = titles.get(id);
    return title ? src.full(title) : undefined;
  }, [titles, src]);

  const submitAnswerNow = useStableHandler(() => searchSubmitAnswer({
    typed: source.get(), debounced, current, fetching: search.isFetching, failed: search.isError, sections: sections.length,
  }));

  return {
    content,
    submitAnswer: searchSubmitAnswer({
      typed: debounced, debounced, current, fetching: search.isFetching, failed: search.isError, sections: sections.length,
    }),
    submitAnswerNow,
    firstKey: searchFirstResultKey(sections.map((section) => section.key)),
    itemOf,
    absentOf: absent?.titleOf ?? NO_ABSENT,
    gapOf: gaps?.gapOf ?? NO_GAP,
  };
}

/** Ce que la bibliothèque a déjà répondu, meilleur résultat compris : la rangée « À demander » ne le propose pas une seconde fois. */
function libraryTitlesOf(data: SearchResponse | undefined): Array<{ name: string; year: number | null }> {
  const top = data?.top?.kind === "item" ? [data.top.hit] : [];
  return [...top, ...(data?.movies ?? []), ...(data?.series ?? [])].map((hit) => ({ name: hit.item.Name, year: hit.item.ProductionYear ?? null }));
}
