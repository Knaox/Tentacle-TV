import type { TFunction } from "i18next";
import { formatDuration, latestAdditionsCaption, latestAdditionsLine, type MediaItem } from "@tentacle-tv/shared";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { episodeLabel } from "../hero/heroModel";

/**
 * Les légendes des cartes de l'accueil — ce qu'on lit sous la vignette, rangée
 * par rangée : où l'on en est d'une reprise, quel épisode suit, ce qu'apporte
 * un lot de nouveautés.
 */

const TICKS_PER_MINUTE = 60 * 10_000_000;

export const yearOf = (item: MediaItem): string | undefined => (item.ProductionYear ? String(item.ProductionYear) : undefined);

/** Ce qu'il reste d'une reprise, en minutes ; rien s'il n'y a rien à reprendre. */
function remainingMinutes(item: MediaItem): number | undefined {
  const pct = item.UserData?.PlayedPercentage ?? 0;
  if (!item.RunTimeTicks || pct <= 0) return undefined;
  return Math.max(1, Math.round((item.RunTimeTicks * (1 - pct / 100)) / TICKS_PER_MINUTE));
}

/** « 18 min restantes », ou rien s'il n'y a rien à reprendre. */
export function remainingLabel(item: MediaItem, t: TFunction): string | undefined {
  const minutes = remainingMinutes(item);
  return minutes === undefined ? undefined : t("media:detailRemainingMinutes", { count: minutes });
}

/** Le même reste, en heures au-delà d'une heure (« Reste 2 h 07 min ») : la ligne d'infos de la scène. */
export function remainingLong(item: MediaItem, t: TFunction): string | undefined {
  const minutes = remainingMinutes(item);
  if (minutes === undefined || minutes < 60) return remainingLabel(item, t);
  return t("watchlist:remainingHours", { hours: Math.floor(minutes / 60), minutes: String(minutes % 60).padStart(2, "0") });
}

/** Le même reste, seul (« 1h 42min ») : sous une vignette de la bande, à côté du titre. */
export function remainingTime(item: MediaItem): string | undefined {
  const minutes = remainingMinutes(item);
  return minutes === undefined ? undefined : formatDuration(minutes * TICKS_PER_MINUTE) ?? undefined;
}

/** Reprendre : « S2 · É3 — 18 min restantes », « 2019 — 42 min restantes ». */
export function resumeSubtitle(item: MediaItem, t: TFunction): string {
  const where = item.Type === "Episode" ? episodeLabel(item, false) : yearOf(item);
  return [where, remainingLabel(item, t)].filter(Boolean).join(" — ");
}

/** Un épisode se repère par son code (et son nom), un film ou une série par son année. */
export function itemSubtitle(item: MediaItem, withEpisodeName = false): string | undefined {
  return item.Type === "Episode" ? episodeLabel(item, withEpisodeName) : yearOf(item);
}

/** Prochains épisodes, Déjà vu : « S2 · E5 — Le Prince de Winterfell » — sous
 *  le nom de la série, l'épisode de la vignette, comme « Reprendre » dit ce
 *  qu'il reste ; un film, son année. */
export function episodeRowSubtitle(item: MediaItem): string | undefined {
  if (item.Type !== "Episode") return yearOf(item);
  return [episodeLabel(item, false), item.Name].filter(Boolean).join(" — ");
}

/**
 * Derniers ajouts : ce qu'une carte regroupée apporte de neuf (« 3 nouveaux
 * épisodes », « Nouvelle saison » — le modèle partagé), sinon le repère de l'item.
 */
export function latestSubtitle(item: MediaItem, t: TFunction): string | undefined {
  return latestAdditionsLine(t, item) ?? itemSubtitle(item, true);
}

/**
 * Une carte regroupée garde sa ligne entière, sur deux lignes s'il le faut :
 * « Nouvelle saison · » / « 8 épisodes » tient mal dans une affiche de 240.
 */
export function latestCardLines(item: MediaItem, card: CardModel): CardModel {
  return latestAdditionsCaption(item) ? { ...card, subtitleLines: 2 } : card;
}
