/**
 * Parité de la part PURE du diagnostic d'un échec de lecture avec le cœur
 * Rust (`core/crates/tentacle-core/src/playback/recovery/playback_diagnosis.rs`) :
 * le signalement mis en faits, le droit de convertir, la version suivante, le
 * palier inférieur, le défaut du lecteur — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { hlsFailure, mediaElementFailure, mpvFailure } from "./engineErrors";
import {
  collectPlaybackFailure, isPlayerFault, lowerQualityTier, nextVersionId, transcodeAllowedOf, type PlaybackFailure,
} from "./playbackDiagnosis";
import type { ProblemCause } from "./problemTypes";

interface Input {
  report: PlaybackFailure;
  storedUser: string | null;
  /** Absentes : `undefined` pour la règle. */
  sources?: Array<{ Id?: string }>;
  currentId?: string;
  presets: Array<{ key: string; bitrate: number | null }>;
  currentKey: string;
  cause: string;
}

/** Un signalement de chaque sorte : moteurs, requêtes (l'erreur telle qu'elle se sérialise), constats, refus. */
const REPORTS: PlaybackFailure[] = [
  { from: "engine", failure: hlsFailure({ type: "networkError", details: "manifestLoadError", response: { code: 404 } }) },
  { from: "engine", failure: hlsFailure({ type: "networkError", details: "fragLoadError" }) },
  { from: "engine", failure: mediaElementFailure(3, "PIPELINE_ERROR_DECODE") },
  { from: "engine", failure: mediaElementFailure(4, "MEDIA_ELEMENT_ERROR: Format error") },
  { from: "engine", failure: mediaElementFailure(undefined) },
  { from: "engine", failure: mpvFailure("loading failed") },
  { from: "engine", failure: mpvFailure("HTTP error 503 Service Unavailable") },
  { from: "engine", failure: mpvFailure("unrecognized file format") },
  { from: "engine", failure: { engine: "ExoPlayer" } },
  { from: "engine", failure: { engine: "AVPlayer", status: 0, kind: "timeout", code: "-1001", message: "" } },
  { from: "request", error: { status: 404, message: "Media server API error 404", name: "JellyfinError" }, target: "relayed", request: "GET /Items/1" },
  { from: "request", error: { status: 0, message: "Failed to fetch", name: "TypeError" }, target: "tentacle" },
  { from: "request", error: { status: -1, message: 5, name: null }, target: "jellyfin", request: "" },
  { from: "request", error: { status: "500", message: "statut en texte" }, target: "health" },
  { from: "request", error: { status: 502.5 }, target: "extension", request: "GET /api/plugins/x" },
  { from: "request", error: "délai dépassé", target: "stream" },
  { from: "request", error: "", target: "stream" },
  { from: "request", error: null, target: "jellyfin" },
  { from: "request", error: 503, target: "jellyfin" },
  { from: "request", error: ["TypeError", { status: 500 }], target: "tentacle" },
  { from: "request", error: {}, target: "relayed" },
  { from: "request", target: "relayed" } as PlaybackFailure,
  { from: "marker", marker: "startTimeout" },
  { from: "marker", marker: "seekTimeout" },
  { from: "marker", marker: "engineFailed", jellyfinErrorCode: "" },
  { from: "marker", marker: "subtitleBurn" },
  { from: "marker", marker: "bandwidth" },
  { from: "marker", marker: "noMediaSource", jellyfinErrorCode: "NoCompatibleStream" },
  { from: "marker", marker: "noMediaSource", jellyfinErrorCode: "RateLimitExceeded" },
  { from: "refusal", refusal: "playback_not_allowed" },
  { from: "refusal", refusal: "conversion_not_allowed" },
  { from: "missingFile" },
];

/** Le profil gardé : absent, vide, illisible, d'une autre forme, et ce qu'il dit du droit de convertir. */
const policy = (value: unknown) => JSON.stringify({ Id: "u1", Name: "Ada", Policy: { EnableVideoPlaybackTranscoding: value, IsAdministrator: false } });
const STORED_USERS: Array<string | null> = [
  null, "", "pas du JSON", "null", "5", "\"texte\"", "[]", "{}", policy(true), policy(false), policy("true"), policy(1), policy(null),
  "{\"Policy\":null}", "{\"Policy\":\"non\"}", "{\"Policy\":[true]}", "{\"policy\":{\"EnableVideoPlaybackTranscoding\":true}}", ` ${policy(true)}\n`,
];

/** Les versions d'un titre : aucune, une seule, plusieurs, sans identifiant, en double. */
const SOURCES: Array<Array<{ Id?: string }> | undefined> = [
  undefined, [], [{ Id: "a" }], [{ Id: "a" }, { Id: "b" }], [{ Id: "a" }, { Id: "b" }, { Id: "c" }], [{ Id: "a" }, {}, { Id: "" }, { Id: "b" }],
  [{}, { Id: "" }], [{ Id: "a" }, { Id: "a" }, { Id: "b" }], [{ Id: "A" }, { Id: "a" }],
];
const CURRENT_IDS: Array<string | undefined> = [undefined, "", "a", "b", "c", "inconnu", "A"];

const PRESETS: Input["presets"][] = [
  [{ key: "original", bitrate: null }, { key: "quality1080p", bitrate: 8e6 }, { key: "quality720p", bitrate: 4e6 }],
  [{ key: "original", bitrate: null }, { key: "auto", bitrate: null }, { key: "quality540p", bitrate: 0 }],
  [{ key: "original", bitrate: null }],
  [],
  [{ key: "quality1080p", bitrate: 8e6 }, { key: "original", bitrate: null }, { key: "quality1080p", bitrate: 2e6 }],
];
const KEYS = ["original", "quality1080p", "quality720p", "auto", "quality540p", "inconnu", ""];

const CAUSES: Array<ProblemCause | string> = [
  "decodeFailed", "engineFailed", "unknown", "startTimeout", "seekTimeout", "serverUnreachable", "sessionExpired", "fileMissing", "transcodeFailed",
  "connectionLost", "bandwidthTooLow", "offlineFileMissing", "DecodeFailed", "", "decodeFailed ",
];

// Deux tours : les signalements, les profils et les causes se décalent face aux versions et aux paliers.
const COUNT = 2 * Math.max(REPORTS.length, STORED_USERS.length, SOURCES.length * CURRENT_IDS.length, PRESETS.length * KEYS.length, CAUSES.length);
const INPUTS: ParityInput<Input>[] = [];
for (let i = 0; i < COUNT; i++) {
  const input: Input = {
    report: REPORTS[i % REPORTS.length],
    storedUser: STORED_USERS[i % STORED_USERS.length],
    // Chaque liste de versions face à chaque version courante ; de même les paliers et leur clé.
    presets: PRESETS[i % PRESETS.length],
    currentKey: KEYS[Math.floor(i / PRESETS.length) % KEYS.length],
    cause: CAUSES[i % CAUSES.length],
  };
  const sources = SOURCES[i % SOURCES.length];
  const currentId = CURRENT_IDS[Math.floor(i / SOURCES.length) % CURRENT_IDS.length];
  if (sources !== undefined) input.sources = sources;
  if (currentId !== undefined) input.currentId = currentId;
  INPUTS.push({
    name: `échec ${i} · ${input.report.from} · versions ${JSON.stringify(sources ?? null)} depuis ${JSON.stringify(currentId ?? null)} · palier ${input.currentKey} · cause ${input.cause}`,
    input,
  });
}

describe("diagnostic d'un échec de lecture (part pure) — parité", () => {
  parityCases("playback/recovery.playbackDiagnosis.cases.json", INPUTS, (input) => ({
    collected: collectPlaybackFailure(input.report),
    // `undefined` (le profil ne le dit pas) : mis à plat en `null`.
    transcodeAllowed: transcodeAllowedOf(input.storedUser) ?? null,
    nextVersion: nextVersionId(input.sources, input.currentId),
    lowerTier: lowerQualityTier(input.presets, input.currentKey),
    playerFault: isPlayerFault(input.cause as ProblemCause),
  }));
});
