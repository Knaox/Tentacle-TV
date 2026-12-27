import { useTranslation } from "react-i18next";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";

/** La ligne sous le titre : « 1960, Alfred Hitchcock », « Saison 1, épisode 3, Llamigos ». `kept` : lu sur l'appareil, elle le dit. */
export function useByline(item: PlaybackWatchItem | null, kept = false): string | null {
  const { t } = useTranslation("player");
  if (!item) return null;
  const { year, director, season, episode, episodeName } = item.byline;
  const place = episode === null ? null
    : season === 0 ? t("mobile.specialEpisode", { episode })
    : season !== null ? t("chrome.episodeLine", { season, episode }) : t("episodeNumber", { number: episode });
  const parts = item.isEpisode ? [place, episodeName] : [year, director];
  const said = parts.filter((part) => part !== null && part !== "").join(", ") || item.episodeLine;
  return [said, kept ? t("localPlayback") : null].filter(Boolean).join(" · ") || null;
}
