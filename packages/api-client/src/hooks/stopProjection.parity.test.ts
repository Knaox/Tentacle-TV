/**
 * Parité de la projection d'arrêt avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/stop_projection.rs`, et
 * `js_date.rs` pour `Date.parse`) : les mêmes entrées, les mêmes réponses —
 * cas communs `core/parity/playback/tracking.*`.
 */
import { describe } from "vitest";
import type { UserItemData } from "@tentacle-tv/shared";
import { judgeServerUserData, projectionPatch, projectStop, stopWorthDefending, type StopProjection } from "./stopProjection";

import { parityCases } from "@tentacle-tv/core/parity";

const T = 10_000_000;

// ── projectStop, et ce qu'on en tire ─────────────────────────────────────

interface StopInput {
  positionSeconds: number;
  runtimeTicks: number | null;
  maxResumePct: number | null;
}

const RUNTIME_SECONDS: Array<number | null> = [7314, 1500, 601, 600, 599, 301, 300, 299, 240, 30, 0.0000001, 0, -5, null];
const FRACTIONS = [0, 0.000001, 0.01, 0.049999, 0.05, 0.050001, 0.1, 0.25, 0.5, 0.8, 0.849999, 0.85, 0.899999, 0.9, 0.900001, 0.95, 0.999999, 1, 1.2, -0.1];
const MAX_PCTS: Array<number | null> = [null, 90, 80, 95, 100, 0, 12.5];

const STOP_INPUTS: Array<{ name: string; input: StopInput }> = [];
for (const seconds of RUNTIME_SECONDS) {
  for (const fraction of FRACTIONS) {
    const maxResumePct = MAX_PCTS[STOP_INPUTS.length % MAX_PCTS.length];
    const positionSeconds = (seconds ?? 3600) * fraction;
    STOP_INPUTS.push({
      name: `durée ${seconds} s, arrêt à ${fraction} de la durée, seuil ${maxResumePct}`,
      input: { positionSeconds, runtimeTicks: seconds === null ? null : seconds * T, maxResumePct },
    });
  }
}
// Des positions absolues : l'arrondi au tick, le tout début, bien après la fin.
for (const positionSeconds of [0.00000004, 0.00000005, 0.00000015, 1, 300, 365.7, 1826, 1826.123456789, 6000, 6582.6, 7000, 7314, 1e9, -3]) {
  for (const maxResumePct of [null, 80, 100]) {
    STOP_INPUTS.push({
      name: `film de 2 h 01, arrêt à ${positionSeconds} s, seuil ${maxResumePct}`,
      input: { positionSeconds, runtimeTicks: 7314 * T, maxResumePct },
    });
  }
}

// ── projectionPatch et stopWorthDefending, sur des projections données ───

interface PatchInput {
  projection: StopProjection;
  runtimeTicks: number;
  maxResumePct: number | null;
}

const PATCH_INPUTS: Array<{ name: string; input: PatchInput }> = [];
for (const runtimeSeconds of [7314, 1500, 600, 599.9999999, 500, 0]) {
  for (const fraction of [0, 0.05, 0.099999, 0.1, 0.25, 0.8, 0.849999, 0.85, 0.850001, 0.9, 1]) {
    for (const played of [false, true, null]) {
      const index = PATCH_INPUTS.length;
      const maxResumePct = MAX_PCTS[index % MAX_PCTS.length];
      PATCH_INPUTS.push({
        name: `durée ${runtimeSeconds} s, reprise à ${fraction}, vu ${played}, seuil ${maxResumePct}`,
        input: {
          projection: { positionTicks: Math.round((runtimeSeconds || 3600) * fraction * T), played },
          runtimeTicks: runtimeSeconds * T,
          maxResumePct,
        },
      });
    }
  }
}

// ── judgeServerUserData ──────────────────────────────────────────────────

interface JudgeInput {
  stop: StopProjection & { stoppedAt: number };
  data: Partial<Pick<UserItemData, "PlaybackPositionTicks" | "Played" | "LastPlayedDate">>;
}

const STOPPED_AT = Date.parse("2026-10-01T16:22:39.341Z");
const STOPS: Array<StopProjection & { stoppedAt: number }> = [
  { positionTicks: 2411 * T, played: false, stoppedAt: STOPPED_AT },
  { positionTicks: 0, played: true, stoppedAt: STOPPED_AT },
  { positionTicks: 0, played: null, stoppedAt: STOPPED_AT },
  { positionTicks: 2411 * T, played: null, stoppedAt: 0 },
];
const DATA_POSITIONS: Array<number | undefined> = [undefined, 0, 1826 * T, 2408 * T, 2408 * T - 1, 2411 * T, 2414 * T, 2414 * T + 1, 3 * T, 3 * T + 1];
const DATA_PLAYED: Array<boolean | undefined> = [undefined, false, true];
const DATA_DATES: Array<string | undefined> = [
  undefined, "", "pas une date",
  "2026-10-01T16:21:26.000Z", "2026-10-01T16:22:37.340Z", "2026-10-01T16:22:37.341Z", "2026-10-01T16:22:37.3410000Z",
  "2026-10-01T16:22:38.000Z", "2026-10-01T16:23:10.000Z", "2026-10-01T18:22:38.0000000+02:00", "2026-10-02",
  "1969-12-31T23:59:58.000Z", "1969-12-31T23:59:57.999Z", "1970-01-01T00:00:00Z",
];

const JUDGE_INPUTS: Array<{ name: string; input: JudgeInput }> = [];
for (const stop of STOPS) {
  for (const position of DATA_POSITIONS) {
    for (const played of DATA_PLAYED) {
      const date = DATA_DATES[JUDGE_INPUTS.length % DATA_DATES.length];
      const data: JudgeInput["data"] = {};
      if (position !== undefined) data.PlaybackPositionTicks = position;
      if (played !== undefined) data.Played = played;
      if (date !== undefined) data.LastPlayedDate = date;
      JUDGE_INPUTS.push({
        name: `arrêt ${stop.positionTicks / T} s (vu ${stop.played}, à ${stop.stoppedAt}) — serveur ${JSON.stringify(data)}`,
        input: { stop, data },
      });
    }
  }
}

// Sans date plus récente que l'arrêt : c'est la position et « vu » qui tranchent.
const OLD_DATES: Array<string | undefined> = [undefined, "2026-10-01T16:21:26.000Z", "", "2026-09-30T08:00:00.0000000Z"];
for (const stop of STOPS.slice(0, 3)) {
  for (const position of DATA_POSITIONS) {
    for (const played of DATA_PLAYED) {
      const date = OLD_DATES[JUDGE_INPUTS.length % OLD_DATES.length];
      const data: JudgeInput["data"] = {};
      if (position !== undefined) data.PlaybackPositionTicks = position;
      if (played !== undefined) data.Played = played;
      if (date !== undefined) data.LastPlayedDate = date;
      JUDGE_INPUTS.push({
        name: `sans lecture plus récente — arrêt ${stop.positionTicks / T} s (vu ${stop.played}) — serveur ${JSON.stringify(data)}`,
        input: { stop, data },
      });
    }
  }
}

// ── Date.parse, sur le format que Jellyfin écrit ─────────────────────────
// Jamais une date-heure sans décalage (lue en heure locale), ni un texte que
// V8 confie à son analyseur hérité : le cœur les lit autrement (js_date.rs).

const DATES = [
  "2026-10-01T16:21:26.000Z", "2026-10-01T16:21:26Z", "2026-10-01T16:21Z", "2026-10-01", "2026-10", "2026", "2026T16:21Z",
  "2026-10-01T16:21:26.1234567Z", "2026-10-01T16:21:26.0012345Z", "2026-10-01T16:21:26.0001234567Z",
  "2026-10-01T16:21:26.9999999999Z", "2026-10-01T16:21:26.5Z", "2026-10-01T16:21:26.05Z", "2026-10-01T16:21:26.Z",
  "2026-10-01T16:21:26.000+02:00", "2026-10-01T16:21:26-0530", "2026-10-01T16:21:26+02", "2026-10-01T16:21:26+2:00",
  "2026-10-01T24:00:00Z", "2026-10-01T24:00:00.000Z", "2026-10-01T24:00:01Z", "2026-10-01T24:01:00Z", "2026-10-01T24:00:00.001Z",
  "2026-10-01T23:59:60Z", "2026-10-01T25:00:00Z", "2026-10-01T16:60:00Z",
  "2026-02-30", "2026-02-30T00:00:00Z", "2026-13-01", "2026-00-01", "2026-10-00", "2026-10-32", "2026-04-31T12:00:00Z",
  "+002026-10-01T00:00:00Z", "-000001-01-01T00:00:00Z", "-000000-01-01T00:00:00Z", "+275760-09-13T00:00:00.000Z",
  "+275760-09-13T00:00:00.001Z", "-271821-04-20T00:00:00Z", "-271821-04-19T23:59:59.999Z", "+2026-10-01T00:00:00Z",
  "0000-01-01T00:00:00Z", "0099-12-31T23:59:59Z", "9999-12-31T23:59:59.999Z", "1969-12-31T23:59:59.999Z", "1970-01-01T00:00:00Z",
  "2026-10-01t16:21:26z", "2026-10-01T16:21:26 Z", " 2026-10-01T16:21:26Z", "2026-10-01T16:21:26Z ", "20261001",
  "2026-10-01T1:00:00Z", "2026-10-01T16:21:26,5Z", "pas une date", "", "null", "2026-10-01T", "2026-10-01T16", "2026-10-01T16:",
  "2026-10-01T16:21:", "2026-10-01T16:21:26.123456789012Z", "2026-10-01T16:21:26+24:00", "2026-10-01T16:21:26+23:59",
  "2026-10-01T16:21:26+00:60", "2026-10-01T16:21:26-2359", "2026-10-01T16:21:26+2400", "2026-10-01T16:21:26+0060",
  "2026-10-01T16:21:26.000000001Z", "2026-10-01T16:21:26.0000000001Z", "2026-10-01T16:21:26.00000000019Z",
  "2026-10-01T16:21:26.000900000Z", "2026-10-01T16:21:26.0009000001Z", "2026-10-01T16:21:26Zx", "2026-10-01T16:21:26+0200x",
  "2024-02-29T00:00:00Z", "2023-02-29T00:00:00Z", "1900-02-29T00:00:00Z", "2000-02-29T00:00:00Z",
  "2026-10-01T00:00:00+0000", "2026-10-01T00:00:00-00:00", "2026-10-01T16:21:26.000z", "2026-10-01T16:21:26.Z", "2026-10-01T16:21.5Z",
];
const pad = (value: number, length: number): string => String(value).padStart(length, "0");
for (const year of [1, 1600, 1900, 1969, 1970, 2000, 2024, 2026, 2100, 9999]) {
  for (let month = 1; month <= 12; month++) {
    for (const day of [1, 28, 29, 30, 31]) {
      DATES.push(`${pad(year, 4)}-${pad(month, 2)}-${pad(day, 2)}T${pad((month * 2) % 24, 2)}:${pad((day * 7) % 60, 2)}:${pad(year % 60, 2)}.${pad((year + day) % 1000, 3)}Z`);
    }
  }
}

describe("projection d'arrêt — parité", () => {
  parityCases("playback/tracking.stopProjection.cases.json", STOP_INPUTS, (input) => {
    const projection = projectStop({
      positionSeconds: input.positionSeconds,
      runtimeTicks: input.runtimeTicks ?? undefined,
      maxResumePct: input.maxResumePct ?? undefined,
    });
    return { projection };
  });

  parityCases("playback/tracking.stopPatch.cases.json", PATCH_INPUTS, (input) => ({
    patch: projectionPatch(input.projection, input.runtimeTicks),
    defended: stopWorthDefending(input.projection, input.runtimeTicks, input.maxResumePct ?? undefined),
  }));

  parityCases("playback/tracking.stopVerdict.cases.json", JUDGE_INPUTS, (input) => judgeServerUserData(input.stop, input.data));

  parityCases("playback/tracking.dateParse.cases.json", DATES.map((text) => ({ name: JSON.stringify(text), input: text })), (text) => Date.parse(text));
});
