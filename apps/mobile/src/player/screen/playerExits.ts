import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";

/** Les gestes d'un échec que la séance fait elle-même. Les autres sont à l'app : revenir, se connecter, aller au hors ligne. */
const SESSION_ACTIONS: ReadonlySet<ProblemActionKey> = new Set(["retry", "lowerQuality", "withoutSubtitles", "otherVersion"]);

export function isSessionAction(key: ProblemActionKey): boolean {
  return SESSION_ACTIONS.has(key);
}

/** Le moteur n'a pas démarré, ou n'a pas pu ouvrir de séance : personne pour diagnostiquer, l'app le dit elle-même. */
export const NO_ENGINE: ProblemModel = {
  cause: "unknown", context: "playbackStart", icon: "alert",
  titleKey: "errors:titlePlaybackStart", reasonKey: "player:streamStartFailed", hintKey: null, values: {},
  actions: [{ key: "retry", labelKey: "errors:actionRetry" }, { key: "back", labelKey: "errors:actionBackToDetails" }],
  details: [], transient: true, code: "playbackStart/noEngine", severity: "error", presentation: "screen",
};

/** Le fichier gardé n'est plus sur l'appareil. */
export const FILE_GONE: ProblemModel = {
  cause: "offlineFileMissing", context: "offlinePlayback", icon: "file",
  titleKey: "errors:titleOfflinePlayback", reasonKey: "errors:reasonOfflineFileMissing", hintKey: null, values: {},
  actions: [{ key: "retry", labelKey: "errors:actionRetry" }, { key: "back", labelKey: "errors:actionBackToDetails" }],
  details: [], transient: false, code: "offlinePlayback/offlineFileMissing", severity: "error", presentation: "screen",
};
