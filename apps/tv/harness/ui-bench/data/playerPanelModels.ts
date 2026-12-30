import {
  buildQualityLadder,
  extractSourceQuality,
  i18n,
  type MediaItem,
  type QualityKey,
} from "@tentacle-tv/shared";
import type { EpisodesPanelModel, SettingsPanelModel, TracksPanelModel } from "../../../src/redesign/screens/player/playerTypes";
// Le libellé d'une piste tel que l'app le calcule (`useTVTrackLists`), et les
// MÊMES projections que le lecteur Apple TV (`redesignWiring/player`) : le
// banc montre exactement ce que l'app montrera.
import { formatTrackLabel } from "../../../src/utils/playerHelpers";
import type { ImageUrl } from "../../../src/redesignWiring/player/playerArt";
import { buildEpisodesPanel, buildSettingsPanel, buildTracksPanel } from "../../../src/redesignWiring/player/playerPanelModels";
import type { BenchData } from "./benchData";
import { seasonEpisodes, t } from "./playerModels";

/**
 * Les panneaux du lecteur, sur les vraies données : les pistes d'un élément
 * (`MediaSources[0].MediaStreams`), ses réglages (`buildQualityLadder`,
 * `extractSourceQuality`) et les saisons/épisodes d'une série.
 */

export interface TrackChoice {
  /** Index Jellyfin de la piste audio ; défaut : la piste par défaut. */
  audio?: number;
  /** Index Jellyfin des sous-titres ; -1 : désactivés (défaut). */
  subtitle?: number;
}

export interface QualityChoice {
  quality?: QualityKey;
  /** Le palier retenu vient du plafond automatique de débit. */
  auto?: boolean;
}

export function tracksOf(item: MediaItem, choice: TrackChoice = {}): TracksPanelModel {
  const source = item.MediaSources?.[0];
  const streams = source?.MediaStreams ?? [];
  const tracks = (type: "Audio" | "Subtitle") =>
    streams.filter((stream) => stream.Type === type).map((stream) => ({ index: stream.Index, label: formatTrackLabel(stream), stream }));
  const audioStreams = streams.filter((stream) => stream.Type === "Audio");
  const audioIndex = choice.audio ?? (audioStreams.find((stream) => stream.IsDefault) ?? audioStreams[0])?.Index ?? -1;
  return buildTracksPanel({
    audio: tracks("Audio"),
    subtitles: tracks("Subtitle"),
    audioIndex,
    subtitleIndex: choice.subtitle ?? -1,
    t,
    locale: i18n.language,
  });
}

export function settingsOf(item: MediaItem, choice: QualityChoice = {}): SettingsPanelModel {
  return buildSettingsPanel({
    qualityKey: choice.quality ?? "original",
    qualityPresets: buildQualityLadder(item.MediaSources?.[0]),
    source: extractSourceQuality(item),
    sourceBitrate: item.MediaSources?.[0]?.Bitrate,
    autoCap: choice.auto === true,
    t,
    locale: i18n.language,
  });
}

const imageOf = (data: BenchData): ImageUrl => (id, type) => data.image(id, type);

/**
 * Le panneau des épisodes d'une série, ouvert sur la saison `seasonIndex`.
 * `forceWatched` : une saison vue de bout en bout, qu'aucune série du compte
 * de test n'a — posée À LA MAIN pour montrer les coches (scène étiquetée).
 */
export function episodesPanelOf(
  data: BenchData,
  series: MediaItem,
  seasonIndex: number,
  options: { currentId?: string; loading?: boolean; forceWatched?: boolean } = {},
): EpisodesPanelModel {
  const seasonIds = data.snapshot.seasons[series.Id] ?? [];
  const activeSeasonId = seasonIds[seasonIndex] ?? seasonIds[0] ?? "";
  const panel = buildEpisodesPanel({
    seriesTitle: series.Name ?? "",
    seasons: data.items(seasonIds),
    activeSeasonId,
    episodes: seasonEpisodes(data, activeSeasonId),
    currentEpisodeId: options.currentId,
    loading: options.loading === true,
    image: imageOf(data),
    t,
  });
  return {
    ...panel,
    // L'instantané n'a pas toujours le compte d'une saison : ses épisodes le donnent.
    seasons: panel.seasons.map((season) => ({
      ...season,
      count: season.count ?? data.snapshot.episodes[season.id]?.length,
    })),
    episodes: options.forceWatched ? panel.episodes.map((row) => ({ ...row, watched: true })) : panel.episodes,
  };
}
