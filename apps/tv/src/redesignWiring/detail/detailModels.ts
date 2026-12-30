import { type MediaItem, type NextEpisodeResult } from "@tentacle-tv/shared";
import { tvClock, tvRating, tvRuntime, tvTags, tvTimeLeft } from "@tentacle-tv/tv-core";
import type { MetaItem } from "../../redesign/hero/MetaLine";
import type { DetailHeaderModel } from "../../redesign/screens/detail/detailTypes";

/**
 * L'en-tête et la lecture de la fiche, tirés de l'item Jellyfin dans les mots
 * de l'artefact « Mue TV ». Pur : aucune requête, aucun état ; le banc passe par
 * les mêmes fonctions.
 */

export type Translate = (key: string, options?: Record<string, unknown>) => string;

/** Au-delà, la ligne d'infos ne tiendrait plus. */
const GENRES_MAX = 3;

/** Les résumés Jellyfin portent parfois du HTML (« <br>Source: crunchyroll »). */
export function plainText(value: string | null | undefined): string | undefined {
  const text = value?.replace(/<br\s*\/?>/gi, " ").replace(/<[^>]+>/g, "").replace(/\s+/g, " ").trim();
  return text || undefined;
}

/** 0 à 1, ou `undefined` quand il n'y a rien à reprendre (titre vu, jamais commencé). */
export function progressOf(item: MediaItem): number | undefined {
  const pct = item.UserData?.PlayedPercentage ?? 0;
  return item.UserData?.Played || pct <= 0 ? undefined : pct / 100;
}

/** « Encore 12 min », « Encore 2 h 07 » ; rien pour un titre pas commencé, ou fini. */
export function remainingOf(item: MediaItem, t: Translate): string | undefined {
  const time = tvTimeLeft(item.RunTimeTicks, item.UserData?.PlayedPercentage);
  return time ? t("tvDetail:timeLeft", { time }) : undefined;
}

/** « 2013 à 2016 » pour une série finie, « 2013 » sinon. */
function yearsOf(item: MediaItem, t: Translate): string | null {
  const from = item.ProductionYear;
  if (!from) return null;
  const to = item.Type === "Series" && item.Status === "Ended" && item.EndDate ? new Date(item.EndDate).getUTCFullYear() : from;
  return Number.isFinite(to) && to > from ? t("tvDetail:years", { from, to }) : String(from);
}

/** « 12 min » pour un film, « 2:30 » pour un épisode, « 1 saison, 3 épisodes » pour une série. */
function lengthOf(item: MediaItem, t: Translate): string | null {
  if (item.Type === "Episode") return item.RunTimeTicks ? tvClock(item.RunTimeTicks) : null;
  if (item.Type !== "Series") return tvRuntime(item.RunTimeTicks);
  const seasons = item.ChildCount ? t("common:seasonsCount", { count: item.ChildCount }) : null;
  const episodes = item.RecursiveItemCount ? t("requests:seasonEpisodes", { count: item.RecursiveItemCount }) : null;
  return [seasons, episodes].filter(Boolean).join(", ") || null;
}

export interface FactsInput {
  item: MediaItem;
  /** La série d'un épisode : ses genres, quand l'épisode n'en a pas. */
  series?: MediaItem;
  /** Le titre dont les flux disent la qualité : un épisode, pour une série qui n'en a pas. */
  streams?: MediaItem;
  t: Translate;
  locale: string;
}

/** La ligne d'infos : l'année, la durée, les genres, trois étiquettes au plus, la note. */
export function factsOf({ item, series, streams, t, locale }: FactsInput): MetaItem[] {
  const genres = (item.Genres?.length ? item.Genres : series?.Genres ?? []).slice(0, GENRES_MAX).join(", ");
  const words = [yearsOf(item, t), lengthOf(item, t), genres].filter((word): word is string => !!word);
  const tags = tvTags(streams ?? item, locale).map((badge) => ({ badge }));
  // Un épisode ne dit pas de note : celle qu'on lit est celle de sa série.
  const rating = item.Type !== "Episode" && item.CommunityRating ? [{ rating: tvRating(item.CommunityRating, locale) }] : [];
  return [...words, ...tags, ...rating];
}

/** « Caminandes, saison 1, épisode 3 » : la pastille d'un épisode. */
function seriesLinkOf(item: MediaItem, t: Translate): string {
  const series = item.SeriesName ?? "";
  const { ParentIndexNumber: season, IndexNumber: episode } = item;
  if (episode === undefined || episode === null) return series;
  return season ? t("tvDetail:episodeOf", { series, season, episode }) : t("tvDetail:specialOf", { series, episode });
}

export function headerModelOf(input: FactsInput): DetailHeaderModel {
  const { item, t } = input;
  return {
    kind: item.Type === "Series" ? "series" : item.Type === "Episode" ? "episode" : "movie",
    title: item.Name ?? "",
    seriesLink: item.Type === "Episode" ? seriesLinkOf(item, t) : undefined,
    meta: factsOf(input),
    synopsis: plainText(item.Overview),
  };
}

/**
 * Le bouton de lecture : « Reprendre à 3:18 », « Lecture » ; pour une série,
 * l'épisode résolu par `useSeriesWatchState` — « Reprendre l’épisode 3 »,
 * « Lire l’épisode 4 » — et rien pour une série terminée. `watch` absent :
 * l'état se résout encore, « Lecture » attend. Une série jamais commencée dit
 * « Lecture » : son premier épisode va de soi.
 */
export function playLabelOf(item: MediaItem, watch: NextEpisodeResult | undefined, t: Translate): string | null {
  if (item.Type === "Series") {
    if (!watch || watch.type === "start") return t("tvDetail:play");
    if (watch.type === "completed") return null;
    const episode = watch.episode.IndexNumber;
    if (episode === undefined || episode === null) return t("tvDetail:play");
    return t(watch.type === "continue" ? "tvDetail:resumeEpisode" : "tvDetail:playEpisode", { episode });
  }
  const ticks = item.UserData?.PlaybackPositionTicks ?? 0;
  return progressOf(item) !== undefined && ticks > 0 ? t("tvDetail:resumeAt", { time: tvClock(ticks) }) : t("tvDetail:play");
}
