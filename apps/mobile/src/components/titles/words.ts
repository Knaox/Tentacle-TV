/**
 * LES MOTS d'un titre, pour l'accueil et « Pour vous » : le moteur dit quoi (`SceneTitle`, `CardModel`, `RecoPhrase`),
 * ceci l'écrit dans la langue de l'app. Aucune règle : ni calcul, ni choix.
 */
import type { TFunction } from "i18next";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import type { DiscoveryReasonText } from "@tentacle-tv/core/generated/DiscoveryReasonText";
import type { RecoPhrase } from "@tentacle-tv/core/generated/RecoPhrase";
import type { SceneEpisode } from "@tentacle-tv/core/generated/SceneEpisode";
import type { SceneTimeLeft } from "@tentacle-tv/core/generated/SceneTimeLeft";

/** « 7,6 » en français, « 7.6 » en anglais. */
export function noteText(note: number | null | undefined, language: string): string | undefined {
  if (!note || note <= 0) return undefined;
  const text = note.toFixed(1);
  return language.startsWith("fr") ? text.replace(".", ",") : text;
}

const two = (value: number) => String(value).padStart(2, "0");

/** « 1 h 40 », « 45 min ». */
export function durationText(t: TFunction, minutes: number): string {
  const hours = Math.floor(minutes / 60);
  return hours === 0 ? t("mueDiscover:minutes", { count: minutes }) : t("mueDiscover:hours", { hours, minutes: two(minutes % 60) });
}

/** « Reste 5 min ». */
export function leftText(t: TFunction, left: SceneTimeLeft | null): string | undefined {
  return left ? t("homeMobile:left", { time: durationText(t, left.hours * 60 + left.minutes) }) : undefined;
}

/** « Saison 1, épisode 3 · Llamigos ». */
export function episodeText(t: TFunction, episode: SceneEpisode | null): string | undefined {
  if (!episode) return undefined;
  const { season, episode: number, name } = episode;
  const place = number === null ? null : season === null ? t("mue:scene.special", { episode: number }) : t("mue:scene.episode", { season, episode: number });
  return [place, name].filter(Boolean).join(" · ") || undefined;
}

/** Sous un épisode : « Caminandes, saison 1, épisode 3 ». */
export function episodeOfText(t: TFunction, card: CardModel): string | undefined {
  const { SeriesName: series, ParentIndexNumber: season, IndexNumber: episode } = card.item;
  if (!series) return undefined;
  if (episode === undefined || season === undefined) return series;
  return season === 0 ? t("homeMobile:specialOf", { series, episode }) : t("homeMobile:episodeOf", { series, season, episode });
}

/** Sous une affiche : ce qu'une carte regroupée apporte (« 3 nouveaux épisodes »), l'épisode, sinon l'année. */
export function captionText(t: TFunction, card: CardModel): string | undefined {
  if (card.latestCaption?.length) {
    return card.latestCaption.map((part) => t(part.key, part.count == null ? undefined : { count: Number(part.count) })).join(" · ");
  }
  const { Type: type, SeriesName: series, Name: name, ProductionYear: year } = card.item;
  if (type === "Episode" && series) return [card.episodeCode, name].filter(Boolean).join(" · ");
  return year ? String(year) : undefined;
}

/** Le nom d'une affiche : la série d'un épisode. */
export const posterName = ({ item }: CardModel): string => (item.Type === "Episode" && item.SeriesName ? item.SeriesName : item.Name);

/** Une phrase du moteur, de l'intérieur vers l'extérieur ; une clé absente prend son repli (le nom d'un genre). */
export function phraseText(t: TFunction, phrase: RecoPhrase): string {
  const params = Object.fromEntries(phrase.params.map(({ name, value }) => {
    switch (value.kind) {
      case "text": return [name, value.value];
      case "phrase": return [name, phraseText(t, value.value)];
      case "region": return [name, namesOf("region", value.value)];
      case "language": return [name, namesOf("language", value.value)];
    }
  }));
  return t(`reco:${phrase.key}`, { ...params, defaultValue: phrase.fallback ?? "" });
}

/** Le pays ou la langue dans les mots de l'app ; sans ce service, son code. */
function namesOf(type: "region" | "language", code: string): string {
  try {
    return new Intl.DisplayNames(undefined, { type }).of(code) ?? code.toUpperCase();
  } catch {
    return code.toUpperCase();
  }
}

/** Pourquoi ce titre : la raison structurée d'abord, sinon l'historique. À élider ensuite (`usePhrases`). */
export function whyText(t: TFunction, why: RecoPhrase | null, reason: DiscoveryReasonText | null): string | undefined {
  if (why) return phraseText(t, why) || undefined;
  if (!reason) return undefined;
  if (!reason.paramName) return t(`reco:${reason.key}`);
  const value = reason.paramKey ? t(`reco:${reason.paramKey}`, { defaultValue: reason.paramValue ?? "" }) : reason.paramValue;
  return t(`reco:${reason.key}`, { [reason.paramName]: value ?? "" });
}

/** « 94 % pour vous ». */
export const matchText = (t: TFunction, percent: number | null): string | undefined =>
  (percent === null ? undefined : t("reco:spotlightMatch", { match: percent }));
