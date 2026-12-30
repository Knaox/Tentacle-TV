import { getNextEpisode, i18n, resolveSeasonSelection, type MediaItem, type NextEpisodeResult } from "@tentacle-tv/shared";
import { detailAnchorIndex } from "@tentacle-tv/tv-core";
import type { DetailActionsModel, DetailHeaderModel, EpisodesModel } from "../../../src/redesign/screens/detail/detailTypes";
import { headerModelOf, playLabelOf, plainText } from "../../../src/redesignWiring/detail/detailModels";
import { episodeModelOf, seasonTabOf } from "../../../src/redesignWiring/detail/episodeModels";
import type { BenchData } from "./benchData";
import { seriesOf } from "./models";

/**
 * La fiche, en petit, comme l'intégration la tire : les fonctions de l'app
 * (`headerModelOf`, `playLabelOf`, `episodeModelOf`), l'état de visionnage d'une
 * série (`getNextEpisode`, la règle de `useSeriesWatchState`) et la saison à
 * ouvrir (`resolveSeasonSelection`, celle de `useSeasonBrowser`).
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

export { plainText };

/** L'épisode qui se lirait : il dit la qualité d'une série. */
const streamsOf = (watch?: NextEpisodeResult) => (watch && watch.type !== "completed" ? watch.episode : undefined);

export function headerOf(data: BenchData, item: MediaItem, watch?: NextEpisodeResult): DetailHeaderModel {
  const series = item.Type === "Episode" ? seriesOf(data, item) : undefined;
  return headerModelOf({ item: series ? { ...item, SeriesName: item.SeriesName ?? series.Name } : item, series, streams: streamsOf(watch), t, locale: i18n.language });
}

/** L'image plein cadre : le fond de l'œuvre ; pour un épisode, SON image 16:9. */
export function backdropOf(data: BenchData, item: MediaItem): string | undefined {
  if (item.Type === "Episode") return data.image(item.Id, "Primary") ?? (item.SeriesId ? data.image(item.SeriesId, "Backdrop") : undefined);
  return data.image(item.Id, "Backdrop");
}

/** Tous les épisodes connus d'une série, spéciaux exclus, dans l'ordre (la requête de `useSeriesWatchState`). */
function seriesEpisodes(data: BenchData, seriesId: string): MediaItem[] {
  const all: MediaItem[] = [];
  for (const seasonId of data.snapshot.seasons[seriesId] ?? []) all.push(...data.items(data.snapshot.episodes[seasonId]));
  return all
    .filter((episode) => (episode.ParentIndexNumber ?? 0) > 0)
    .sort((a, b) => (a.ParentIndexNumber ?? 0) - (b.ParentIndexNumber ?? 0) || (a.IndexNumber ?? 0) - (b.IndexNumber ?? 0));
}

export function watchStateOf(data: BenchData, seriesId: string): NextEpisodeResult {
  return getNextEpisode(seriesEpisodes(data, seriesId));
}

export function actionsOf(data: BenchData, item: MediaItem, watch?: NextEpisodeResult): DetailActionsModel {
  return {
    play: playLabelOf(item, watch, t),
    trailer: false,
    watchlist: item.UserData?.Likes === true,
    favorite: item.UserData?.IsFavorite === true,
    watched: item.UserData?.Played === true,
    rating: item.ProviderIds?.Tmdb ? { score: data.snapshot.ratings[item.Id] ?? null } : undefined,
  };
}

export interface EpisodesOptions {
  /** La saison choisie (pastille), ou celle de l'épisode ouvert. */
  seasonId?: string;
  /** Fiche d'épisode : l'épisode ouvert ; sa saison seule, par son nom. */
  currentEpisodeId?: string;
  watch?: NextEpisodeResult;
}

export function episodesOf(data: BenchData, seriesId: string, options: EpisodesOptions = {}): EpisodesModel | null {
  const seasons = data.items(data.snapshot.seasons[seriesId]);
  if (!seasons.length) return null;
  const selection = resolveSeasonSelection({ seasons, preferredSeasonId: options.seasonId, watchState: options.watch, watchPending: false });
  const highlightId = options.currentEpisodeId ?? streamsOf(options.watch)?.Id;
  const list = selection.seasonId ? data.items(data.snapshot.episodes[selection.seasonId]) : [];
  const episodes = list.map((episode) => episodeModelOf(episode, data.image(episode.Id, "Primary"), t));
  return {
    title: options.currentEpisodeId ? seasons.find((season) => season.Id === selection.seasonId)?.Name ?? "" : undefined,
    seasons: seasons.map(seasonTabOf),
    selectedSeasonId: selection.seasonId,
    episodes,
    anchorIndex: detailAnchorIndex(episodes.map((episode) => episode.id), highlightId),
  };
}
