import type { TFunction } from "i18next";
import { latestAdditionsLine, type MediaItem } from "@tentacle-tv/shared";
import { tvEpisodeCode, tvRuntime, tvTimeLeft } from "@tentacle-tv/tv-core";

/**
 * Les mots d'une carte (artefact « Mue TV », `.flap`) : « 1958 · 2 h 08 ·
 * Thriller », et ce qu'il reste d'un titre commencé. Écrits d'après ce que la
 * liste sait déjà : rien ne se demande au serveur pour eux.
 */
const DOT = " · ";

/** Combien d'épisodes, à défaut combien de saisons ; une carte regroupée des derniers ajouts dit ce qu'elle apporte. */
function seriesSize(item: MediaItem, t: TFunction): string | undefined {
  const added = latestAdditionsLine(t, item);
  if (added) return added;
  if (item.RecursiveItemCount) return t("cards:episodeCount", { count: item.RecursiveItemCount });
  return item.ChildCount ? t("common:seasonsCount", { count: item.ChildCount }) : undefined;
}

export function cardFactsOf(item: MediaItem, t: TFunction, language: string): string {
  const runtime = tvRuntime(item.RunTimeTicks);
  if (item.Type === "Episode") {
    return [tvEpisodeCode(item.ParentIndexNumber, item.IndexNumber, language), item.Name, runtime].filter(Boolean).join(DOT);
  }
  return [item.ProductionYear, item.Type === "Series" ? seriesSize(item, t) : runtime, item.Genres?.[0]].filter(Boolean).join(DOT);
}

/** « Encore 2 h 07 » ; rien quand il n'y a rien à reprendre. */
export function timeLeftOf(item: MediaItem, t: TFunction): string | undefined {
  const time = tvTimeLeft(item.RunTimeTicks, item.UserData?.PlayedPercentage);
  return time ? t("cards:timeLeft", { time }) : undefined;
}
