import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useSagaResponse, useSagaView, useSimilarItems } from "@tentacle-tv/api-client";
import {
  sagaCollectionIdOf,
  type ExternalSearchItem,
  type MediaItem,
} from "@tentacle-tv/shared";
import type { CardModel } from "../../redesign/cards/cardTypes";
import type { SagaModel } from "../../redesign/screens/detail/detailTypes";
import { absentCard, absentTrailerOf, tmdbPosterUri } from "../cards/absentCards";
import { useCardModelFactory, useCardModels, type CardModelOptions } from "../cards/cardModels";
import type { AbsentTitle } from "../vigie/absentTitle";
import { useSagaAbsent } from "../vigie/useSagaAbsent";
import type { VigieGate } from "../vigie/useVigieGate";
import { sagaHeadOf } from "./sagaModel";

/**
 * Les rangées d'affiches de la fiche, sur l'adaptateur des cartes
 * (`useCardModels` : marqueurs du modèle partagé, résolus pour la liste) :
 * - la collection d'un film (`useSagaView`) : ses volets de la bibliothèque, et
 *   à leur rang ceux qui manquent — tirés des `parts` de TMDB, leur affiche
 *   grisée (`absentCard`) ; garde ouverte, leur état et le geste « demander »
 *   (`useSagaAbsent`) ;
 * - « Dans les mêmes eaux » (`useSimilarItems`) : pour un film, une série.
 * Un épisode n'en a pas : sa série les porte.
 */

const yearOf = (item: MediaItem) => (item.ProductionYear ? String(item.ProductionYear) : undefined);
const POSTER: CardModelOptions = { variant: "poster", subtitle: yearOf };
/** La bande-annonce d'un volet absent de la saga, par sa clé TMDB. */
const sagaTrailer = (title: AbsentTitle | undefined) => (title ? absentTrailerOf(title.key) : undefined);
const NO_EXTERNAL: ReadonlyArray<{ pluginId: string; items: readonly ExternalSearchItem[] }> = [];

/** Les volets de la saga selon TMDB, sous la forme d'une source hors bibliothèque. */
function useSagaParts(item: MediaItem | undefined, lang: string) {
  const { data: response } = useSagaResponse(sagaCollectionIdOf(item), lang);
  return useMemo(() => {
    const parts = response?.saga?.parts ?? [];
    if (!parts.length) return NO_EXTERNAL;
    const items: ExternalSearchItem[] = parts.map((part) => ({
      id: String(part.tmdbId),
      kind: "movie",
      title: part.title,
      year: part.releaseDate ? Number(part.releaseDate.slice(0, 4)) : null,
      subtitle: null,
      imageUrl: tmdbPosterUri(part.posterPath) ?? null,
      href: "",
      badge: null,
      tmdbId: part.tmdbId,
    }));
    // `buildSagaView` écarte ceux que la bibliothèque a déjà.
    return [{ pluginId: "tmdb", items }];
  }, [response]);
}

export interface DetailCards {
  similar: CardModel[];
  saga: SagaModel | null;
  /** Les titres proches et la collection ont répondu : rien n'arrivera plus sous le générique. */
  settled: boolean;
  /** L'item Jellyfin d'une carte : sa feuille d'actions. */
  itemOf: (cardId: string) => MediaItem | undefined;
  /** Le titre absent derrière la carte d'un volet de la saga : le geste « demander ». */
  absentOf: (cardId: string) => AbsentTitle | undefined;
}

export function useDetailCards(item: MediaItem | undefined, gate: VigieGate | null): DetailCards {
  const { t, i18n } = useTranslation();
  const lang = (i18n.language || "fr").slice(0, 2);
  const isMovie = item?.Type === "Movie";
  const standalone = isMovie || item?.Type === "Series" ? item : undefined;
  const similarQuery = useSimilarItems(standalone?.Id, standalone?.ParentId);
  const similarItems = similarQuery.data;
  const external = useSagaParts(isMovie ? item : undefined, lang);
  const { view, collectionId } = useSagaView(isMovie ? item : undefined, { lang, external });
  // Les volets absents : ce que la garde y change (l'entrée « collection » des demandes).
  const absent = useSagaAbsent(view ?? null, gate);

  const similar = useCardModels(similarItems, POSTER);
  const factory = useCardModelFactory();
  const saga = useMemo<SagaModel | null>(() => {
    if (!view) return null;
    return {
      ...sagaHeadOf(view, t),
      cards: view.entries.map((entry) => {
        if (entry.kind === "library") return factory(entry.item, POSTER);
        const { title, year, imageUrl } = entry.item;
        const face = absent.faceOf(entry);
        return { ...absentCard({ id: entry.key, title, year, posterUri: imageUrl ?? undefined, absent: face.absent, trailer: sagaTrailer(absent.titleOf(entry.key)) }), focusNote: face.focusNote };
      }),
    };
  }, [view, t, factory, absent]);

  const byId = useMemo(() => {
    const map = new Map<string, MediaItem>();
    for (const it of similarItems ?? []) map.set(it.Id, it);
    for (const entry of view?.entries ?? []) if (entry.kind === "library") map.set(entry.item.Id, entry.item);
    return map;
  }, [similarItems, view]);
  const itemOf = useCallback((cardId: string) => byId.get(cardId), [byId]);

  const settled = !standalone || (!similarQuery.isLoading && (!collectionId || view !== null));
  return { similar, saga, settled, itemOf, absentOf: absent.titleOf };
}
