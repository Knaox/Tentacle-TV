/**
 * Parité de l'échelle de qualité face aux droits avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/rights_{quality,ladder}.rs`) —
 * cas communs `core/parity/playback/device.rightsQuality*.cases.json`.
 *
 * L'échelle elle-même (`utils/qualityLadder.ts`) appartient au sujet
 * « qualité » : le cœur en recopie ici la part que le plafond de débit lit, et
 * ces cas la prouvent.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaSource } from "../types/media";
import { QUALITY_PRESETS, type QualityPreset } from "../utils/mediaQuality";
import { bestTierForBudget, buildQualityLadder } from "../utils/qualityLadder";
import { FULL_PLAYBACK_RIGHTS, type PlaybackRights } from "./playbackRights";
import { exceedsBitrateCap, lighterPreset, offeredQualityPresets, rightsCapTier, sourceTotalBitrate } from "./rightsQuality";

type MaybeSource = MediaSource | null | undefined;
const video = (extra: object) => ({ Type: "Video", Codec: "h264", Height: 1080, Width: 1920, ...extra });
/** Les sources : définition, codec, cadence, débit du conteneur ou de la piste — connus, nuls ou absents. */
const SOURCES: Array<[string, MaybeSource]> = [
  ...(JSON.parse(JSON.stringify([
    ["720p 8 Mb/s", { Bitrate: 8_200_000, MediaStreams: [video({ Height: 720, Width: 1280, BitRate: 8_000_000 })] }],
    ["1080p 12 Mb/s", { Bitrate: 12_000_000, MediaStreams: [video({ BitRate: 11_500_000 })] }],
    ["1080p HEVC 2 Mb/s", { Bitrate: 2_100_000, MediaStreams: [video({ Codec: "hevc", BitRate: 2_000_000 })] }],
    ["4K HEVC 60 Mb/s", { Bitrate: 62_000_000, MediaStreams: [video({ Codec: "HEVC", Height: 2160, Width: 3840, BitRate: 60_000_000, RealFrameRate: 23.976 })] }],
    ["4K AV1 60 i/s", { Bitrate: 25_000_000, MediaStreams: [video({ Codec: "av1", Height: 2160, BitRate: 24_000_000, RealFrameRate: 59.94 })] }],
    ["1080p 50 i/s, moyenne seule", { Bitrate: 20_000_000, MediaStreams: [video({ RealFrameRate: 0, AverageFrameRate: 50 })] }],
    ["540p 3 Mb/s", { Bitrate: 3_000_000, MediaStreams: [video({ Height: 540, Width: 960, BitRate: 2_800_000 })] }],
    ["360p 900 kb/s", { Bitrate: 900_000, MediaStreams: [video({ Height: 360, Width: 640 })] }],
    ["480p VP9", { Bitrate: 4_000_000, MediaStreams: [video({ Codec: "vp9", Height: 480, Width: 854 })] }],
    ["débit de piste seul", { MediaStreams: [{ Type: "Audio", Codec: "aac", BitRate: 256_000 }, video({ BitRate: 30_000_000 })] }],
    ["conteneur à zéro", { Bitrate: 0, MediaStreams: [video({ BitRate: 8_000_000 })] }],
    ["conteneur négatif", { Bitrate: -1, MediaStreams: [video({ BitRate: 8_000_000 })] }],
    ["sans hauteur ni codec", { Bitrate: 15_000_000, MediaStreams: [{ Type: "Video" }] }],
    ["hauteur nulle", { Bitrate: 15_000_000, MediaStreams: [video({ Height: 0, Codec: null })] }],
    ["son seul", { Bitrate: 1_400_000, MediaStreams: [{ Type: "Audio", Codec: "flac", BitRate: 1_400_000 }] }],
    ["sans pistes", { Bitrate: 6_000_000 }],
    ["tout juste 2 Mb/s", { Bitrate: 2_000_000, MediaStreams: [video({ Height: 720, Width: 1280 })] }],
    ["à peine plus de 2 Mb/s", { Bitrate: 2_000_001, MediaStreams: [video({ Height: 720, Width: 1280 })] }],
    ["vide", {}],
  ])) as Array<[string, MediaSource]>),
  ["null", null], ["absente", undefined],
];

const rights = (patch: Partial<PlaybackRights>): PlaybackRights => ({ ...FULL_PLAYBACK_RIGHTS, ...patch });
const RIGHTS: Array<[string, PlaybackRights]> = [
  ["sans plafond", FULL_PLAYBACK_RIGHTS], ["2 Mb/s", rights({ maxBitrate: 2_000_000 })], ["20 Mb/s", rights({ maxBitrate: 20_000_000 })],
  ["500 kb/s", rights({ maxBitrate: 500_000 })], ["plafond nul", rights({ maxBitrate: 0 })], ["4,5 Mb/s", rights({ maxBitrate: 4_500_000 })],
  ["2 Mb/s sans image", rights({ maxBitrate: 2_000_000, videoTranscoding: false })], ["sans image", rights({ videoTranscoding: false })],
  ["8,384 Mb/s", rights({ maxBitrate: 8_384_000 })], ["1,128 Mb/s", rights({ maxBitrate: 1_128_000 })],
];

const CAP_INPUTS: ParityInput<{ source: MaybeSource; rights: PlaybackRights }>[] = [];
for (const [sourceLabel, source] of SOURCES) {
  for (const [rightsLabel, value] of RIGHTS) CAP_INPUTS.push({ name: `${sourceLabel} · ${rightsLabel}`, input: { source, rights: value } });
}

/** Les menus : l'échelle de chaque source, la liste de repli, et des paliers de bord (débit nul, au plafond tout juste). */
const MENUS: Array<[string, QualityPreset[]]> = [
  ...SOURCES.slice(0, 9).map(([label, source]): [string, QualityPreset[]] => [`échelle ${label}`, buildQualityLadder(source)]),
  ["repli", [...QUALITY_PRESETS]], ["vide", []],
  ["de bord", [
    { key: "original", bitrate: null, width: null, height: null }, { key: "quality1080p", bitrate: 2_000_000, width: 1920, height: 1080 },
    { key: "quality720p", bitrate: 2_000_001, width: 1280, height: 720 }, { key: "quality360p", bitrate: 0, width: 640, height: 360 },
    { key: "original", bitrate: null, width: null, height: null },
  ]],
];
const OFFERED_INPUTS: ParityInput<{ presets: QualityPreset[]; rights: PlaybackRights }>[] = [];
for (const [menuLabel, presets] of MENUS) {
  for (const [rightsLabel, value] of RIGHTS) OFFERED_INPUTS.push({ name: `${menuLabel} · ${rightsLabel}`, input: { presets, rights: value } });
}

const PRESETS: Array<QualityPreset | null> = [
  null, { key: "original", bitrate: null, width: null, height: null }, { key: "quality720p", bitrate: 4_000_000, width: 1280, height: 720 },
  { key: "quality540p", bitrate: 2_000_000, width: 960, height: 540 }, { key: "quality1080p", bitrate: 4_000_000, width: 1920, height: 1080 },
  { key: "quality360p", bitrate: 0, width: 640, height: 360 },
];
const LIGHTER_INPUTS: ParityInput<{ a: QualityPreset | null; b: QualityPreset | null }>[] = [];
for (const a of PRESETS) for (const b of PRESETS) LIGHTER_INPUTS.push({ name: `${a?.key ?? "aucun"} ${a?.bitrate ?? ""} · ${b?.key ?? "aucun"} ${b?.bitrate ?? ""}`, input: { a, b } });

const BUDGETS = [0, 400_000, 728_000, 1_128_000, 2_000_000, 3_384_000, 4_500_000, 6_884_000, 8_384_000, 20_384_000, 100_000_000];
const LADDER_INPUTS: ParityInput<{ source: MaybeSource; budget: number }>[] = [];
SOURCES.forEach(([label, source], s) => {
  BUDGETS.forEach((budget, b) => {
    if ((s + b) % 2 === 0) LADDER_INPUTS.push({ name: `${label} · budget ${budget}`, input: { source, budget } });
  });
});

describe("échelle de qualité face aux droits — parité", () => {
  parityCases("playback/device.rightsQualityCap.cases.json", CAP_INPUTS, ({ source, rights: value }) => ({
    total: sourceTotalBitrate(source),
    capTier: rightsCapTier(source, value),
    exceedsCap: exceedsBitrateCap(source, value),
  }));

  parityCases("playback/device.rightsQualityOffered.cases.json", OFFERED_INPUTS, ({ presets, rights: value }) => offeredQualityPresets(presets, value));

  parityCases("playback/device.rightsQualityLighter.cases.json", LIGHTER_INPUTS, ({ a, b }) => lighterPreset(a, b));

  parityCases("playback/device.rightsLadder.cases.json", LADDER_INPUTS, ({ source, budget }) => ({
    ladder: buildQualityLadder(source),
    best: bestTierForBudget(source, budget),
  }));
});
