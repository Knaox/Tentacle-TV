/** Les mots d'un titre : ce que dit son bouton de lecture, sa durée, sa ligne de précisions. Les faits viennent du moteur. */
import type { TFunction } from "i18next";
import type { TitlePlay } from "@tentacle-tv/core/generated/TitlePlay";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";

type Words = TFunction<"titleMobile">;

/** « 48 min », « 2 h », « 1 h 05 ». */
export function lengthText(total: number, t: Words): string {
  const hours = Math.floor(total / 60);
  const minutes = Math.round(total % 60);
  if (hours === 0) return t("minutes", { count: minutes });
  return minutes === 0 ? t("hours", { hours }) : t("hoursMinutes", { hours, minutes: String(minutes).padStart(2, "0") });
}

/** « Reprendre à 3:18 », « Reprendre l'épisode 3 », « Lire S2 É1 » : la saison ne se dit que s'il y en a plusieurs. */
export function playLabel(play: TitlePlay, seasonCount: number | null, t: Words): string {
  if (play.verb === "rewatch") return t("rewatch");
  const resume = play.verb === "resume";
  if (play.episodeNumber !== null) {
    const many = (seasonCount ?? 1) > 1 && play.seasonNumber !== null;
    const where = { season: play.seasonNumber ?? 1, episode: play.episodeNumber };
    if (many) return resume ? t("resumeSeason", where) : t("playSeason", where);
    return resume ? t("resumeEpisode", where) : t("playEpisode", where);
  }
  return resume && play.at ? t("resumeAt", { time: play.at }) : t("play");
}

/** La ligne sous le nom, dans la feuille : « 2012, 12 min, Science-fiction », ou l'épisode dans sa série. */
export function sheetNote(view: TitleSheetView, t: Words): string {
  if (view.kind === "Episode" && view.seriesName && view.episodeNumber !== null) {
    return t("episodeOf", { series: view.seriesName, season: view.seasonNumber ?? 1, episode: view.episodeNumber });
  }
  const length = view.seasonCount ? t("seasons", { count: view.seasonCount }) : view.kind !== "Series" && view.runtimeMinutes ? lengthText(view.runtimeMinutes, t) : null;
  return [view.year ? String(view.year) : null, length, view.genres[0]].filter(Boolean).join(", ");
}

/** « 7,6 » : la note du public, comme la langue de l'app l'écrit. */
export const ratingText = (rating: number, language: string): string => rating.toFixed(1).replace(".", language.startsWith("fr") ? "," : ".");
