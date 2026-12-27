/** Les mots des pages du hors ligne, d'après ce que le moteur dit : des états et des nombres deviennent des phrases. */
import type { OfflineKeptLine } from "@tentacle-tv/core/generated/OfflineKeptLine";
import type { OfflineQueueHead } from "@tentacle-tv/core/generated/OfflineQueueHead";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import type { OfflineRowState } from "@tentacle-tv/core/generated/OfflineRowState";

/** `t` de l'espace `offline`, avec `downloads` à côté. */
export type Say = (key: string, params?: Record<string, unknown>) => string;

/** « 9 min », « 1 h 05 ». */
export function timeText(minutes: number, t: Say): string {
  if (minutes < 1) return t("offline:timeSoon");
  if (minutes < 60) return t("offline:timeMinutes", { minutes });
  return t("offline:timeHours", { hours: Math.floor(minutes / 60), minutes: String(minutes % 60).padStart(2, "0") });
}

/** Le nom d'un épisode dans sa série, pour le moteur. */
export const EPISODE = "downloads:episodeLine";
/** Le moteur nomme les phrases du bureau ; ici, celles du mobile. */
const LINES: Record<string, string> = { [EPISODE]: "offline:lineEpisode", "downloads:episodeLineSeries": "offline:lineEpisodeSeries" };

/** « S2 É5, titre », la série devant hors d'elle ; un film, son titre. */
export function nameText(line: OfflineKeptLine, t: Say): string {
  return line.key === null ? line.title : t(LINES[line.key] ?? line.key, { series: line.series, season: line.season, episode: line.episode, title: line.title });
}

/** Les codes d'échec du moteur, stables ; un code inconnu ne se montre jamais tel quel. */
const FAILURES: Record<string, string> = {
  "disk-full": "downloads:errorDiskFull",
  unavailable: "downloads:errorUnavailable",
  integrity: "downloads:errorIntegrity",
  missing: "downloads:errorMissing",
  io: "downloads:errorIo",
  audio: "downloads:errorAudio",
  finalize: "offline:errorFinalize",
};
export const failureText = (code: string | null, t: Say): string => t((code !== null && FAILURES[code]) || "downloads:errorUnexpected");

const STATES: Record<Exclude<OfflineRowState, "running" | "failed">, string> = {
  preparing: "offline:statusPreparing",
  finalizing: "offline:statusFinalizing",
  queued: "offline:rowQueued",
  waitsForWifi: "offline:stateWaitingWifi",
  waitsForNetwork: "offline:stateWaitingNetwork",
  paused: "offline:rowPaused",
};

/** L'état d'un titre en route, en quelques mots. */
export function stateText(row: Pick<OfflineQueueRow, "state" | "percent" | "errorCode">, t: Say): string {
  if (row.state === "failed") return failureText(row.errorCode, t);
  if (row.state !== "running") return t(STATES[row.state]);
  return row.percent === null ? t("offline:rowRunningUnknown") : t("offline:rowRunning", { percent: row.percent });
}

/** La ligne sous un titre en route : « En cours, 64 %. Encore 6 min ». */
export function queueNote(row: OfflineQueueRow, retrySeconds: number | null, t: Say): string {
  const parts = [stateText(row, t)];
  if (row.series) parts.unshift(t("offline:rowLanded", { landed: row.landed, count: row.count }));
  if (row.state === "running" && row.minutesLeft !== null) parts.push(t("offline:rowLeft", { time: timeText(row.minutesLeft, t) }));
  if (retrySeconds !== null) parts.push(retrySeconds > 0 ? t("offline:retryIn", { seconds: retrySeconds }) : t("offline:retryNow"));
  return parts.join(". ");
}

/** À droite du grand nombre : ce que la file fait, ou ce qu'elle attend. */
export function moodText(head: OfflineQueueHead, t: Say): string {
  if (head.waits === "wifi") return t("offline:queueWaitingWifi");
  if (head.waits === "network") return t("offline:queueWaitingNetwork");
  switch (head.mood) {
    case "running": return head.minutesLeft === null ? t("offline:queueEstimating") : t("offline:queueLeft", { time: timeText(head.minutesLeft, t) });
    case "preparing": return t("offline:queuePreparing");
    case "waiting": return t("offline:queueWaiting");
    case "cut": return t("offline:queueWaitingNetwork");
    case "noRoom": return t("offline:queueNoRoom");
    case "paused": return t("offline:queuePaused");
    case "failed": return t("offline:queueFailed", { count: head.failed });
  }
}

/** « Qualité d'origine », « Allégé 720p ». `pmax` : l'ancienne qualité d'origine en MP4, encore sur des appareils. */
export function versionText(variant: string | null, preset: string | null, t: Say): string | null {
  if (variant === null) return t("offline:versionMixed");
  if (preset === "pmax") return t("offline:variantRemux");
  return variant === "original" || preset === null ? t("offline:sheetOriginal") : t("offline:versionLight", { height: preset.replace(/^p/, "") });
}

/** La ligne sous un titre prêt : « Qualité d'origine, 4,8 Go », « 2 épisodes, 1,9 Go ». */
export function readyNote(row: OfflineReadyRow, t: Say): string {
  const what = row.seriesKey === null ? versionText(row.variant, row.preset, t) : t("offline:rowEpisodes", { count: row.episodes });
  return [what, row.sizeText, row.watched ? t("offline:watched") : null].filter(Boolean).join(", ");
}
