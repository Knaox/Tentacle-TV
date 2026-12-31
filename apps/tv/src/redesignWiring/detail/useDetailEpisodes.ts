import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useJellyfinClient, useSeasonBrowser } from "@tentacle-tv/api-client";
import type { MediaItem, NextEpisodeResult } from "@tentacle-tv/shared";
import { detailAnchorIndex } from "@tentacle-tv/tv-core";
import type { EpisodeModel, EpisodesModel } from "../../redesign/screens/detail/detailTypes";
import { useCardMetrics } from "../../redesign/cards/cardSizeMode";
import { episodeStillUri } from "./detailImages";
import { episodeModelOf, seasonTabOf } from "./episodeModels";

/**
 * Les saisons et les épisodes de la fiche (série, ou série d'un épisode) —
 * la mécanique commune `useSeasonBrowser` :
 * - fiche d'une SÉRIE : la saison de l'épisode à reprendre, ATTENDUE (pas de
 *   saison provisoire : une liste qui changerait sous le focus le perdrait) —
 *   ou, ouverte depuis une carte regroupée des « Derniers ajouts », la saison
 *   de son dernier ajout (`openSeasonId`), d'emblée ;
 * - fiche d'un ÉPISODE : sa saison seule, par son nom ; les autres se
 *   choisissent sur la fiche de la série, à un OK de là.
 * Sans les sources : une longue saison pèse dix fois plus avec (cf.
 * `useSeasonEpisodeList`).
 */

export interface DetailEpisodes {
  /** `null` : pas de section (film, collection) ou série sans saison. */
  model: EpisodesModel | null;
  select: (seasonId: string) => void;
  prefetch: (seasonId: string) => void;
  /** L'épisode Jellyfin d'une vignette : la lecture, la feuille de l'appui long. */
  episodeOf: (episodeId: string) => MediaItem | undefined;
}

export function useDetailEpisodes(
  item: MediaItem | undefined,
  watch: NextEpisodeResult | undefined,
  openSeasonId?: string,
): DetailEpisodes {
  const { t } = useTranslation();
  const client = useJellyfinClient();
  const isSeries = item?.Type === "Series";
  const isEpisode = item?.Type === "Episode";
  const seriesId = isSeries ? item?.Id : isEpisode ? item?.SeriesId : undefined;
  const openedSeasonId = isEpisode ? item?.SeasonId : undefined;

  const browser = useSeasonBrowser({
    seriesId,
    preferredSeasonId: openedSeasonId ?? openSeasonId,
    followResume: isSeries,
    currentEpisodeSeasonId: openedSeasonId,
    sources: false,
    provisional: false,
  });

  const followed = isSeries && watch && watch.type !== "completed" ? watch.episode.Id : undefined;
  const highlightId = isEpisode ? item?.Id : followed;
  const { seasons, episodes, selectedSeasonId } = browser;

  const { scale } = useCardMetrics();
  const models = useMemo<EpisodeModel[] | null>(
    () => episodes?.map((episode) => episodeModelOf(episode, episodeStillUri(client, episode, scale), t)) ?? null,
    [episodes, client, t, scale],
  );

  const seasonName = isEpisode ? item?.SeasonName ?? "" : undefined;
  const model = useMemo<EpisodesModel | null>(() => {
    if (!seriesId) return null;
    // Les saisons se chargent : la section est là, en vignettes fantômes — rien ne saute.
    if (!seasons) return { title: seasonName, seasons: [], episodes: null };
    if (seasons.length === 0) return null;
    return {
      title: seasonName,
      seasons: seasons.map(seasonTabOf),
      selectedSeasonId,
      episodes: models,
      anchorIndex: detailAnchorIndex(models?.map((episode) => episode.id) ?? null, highlightId),
    };
  }, [seriesId, seasonName, seasons, models, highlightId, selectedSeasonId]);

  const episodeOf = useCallback((episodeId: string) => episodes?.find((episode) => episode.Id === episodeId), [episodes]);

  return { model, select: browser.select, prefetch: browser.prefetch, episodeOf };
}
