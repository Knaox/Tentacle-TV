/**
 * Parité de l'échelle de qualité avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/ladder.rs`) : l'échelle
 * d'après la source, le palier d'une clé, le meilleur palier d'un budget et
 * le plafond « Auto » — cas communs `core/parity/playback/quality.*`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaSource } from "../types/media";
import { QUALITY_PRESETS, type QualityKey, type QualityPreset } from "./mediaQuality";
import { bestTierForBudget, buildQualityLadder, capForBitrate, findPreset, isPresetOffered } from "./qualityLadder";

type Source = { Bitrate?: number | null; MediaStreams?: Array<Record<string, unknown>> | null } | null;

const BITRATES = [
  undefined, null, 0, -4_000_000, 500_000, 900_000, 1_128_000, 1_500_000, 2_260_000, 3_000_000, 4_600_000, 6_000_000,
  7_500_000, 9_000_000, 12_000_000, 16_000_000, 21_000_000, 25_000_000, 30_000_000, 40_000_000, 60_000_000, 80_000_000,
  12_345_678, 8_860_000.5,
];
const HEIGHTS = [undefined, null, 0, 360, 480, 540, 576, 720, 1080, 1440, 2160];
const CODECS = [undefined, null, "", "h264", "hevc", "HEVC", "h265", "av1", "vp9", "mpeg2video"];
const FRAME_RATES: Array<Record<string, unknown>> = [
  {}, { RealFrameRate: 23.976 }, { RealFrameRate: 24 }, { RealFrameRate: 25 }, { RealFrameRate: 29.97 },
  { RealFrameRate: 30 }, { RealFrameRate: 50 }, { RealFrameRate: 59.94 }, { RealFrameRate: 60 }, { RealFrameRate: 120 },
  { AverageFrameRate: 59.94 }, { RealFrameRate: 0, AverageFrameRate: 50 }, { RealFrameRate: null, AverageFrameRate: 23.976 },
  { RealFrameRate: 24, AverageFrameRate: 60 }, { RealFrameRate: -1, AverageFrameRate: 0 },
];
/** Le débit de la piste vidéo, d'après celui du conteneur : absent, un peu dessous, la moitié, au-dessus, nul. */
const VIDEO_BITRATES: Array<(total: number | null | undefined) => number | null | undefined> = [
  () => undefined, (total) => (total ? total - 200_000 : undefined), (total) => (total ? total / 2 : 40_000_000),
  (total) => (total ? total + 1_000_000 : 2_070_000), () => 0, () => null, () => 14_000_000,
];

function source(index: number, bitrate: number | null | undefined, height: number | null | undefined, codec: string | null | undefined, rate: Record<string, unknown>): Source {
  const video = { Type: "Video", Codec: codec, Height: height, BitRate: VIDEO_BITRATES[index % VIDEO_BITRATES.length](bitrate), ...rate };
  // La piste vidéo n'est pas toujours la première : le son d'abord, une fois sur trois.
  const audio = { Type: "Audio", Codec: "aac", BitRate: 192_000, Height: 4320 };
  return { Bitrate: bitrate, MediaStreams: index % 3 === 0 ? [audio, video] : [video, audio] };
}

const SOURCES: ParityInput<Source>[] = [
  { name: "aucune source", input: null },
  { name: "source vide", input: {} },
  { name: "pistes nulles", input: { Bitrate: 25_000_000, MediaStreams: null } },
  { name: "aucune piste", input: { Bitrate: 25_000_000, MediaStreams: [] } },
  { name: "son seul", input: { Bitrate: 320_000, MediaStreams: [{ Type: "Audio", Codec: "flac", BitRate: 320_000 }] } },
  { name: "débit de la piste seul", input: { MediaStreams: [{ Type: "Video", Codec: "h264", Height: 1080, BitRate: 40_000_000 }] } },
  // Le cas signalé : un 1080p HEVC à 2,3 Mb/s n'a plus de faux « 1080p ».
  { name: "épisode HEVC léger", input: { Bitrate: 2_260_000, MediaStreams: [{ Type: "Video", Codec: "hevc", Height: 1080, BitRate: 2_070_000 }] } },
];
// Chaque débit à chaque définition ; codec, cadence et débit vidéo à tour de rôle.
BITRATES.forEach((bitrate, bitrateIndex) => {
  HEIGHTS.forEach((height, heightIndex) => {
    const index = bitrateIndex * HEIGHTS.length + heightIndex;
    const codec = CODECS[index % CODECS.length];
    const rate = FRAME_RATES[index % FRAME_RATES.length];
    SOURCES.push({
      name: `débit ${bitrate} · ${height}p · ${codec} · ${JSON.stringify(rate)} · n° ${index}`,
      input: source(index, bitrate, height, codec, rate),
    });
  });
});
// Chaque codec à chaque cadence, sur les sources qui tranchent (4K lourde, 1080p moyenne, 720p légère).
const TELLING: Array<[number, number]> = [[60_000_000, 2160], [9_000_000, 1080], [3_000_000, 720]];
CODECS.forEach((codec, codecIndex) => {
  FRAME_RATES.forEach((rate, rateIndex) => {
    const index = codecIndex * FRAME_RATES.length + rateIndex;
    const [bitrate, height] = TELLING[index % TELLING.length];
    SOURCES.push({
      name: `${codec} · ${JSON.stringify(rate)} · ${height}p à ${bitrate} · n° ${index}`,
      input: source(index + 1, bitrate, height, codec, rate),
    });
  });
});

const BUDGETS = [0, 300_000, 500_000, 700_000, 1_128_000, 1_500_000, 2_800_000, 3_000_000, 3_300_000, 3_384_000, 5_000_000, 7_000_000, 9_000_000, 20_000_000, 150_000_000, -1];
const MEASURES = [null, 0, 300_000, 450_000, 1_000_000, 2_000_000, 4_480_000, 6_000_000, 10_000_000, 20_000_000, 30_000_000, 40_000_000, 100_000_000, 7_654_321.5];
const BUDGET_INPUTS: ParityInput<{ source: Source; budget: number; measured: number | null }>[] = SOURCES.map((entry, index) => ({
  name: `${entry.name} · budget ${BUDGETS[index % BUDGETS.length]} · mesure ${MEASURES[index % MEASURES.length]}`,
  input: { source: entry.input, budget: BUDGETS[index % BUDGETS.length], measured: MEASURES[index % MEASURES.length] },
}));
// Les sources de référence, face à tous les budgets et à toutes les mesures.
for (const [bitrate, height] of TELLING) {
  const reference = source(1, bitrate, height, "hevc", {});
  BUDGETS.forEach((budget, index) => {
    const measured = MEASURES[index % MEASURES.length];
    BUDGET_INPUTS.push({ name: `${height}p à ${bitrate} · budget ${budget} · mesure ${measured}`, input: { source: reference, budget, measured } });
  });
  MEASURES.forEach((measured, index) => {
    const budget = BUDGETS[(index + 5) % BUDGETS.length];
    BUDGET_INPUTS.push({ name: `${height}p à ${bitrate} · mesure ${measured} · budget ${budget}`, input: { source: reference, budget, measured } });
  });
}

/** Les clés du menu, et deux qui n'existent pas (un réglage d'avant garde « quality480p »). */
const KEYS = ["original", "quality1080pHigh", "quality1080p", "quality720p", "quality540p", "quality360p", "quality480p", "", "ORIGINAL"];
const LADDERS: Array<[string, QualityPreset[]]> = [
  ["échelle vide", []],
  ["liste de repli", [...QUALITY_PRESETS]],
  ["remux 4K", buildQualityLadder(source(1, 60_000_000, 2160, "hevc", {}) as MediaSource | null)],
  ["720p léger", buildQualityLadder(source(1, 3_000_000, 720, "h264", {}) as MediaSource | null)],
  ["sans « Originale » en tête", [...QUALITY_PRESETS].slice(2)],
];
const PRESET_INPUTS: ParityInput<{ key: string; ladder: QualityPreset[] }>[] = [];
for (const [name, ladder] of LADDERS) {
  for (const key of KEYS) PRESET_INPUTS.push({ name: `${name} · clé « ${key} »`, input: { key, ladder } });
}

describe("échelle de qualité — parité", () => {
  parityCases("playback/quality.ladder.cases.json", SOURCES, (input) => buildQualityLadder(input as MediaSource | null));

  parityCases("playback/quality.ladderBudget.cases.json", BUDGET_INPUTS, ({ source: input, budget, measured }) => ({
    best: bestTierForBudget(input as MediaSource | null, budget),
    cap: capForBitrate(input as MediaSource | null, measured),
  }));

  parityCases("playback/quality.findPreset.cases.json", PRESET_INPUTS, ({ key, ladder }) => ({
    preset: findPreset(key as QualityKey, ladder),
    offered: isPresetOffered(key as QualityKey, ladder),
  }));
});
