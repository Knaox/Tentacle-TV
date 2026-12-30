import {
  ticksToSeconds,
  type MediaItem,
  type QualityKey,
  type QualityPreset,
  type SourceQuality,
} from "@tentacle-tv/shared";
import { trackNames, type TrackSource } from "@tentacle-tv/tv-core";
import { formatClock } from "../../redesign/screens/player/formatClock";
import type { Translate } from "../../redesign/screens/player/playerLabels";
import type {
  EpisodeRowModel,
  EpisodesPanelModel,
  SettingsPanelModel,
  TrackOptionModel,
  TracksPanelModel,
} from "../../redesign/screens/player/playerTypes";
import type { ImageUrl } from "./playerArt";

/**
 * Les panneaux du lecteur, projetés dans le contrat de la vue : les pistes
 * (celles que `useTVTrackLists` propose), la qualité (les paliers de
 * `buildQualityLadder`) et les épisodes d'une saison (`useSeasonBrowser`).
 */

/** Les sous-titres éteints : une option comme les autres, clé « -1 ». */
export const SUBTITLES_OFF_KEY = "-1";

export function buildTracksPanel(args: {
  audio: readonly TrackSource[];
  subtitles: readonly TrackSource[];
  audioIndex: number;
  subtitleIndex: number;
  t: Translate;
  locale: string;
}): TracksPanelModel {
  const { t, locale } = args;
  const options = (tracks: readonly TrackSource[], chosen: number): TrackOptionModel[] => {
    const names = trackNames(tracks, t, locale);
    return tracks.map((track, i) => ({ key: String(track.index), ...names[i], selected: track.index === chosen }));
  };
  return {
    audio: options(args.audio, args.audioIndex),
    subtitles: [
      { key: SUBTITLES_OFF_KEY, label: t("player:subtitlesDisabled"), selected: args.subtitleIndex === -1 },
      ...options(args.subtitles, args.subtitleIndex),
    ],
  };
}

/** « 42 Mb/s », « 8 Mb/s » : un ordre de grandeur, une décimale sous un mégabit seulement. */
function rateLabel(t: Translate, bps: number | null | undefined, locale: string): string | undefined {
  if (!bps || bps <= 0) return undefined;
  const value = bps / 1e6;
  const shown = value >= 1 ? Math.round(value) : Math.max(0.1, Math.round(value * 10) / 10);
  return t("player:tv.mbps", { value: shown.toLocaleString(locale) });
}

/** Le volet de la qualité : l'original — sa définition, son HDR, son débit — et le débit des paliers. */
export function buildSettingsPanel(args: {
  qualityKey: QualityKey;
  qualityPresets: readonly QualityPreset[];
  source: SourceQuality | undefined;
  /** Le débit du fichier. */
  sourceBitrate: number | undefined;
  /** Le palier retenu vient du plafond automatique de débit : « Auto ». */
  autoCap: boolean;
  t: Translate;
  locale: string;
}): SettingsPanelModel {
  const { source, t, locale } = args;
  const range = source?.isDolbyVision ? "Dolby Vision" : source?.isHDR ? "HDR" : null;
  const original = [source?.resolution, range, rateLabel(t, args.sourceBitrate, locale)].filter(Boolean).join(" · ") || undefined;
  return {
    quality: args.qualityPresets.map((preset): TrackOptionModel => {
      const selected = preset.key === args.qualityKey;
      return {
        key: preset.key,
        label: t(`player:${preset.key}`),
        detail: preset.key === "original" ? original : rateLabel(t, preset.bitrate, locale),
        selected,
        auto: selected && args.autoCap,
      };
    }),
  };
}

/** « Vu · 24:10 », « Encore 12 min · 24:10 », la durée seule ; celui qui se lit le dit. */
function episodeNote(episode: MediaItem, current: boolean, t: Translate): string | undefined {
  if (current) return t("player:nowPlaying");
  if (!episode.RunTimeTicks) return undefined;
  const seconds = Math.round(ticksToSeconds(episode.RunTimeTicks));
  const time = formatClock(seconds);
  if (episode.UserData?.Played) return t("player:tv.episodeSeen", { time });
  const percent = episode.UserData?.PlayedPercentage ?? 0;
  if (percent <= 0) return time;
  return t("player:tv.episodeLeft", { count: Math.max(1, Math.round((seconds * (1 - percent / 100)) / 60)), time });
}

export function buildEpisodeRow(episode: MediaItem, context: { current: boolean; image: ImageUrl; t: Translate }): EpisodeRowModel {
  const { current, t } = context;
  const name = episode.Name ?? "";
  return {
    id: episode.Id,
    title: episode.IndexNumber != null ? t("player:tv.episodeTitle", { number: episode.IndexNumber, title: name }) : name,
    note: episodeNote(episode, current, t),
    // La vignette à deux fois sa largeur en points : l'Apple TV 4K rend à ×2.
    imageUri: context.image(episode.Id, "Primary", { width: 356, quality: 80 }),
    watched: episode.UserData?.Played === true,
    current,
  };
}

export function buildEpisodesPanel(args: {
  seriesTitle: string;
  seasons: readonly MediaItem[] | undefined;
  activeSeasonId: string | undefined;
  episodes: readonly MediaItem[] | undefined;
  currentEpisodeId: string | undefined;
  loading: boolean;
  image: ImageUrl;
  t: Translate;
}): EpisodesPanelModel {
  const { t } = args;
  return {
    seriesTitle: args.seriesTitle,
    activeSeasonId: args.activeSeasonId ?? "",
    loading: args.loading || !args.episodes,
    seasons: (args.seasons ?? []).map((season) => ({
      id: season.Id,
      label: season.Name ?? "",
      // Le nombre d'épisodes : `RecursiveItemCount`, que `useSeasons` demande.
      count: season.RecursiveItemCount ?? season.ChildCount ?? undefined,
    })),
    episodes: (args.episodes ?? []).map((episode) =>
      buildEpisodeRow(episode, { current: episode.Id === args.currentEpisodeId, image: args.image, t }),
    ),
  };
}
