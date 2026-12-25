/**
 * Parité de ce que le LECTEUR lit de `mediaQuality.ts` avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/media_quality.rs`) : la
 * liste de repli, le débit écrit, et la qualité de la source du menu.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "../types/media";
import { QUALITY_PRESETS, extractSourceQuality, formatBitrateMbps } from "./mediaQuality";

const BITRATES: Array<number | null> = [
  null, 0, -1, -8_000_000, 0.5, 49_999, 50_000, 123_456, 500_000, 949_999, 950_000, 1_000_000, 1_128_000, 1_250_000,
  1_500_000, 2_528_000, 4_384_000, 8_384_000, 9_949_999, 9_950_000, 9_999_999, 10_000_000, 10_499_999, 10_500_000,
  14_200_000, 20_384_000, 30_000_000, 99_500_000, 139_616_000, 1_000_000_000, 12_345_678.9, 1e21, 2.5e22,
];
const BITRATE_INPUTS: ParityInput<number | null>[] = BITRATES.map((bps) => ({ name: `débit ${bps}`, input: bps }));

type Stream = Record<string, unknown>;
type Item = { MediaSources?: Array<{ MediaStreams?: Stream[] | null } | null> | null } | null;

const WIDTHS = [undefined, null, 0, 640, 1279, 1280, 1919, 1920, 3839, 3840, 7680];
const RANGES = [
  undefined, null, "SDR", "sdr", "HDR10", "HDR10Plus", "HLG", "DOVI", "DOVIWithHDR10", "DOVIWithSDR", "DolbyVision",
  "dolby", "", 7, 0, "Dovi invalid", "straße",
];
const HDR10_PLUS = [undefined, true, false, null];
const DV_PROFILES = [undefined, null, 0, 5, 8];
const AUDIO_SETS: Stream[][] = [
  [],
  [{ Type: "Audio", Codec: "aac", IsDefault: true }],
  [{ Type: "Audio", Codec: "truehd", IsDefault: true, DisplayTitle: "TrueHD 7.1" }],
  [{ Type: "Audio", Codec: "TrueHD" }],
  [{ Type: "Audio", Codec: "eac3", IsDefault: true, DisplayTitle: "English - Dolby Digital+ Atmos - 5.1" }],
  // La piste par défaut fait foi : l'Atmos d'une piste secondaire ne compte pas.
  [{ Type: "Audio", Codec: "eac3", DisplayTitle: "ATMOS" }, { Type: "Audio", Codec: "aac", IsDefault: true }],
  // Aucune par défaut : la première piste audio.
  [{ Type: "Audio", Codec: "aac", IsDefault: false }, { Type: "Audio", Codec: "truehd", IsDefault: false }],
  [{ Type: "Audio", DisplayTitle: null, Codec: null, IsDefault: true }],
  [{ Type: "Subtitle", Codec: "truehd", DisplayTitle: "Atmos" }],
  [{ Type: "audio", Codec: "truehd", IsDefault: true }],
];

const item = (streams: Stream[]): Item => ({ MediaSources: [{ MediaStreams: streams }] });
const QUALITY_INPUTS: ParityInput<Item>[] = [
  { name: "aucun titre", input: null },
  { name: "titre sans sources", input: {} },
  { name: "sources nulles", input: { MediaSources: null } },
  { name: "aucune source", input: { MediaSources: [] } },
  { name: "source sans pistes", input: { MediaSources: [{}] } },
  { name: "pistes nulles", input: { MediaSources: [{ MediaStreams: null }] } },
  { name: "aucune piste", input: item([]) },
  { name: "la première source fait foi", input: { MediaSources: [{ MediaStreams: [] }, { MediaStreams: [{ Type: "Video", Width: 3840 }] }] } },
  { name: "son seul", input: item([{ Type: "Audio", Codec: "truehd", IsDefault: true }]) },
  { name: "deux images : la première", input: item([{ Type: "Video", Width: 1280 }, { Type: "Video", Width: 3840, VideoRangeType: "HDR10" }]) },
  { name: "l'image après le son", input: item([{ Type: "Audio", Codec: "aac" }, { Type: "Video", Width: 1920, DvProfile: 8 }]) },
];
// Chaque plage face à chaque profil Dolby Vision ; largeur, drapeau HDR10+ et son à tour de rôle.
RANGES.forEach((range, rangeIndex) => {
  DV_PROFILES.forEach((dvProfile, dvIndex) => {
    const index = rangeIndex * DV_PROFILES.length + dvIndex;
    const video: Stream = {
      Type: "Video", Width: WIDTHS[index % WIDTHS.length], VideoRangeType: range, DvProfile: dvProfile,
      Hdr10PlusPresentFlag: HDR10_PLUS[index % HDR10_PLUS.length],
    };
    QUALITY_INPUTS.push({
      name: `plage ${JSON.stringify(range)} · profil DV ${dvProfile} · n° ${index}`,
      input: item([video, ...AUDIO_SETS[index % AUDIO_SETS.length]]),
    });
  });
});
// Chaque largeur face au drapeau HDR10+, quand la plage ne dit rien (absente, vide, entière) ou dit SDR.
WIDTHS.forEach((width, widthIndex) => {
  HDR10_PLUS.forEach((flag, flagIndex) => {
    const index = widthIndex * HDR10_PLUS.length + flagIndex;
    const video: Stream = { Type: "Video", Width: width, VideoRangeType: [undefined, "", 3, "SDR"][index % 4], Hdr10PlusPresentFlag: flag };
    QUALITY_INPUTS.push({
      name: `largeur ${width} · HDR10+ ${flag} · n° ${index}`,
      input: item([...AUDIO_SETS[(index + 3) % AUDIO_SETS.length], video]),
    });
  });
});

describe("qualité du lecteur — parité", () => {
  parityCases("playback/quality.presets.cases.json", [{ name: "la liste de repli", input: null }], () => QUALITY_PRESETS);

  parityCases("playback/quality.formatBitrateMbps.cases.json", BITRATE_INPUTS, (bps) => formatBitrateMbps(bps));

  parityCases("playback/quality.sourceQuality.cases.json", QUALITY_INPUTS, (input) => extractSourceQuality(input as MediaItem | null));
});
