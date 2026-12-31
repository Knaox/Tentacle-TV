/**
 * Les mots des pages du hors ligne : le moteur dit QUELLE phrase, et ce qui s'y écrit (`OfflinePhrase`) ; ici, elle prend
 * son texte dans la langue de l'app. Aucune règle : ni état, ni seuil, ni choix de phrase.
 */
import type { OfflineKeptLine } from "@tentacle-tv/core/generated/OfflineKeptLine";
import type { OfflinePhrase } from "@tentacle-tv/core/generated/OfflinePhrase";
import type { OfflinePhraseValue } from "@tentacle-tv/core/generated/OfflinePhraseValue";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";

/** `t` de l'espace `offline`, avec `downloads` à côté. */
export type Say = (key: string, params?: Record<string, unknown>) => string;

/** Un nombre le reste : `count` choisit le pluriel. */
const valueOf = (value: OfflinePhraseValue, t: Say): string | number => (typeof value === "object" ? phraseText(value, t) : value);

export function phraseText(phrase: OfflinePhrase, t: Say): string {
  return t(phrase.key, Object.fromEntries(Object.entries(phrase.params).map(([name, value]) => [name, valueOf(value!, t)])));
}

/** Une ligne, morceau par morceau : « Qualité d'origine, 4,8 Go, Vu ». */
export const lineText = (parts: readonly OfflinePhraseValue[], t: Say): string => parts.map((part) => valueOf(part, t)).join(", ");

/** Le nom d'un épisode dans sa série. */
export const EPISODE = "offline:lineEpisode";

/** « S2 É5, titre », la série devant hors d'elle ; un film, son titre. */
export function nameText(line: OfflineKeptLine, t: Say): string {
  return line.key === null ? line.title : t(line.key, { series: line.series, season: line.season, episode: line.episode, title: line.title });
}

/** La ligne sous un titre en route : « En cours, 64 %. Encore 6 min » ; les secondes avant une relance battent ici. */
export function queueNote(row: OfflineQueueRow, retrySeconds: number | null, t: Say): string {
  const parts = row.note.map((phrase) => phraseText(phrase, t));
  if (retrySeconds !== null) parts.push(retrySeconds > 0 ? t("offline:retryIn", { seconds: retrySeconds }) : t("offline:retryNow"));
  return parts.join(". ");
}
