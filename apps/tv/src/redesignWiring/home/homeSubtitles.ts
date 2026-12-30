import type { TFunction } from "i18next";
import { latestAdditionsCaption, latestAdditionsLine, type MediaItem } from "@tentacle-tv/shared";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { episodeLabel } from "../hero/heroModel";

/**
 * Les légendes des cartes de l'accueil — ce qu'on lit sous une vignette (« Déjà
 * vu », « Prochains épisodes »), et le repère d'une affiche.
 */

export const yearOf = (item: MediaItem): string | undefined => (item.ProductionYear ? String(item.ProductionYear) : undefined);

/** Un épisode se repère par son code (et son nom), un film ou une série par son année. */
export function itemSubtitle(item: MediaItem, withEpisodeName = false, language = "fr"): string | undefined {
  return item.Type === "Episode" ? episodeLabel(item, withEpisodeName, language) : yearOf(item);
}

const DAY = 24 * 60 * 60 * 1000;
const midnight = (at: Date): number => new Date(at.getFullYear(), at.getMonth(), at.getDate()).getTime();

/** « Vu hier », « Vu dimanche », « Vu le 12 octobre » ; l'année à défaut de date. */
function seenLine(item: MediaItem, t: TFunction, language: string, now: Date): string | undefined {
  const at = item.UserData?.LastPlayedDate ? new Date(item.UserData.LastPlayedDate) : null;
  if (!at || Number.isNaN(at.getTime())) return yearOf(item);
  const days = Math.round((midnight(now) - midnight(at)) / DAY);
  if (days <= 0) return t("cards:seenToday");
  if (days === 1) return t("cards:seenYesterday");
  if (days < 7) return t("cards:seenDay", { day: at.toLocaleDateString(language, { weekday: "long" }) });
  return t("cards:seenDate", { date: at.toLocaleDateString(language, { day: "numeric", month: "long" }) });
}

/** La ligne sous une vignette d'épisode : « Caminandes, S1 · É2 » (son titre est au-dessus). */
export function episodeOfSeries(item: MediaItem, language: string): string {
  return [item.SeriesName, episodeLabel(item, false, language)].filter(Boolean).join(", ");
}

/** « Déjà vu » : un épisode dit sa série, un film quand on l'a vu. */
export function watchedSubtitle(item: MediaItem, t: TFunction, language: string, now = new Date()): string | undefined {
  return item.Type === "Episode" ? episodeOfSeries(item, language) : seenLine(item, t, language, now);
}

/** Une vignette d'épisode porte le nom de l'ÉPISODE ; sa série est dans la ligne du dessous. */
export function titledByEpisode(item: MediaItem, card: CardModel): CardModel {
  return item.Type === "Episode" && item.Name ? { ...card, title: item.Name } : card;
}

/**
 * Derniers ajouts : ce qu'une carte regroupée apporte de neuf (« 3 nouveaux
 * épisodes », « Nouvelle saison » — le modèle partagé), sinon le repère de l'item.
 */
export function latestSubtitle(item: MediaItem, t: TFunction, language: string): string | undefined {
  return latestAdditionsLine(t, item) ?? itemSubtitle(item, true, language);
}

/** Une carte regroupée garde sa ligne entière, sur deux lignes s'il le faut. */
export function latestCardLines(item: MediaItem, card: CardModel): CardModel {
  return latestAdditionsCaption(item) ? { ...card, subtitleLines: 2 } : card;
}
