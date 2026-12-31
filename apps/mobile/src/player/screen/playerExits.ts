import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";

/** Le moteur n'a pas démarré, ou n'a pas pu ouvrir de séance : personne pour diagnostiquer, l'app le dit elle-même. */
export const NO_ENGINE: ProblemModel = {
  cause: "unknown", context: "playbackStart", icon: "alert",
  titleKey: "errors:titlePlaybackStart", reasonKey: "player:streamStartFailed", hintKey: null, values: {},
  actions: [{ key: "retry", labelKey: "errors:actionRetry" }, { key: "back", labelKey: "errors:actionBackToDetails" }],
  details: [], transient: true, code: "playbackStart/noEngine", severity: "error", presentation: "screen",
};
