import type { MediaItem } from "@tentacle-tv/shared";
import { tvClock, tvTimeLeft } from "@tentacle-tv/tv-core";
import type { EpisodeModel, SeasonTabModel } from "../../redesign/screens/detail/detailTypes";
import { plainText, progressOf, type Translate } from "./detailModels";

/** Les saisons et les épisodes d'une fiche, dans les mots de l'artefact « Mue TV ». Pur. */

export function seasonTabOf(season: MediaItem): SeasonTabModel {
  return { id: season.Id, label: season.Name ?? "", episodeCount: season.RecursiveItemCount ?? season.ChildCount ?? undefined };
}

/** « Vu · 1:30 », « Encore 1 min · 2:30 », « 2:30 ». */
function metaOf(episode: MediaItem, t: Translate): string | undefined {
  const left = tvTimeLeft(episode.RunTimeTicks, episode.UserData?.PlayedPercentage);
  const state = episode.UserData?.Played ? t("tvDetail:watched") : left ? t("tvDetail:timeLeft", { time: left }) : null;
  const length = episode.RunTimeTicks ? tvClock(episode.RunTimeTicks) : null;
  return [state, length].filter(Boolean).join(" · ") || undefined;
}

export function episodeModelOf(episode: MediaItem, imageUri: string | undefined, t: Translate): EpisodeModel {
  return {
    id: episode.Id,
    number: episode.IndexNumber ?? undefined,
    title: episode.Name ?? "",
    imageUri,
    meta: metaOf(episode, t),
    overview: plainText(episode.Overview),
    progress: progressOf(episode),
    watched: episode.UserData?.Played === true,
  };
}
