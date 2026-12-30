import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import {
  useCardRatingTarget,
  useCardToggles,
  useItemTrailer,
  useJellyfinClient,
  useMediaItem,
  useMetadataArrival,
  useSeriesWatchState,
  useTrailerHint,
  type CardRatingTarget,
  type CardToggles,
  type ItemTrailer,
} from "@tentacle-tv/api-client";
import { lacksMetadata, trailerPublicUrl, type MediaItem, type NextEpisodeResult, type TrailerTarget } from "@tentacle-tv/shared";
import { useTVUserScore } from "../../components/cards/actions/useTVUserScore";
import { useTrailerPreparation } from "../../screens/trailer/useTrailerPreparation";
import type { DetailViewProps } from "../../redesign/screens/detail/DetailView";
import type { DetailActionsModel } from "../../redesign/screens/detail/detailTypes";
import { detailBackdropUri, detailPosterUri, detailSkin } from "./detailImages";
import { headerModelOf, playLabelOf } from "./detailModels";
import { creditsOf } from "./detailPeople";
import type { VigieGate } from "../vigie/useVigieGate";
import { useDetailCards, type DetailCards } from "./useDetailCards";
import { useDetailEpisodes, type DetailEpisodes } from "./useDetailEpisodes";
import { TV_TRAILER_PLATFORM, useDetailExtras, type DetailExtras } from "./useDetailExtras";

/**
 * Tout ce que la fiche refondue montre, tiré des hooks de l'app — les mêmes
 * que la fiche actuelle et que les autres plateformes :
 * - l'item (`useMediaItem`, la clé que les bascules patchent), la série d'un
 *   épisode ;
 * - la lecture (`useSeriesWatchState`), la bande-annonce (`useItemTrailer`),
 *   le rappel (`useTrailerHint`) ;
 * - Ma liste, favori, vu (`useCardToggles`, la logique unique des cartes) ;
 * - la note (`useCardRatingTarget`, portée « item » : un épisode note
 *   l'épisode) — nouvelle sur la fiche, elle n'existait que dans la feuille ;
 * - saisons et épisodes, extras, collection du film, titres proches.
 * Les gestes vivent à côté (`useDetailActions`) : ce hook ne navigue pas.
 */

export type DetailModelProps = Pick<
  DetailViewProps,
  | "header"
  | "actions"
  | "backdropUri"
  | "posterUri"
  | "skin"
  | "showTrailerHint"
  | "showMetadataHint"
  | "error"
  | "episodes"
  | "credits"
  | "extras"
  | "saga"
  | "similar"
  | "complete"
>;

export interface DetailModel {
  item: MediaItem | undefined;
  /** La série d'un épisode : ses genres, sa couleur, son image de secours. */
  series: MediaItem | undefined;
  props: DetailModelProps;
  watch: NextEpisodeResult | undefined;
  /** L'état de visionnage d'une série est connu (ou n'a pas lieu d'être). */
  playSettled: boolean;
  trailer: ItemTrailer;
  toggles: CardToggles;
  rating: CardRatingTarget;
  episodes: DetailEpisodes;
  extras: DetailExtras;
  cards: DetailCards;
  refetch: () => void;
}

/** `openSeasonId` : la saison où ouvrir une série (carte regroupée des « Derniers ajouts »). */
export function useDetailModel(itemId: string, gate: VigieGate | null, openSeasonId?: string): DetailModel {
  const { t, i18n } = useTranslation();
  const client = useJellyfinClient();
  const lang = i18n.language;
  const query = useMediaItem(itemId);
  const item = query.data;
  const isEpisode = item?.Type === "Episode";
  const isSeries = item?.Type === "Series";
  const { data: series } = useMediaItem(isEpisode ? item?.SeriesId : undefined);

  const watchQuery = useSeriesWatchState(isSeries ? item?.Id : undefined);
  const watch = watchQuery.data;
  const trailer = useItemTrailer(item, lang, TV_TRAILER_PLATFORM);
  // La bande-annonce se prépare côté serveur pendant qu'on lit la fiche — une
  // fois les listes arrivées : celle de TMDB peut faire passer la VF devant.
  useTrailerPreparation(trailer.settled ? onlineTrailerUrl(trailer.target) : undefined);
  const hint = useTrailerHint({ itemType: item?.Type, trailerVisible: trailer.visible, trailerSettled: trailer.settled });
  // Titre que Jellyfin n'a pas trouvé : la phrase de l'en-tête, et la fiche
  // qui se relit seule à l'annonce de Jellyfin (socket ouvert par l'accueil).
  useMetadataArrival(item);
  // Un visage vide tant que l'item se charge : les hooks s'appellent toujours.
  const toggles = useCardToggles(item ?? PLACEHOLDER);
  const rating = useCardRatingTarget(item ?? null, { scope: "item", enabled: !!item });
  const score = useTVUserScore(rating.identity) ?? null;
  const episodes = useDetailEpisodes(item, watch, isSeries ? openSeasonId : undefined);
  const extras = useDetailExtras(item, series, lang);
  const cards = useDetailCards(item, gate);

  // Une série n'a pas de flux à elle : sa qualité est celle de l'épisode qui se lirait.
  const streams = watch && watch.type !== "completed" ? watch.episode : undefined;
  const header = useMemo(() => (item ? headerModelOf({ item, series, streams, t, locale: lang }) : null), [item, series, streams, t, lang]);
  // Le générique d'un épisode est sur la fiche de sa série.
  const credits = useMemo(() => (item && !isEpisode ? creditsOf(item, t) : null), [item, isEpisode, t]);

  const { watchlist, favorite, watched } = toggles;
  const rateable = rating.identity !== null || rating.pending;
  const actions = useMemo<DetailActionsModel | undefined>(
    () =>
      item
        ? {
            play: playLabelOf(item, watch, t),
            trailer: trailer.visible,
            watchlist,
            favorite,
            watched,
            rating: rateable ? { score } : undefined,
          }
        : undefined,
    [item, watch, t, trailer.visible, watchlist, favorite, watched, rateable, score],
  );

  // La couleur de l'œuvre ; celle de sa série pour un épisode sans image.
  const skin = useMemo(() => detailSkin(item, series), [item, series]);
  const backdropUri = item ? detailBackdropUri(client, item) : undefined;

  const error = query.isError && !item ? { title: t("common:contentErrorTitle"), message: t("common:contentErrorMessage") } : null;

  return {
    item,
    series,
    props: {
      header,
      actions,
      backdropUri,
      posterUri: item && !backdropUri ? detailPosterUri(client, item) : undefined,
      skin,
      showTrailerHint: hint.show,
      showMetadataHint: lacksMetadata(item),
      error,
      episodes: episodes.model,
      credits,
      extras: isEpisode ? undefined : extras.extras,
      saga: cards.saga,
      similar: cards.similar,
      complete: cards.settled,
    },
    watch,
    playSettled: !isSeries || watch !== undefined || watchQuery.isError,
    trailer,
    toggles,
    rating,
    episodes,
    extras,
    cards,
    refetch: () => void query.refetch(),
  };
}

/** L'item vide d'une fiche qui se charge : `useCardToggles` n'y lit rien. */
const PLACEHOLDER = { Id: "", Name: "", Type: "Movie" } as MediaItem;

/** L'adresse de la bande-annonce en ligne que la fiche fait préparer (YouTube, Dailymotion). */
function onlineTrailerUrl(target: TrailerTarget | null): string | undefined {
  if (target?.kind === "remote") return target.trailer.Url;
  return target?.kind === "relay" ? trailerPublicUrl(target.entry.playback) : undefined;
}
