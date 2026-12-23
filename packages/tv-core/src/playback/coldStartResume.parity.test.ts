/**
 * Parité de la reprise d'une série à la relance à froid avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/cold_start_resume.rs`) —
 * cas communs `core/parity/playback/tracking.coldStartResume.cases.json`.
 *
 * Les épisodes ne portent ici que les champs que le cœur lit : la réponse
 * rend l'épisode tel qu'il est entré.
 */
import { describe } from "vitest";
import type { MediaItem, NextEpisodeResult } from "@tentacle-tv/shared";
import { seriesResumeAfterStop } from "./coldStartResume";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  server: NextEpisodeResult;
  stop: { episode: MediaItem; positionTicks: number; stoppedAt: number };
}

const TICKS = 10_000_000;
const STOPPED_AT = Date.parse("2026-10-01T20:00:00Z");

/** Un épisode réduit aux champs lus ; rien d'absent n'est écrit. */
function episode(id: string | undefined, userData?: { position?: number; playedAt?: string; played?: boolean }): MediaItem {
  const item: Record<string, unknown> = { Type: "Episode", SeriesId: "serie", SeasonId: "s1", RunTimeTicks: 2_400 * TICKS };
  if (id !== undefined) item.Id = id;
  if (userData) {
    const data: Record<string, unknown> = {};
    if (userData.position !== undefined) data.PlaybackPositionTicks = userData.position;
    if (userData.played !== undefined) data.Played = userData.played;
    if (userData.playedAt !== undefined) data.LastPlayedDate = userData.playedAt;
    item.UserData = data;
  }
  return item as unknown as MediaItem;
}

const OURS = episode("e5", { position: 600 * TICKS, playedAt: "2026-10-01T19:40:00Z" });
const STOPS: Array<[string, Input["stop"]]> = [
  ["notre arrêt à 10 min", { episode: OURS, positionTicks: 600 * TICKS, stoppedAt: STOPPED_AT }],
  ["notre arrêt, épisode sans identifiant", { episode: episode(undefined, { position: 5 }), positionTicks: 5, stoppedAt: STOPPED_AT }],
  ["notre arrêt à l'instant zéro", { episode: OURS, positionTicks: 600 * TICKS, stoppedAt: 0 }],
];
const DATES: Array<string | undefined> = [
  undefined, "", "pas une date", "2026-09-20T21:00:00Z", "2026-10-01T19:59:57.999Z", "2026-10-01T19:59:58.000Z",
  "2026-10-01T19:59:58.0000000Z", "2026-10-01T20:00:00Z", "2026-10-01T20:30:00Z", "2026-10-01T22:30:00+02:00",
  "1969-12-31T23:59:58Z", "1969-12-31T23:59:57Z", "1970-01-01T00:00:00Z",
];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const [label, stop] of STOPS) {
  INPUTS.push({ name: `${label} — le serveur montre déjà l'épisode, à l'ancienne position`, input: { server: { type: "continue", episode: episode("e5", { position: 90 * TICKS }), positionTicks: 90 * TICKS }, stop } });
  INPUTS.push({ name: `${label} — le serveur montre le même épisode, entamé après`, input: { server: { type: "continue", episode: episode("e5", { position: 90 * TICKS, playedAt: "2026-10-01T20:30:00Z" }), positionTicks: 90 * TICKS }, stop } });
  INPUTS.push({ name: `${label} — le serveur propose l'épisode suivant`, input: { server: { type: "next", episode: episode("e5") }, stop } });
  INPUTS.push({ name: `${label} — le serveur propose de commencer`, input: { server: { type: "start", episode: episode("e1") }, stop } });
  INPUTS.push({ name: `${label} — la série est dite terminée`, input: { server: { type: "completed" }, stop } });
  INPUTS.push({ name: `${label} — terminée, avec le premier épisode`, input: { server: { type: "completed", first: episode("e1") }, stop } });
  INPUTS.push({ name: `${label} — un autre épisode sans UserData`, input: { server: { type: "continue", episode: episode("e2"), positionTicks: 1 }, stop } });
  INPUTS.push({ name: `${label} — un épisode sans identifiant, entamé après`, input: { server: { type: "continue", episode: episode(undefined, { position: 1, playedAt: "2026-10-01T20:30:00Z" }), positionTicks: 1 }, stop } });
  for (const playedAt of DATES) {
    const other = episode("e6", { position: 120 * TICKS, ...(playedAt !== undefined && { playedAt }) });
    INPUTS.push({
      name: `${label} — un autre épisode entamé, daté ${JSON.stringify(playedAt)}`,
      input: { server: { type: "continue", episode: other, positionTicks: 120 * TICKS }, stop },
    });
  }
}

describe("reprise d'une série à la relance à froid — parité", () => {
  parityCases("playback/tracking.coldStartResume.cases.json", INPUTS, (input) => seriesResumeAfterStop(input.server, input.stop));
});
