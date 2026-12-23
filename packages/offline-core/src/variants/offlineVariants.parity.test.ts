/**
 * Parité de la décision des variantes hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/variants/offline_variants.rs`) :
 * les cartes offertes, et ce qui est exclu avec sa raison.
 */
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import type { DownloadCapabilities } from "../sync/capabilities";
import { offlineVariantsFor, REMUX_PRESET } from "./offlineVariants";
import { ANDROID_LOCAL_SUPPORT, ANDROID_NATIVE_SUPPORT, IOS_LOCAL_SUPPORT, IOS_NATIVE_SUPPORT, type PlatformMediaSupport } from "./platformSupport";

import { parityCases } from "@tentacle-tv/core/parity";

type Json = Record<string, unknown>;
/** La plateforme par son nom : ses tables ont leur propre parité (`variants.platformTables`). */
const PLATFORMS: Record<string, PlatformMediaSupport> = {
  iosLocal: IOS_LOCAL_SUPPORT, androidLocal: ANDROID_LOCAL_SUPPORT, iosNative: IOS_NATIVE_SUPPORT, androidNative: ANDROID_NATIVE_SUPPORT,
};
const PLATFORM_NAMES = Object.keys(PLATFORMS);
interface Input {
  item: Json;
  platform: string;
  capabilities: DownloadCapabilities;
}
const CAPABILITIES: DownloadCapabilities[] = [
  { downloads: true, remuxDownloads: true, lightDownloads: true, audioConversion: true, lightPresets: ["p1080", "p720", "p480", REMUX_PRESET] },
  { downloads: true, remuxDownloads: true, lightDownloads: false, audioConversion: true, lightPresets: [REMUX_PRESET] },
  { downloads: false, remuxDownloads: false, lightDownloads: false, audioConversion: false, lightPresets: [] },
  { downloads: false, remuxDownloads: true, lightDownloads: true, audioConversion: true, lightPresets: ["p720"] },
];
const CONTAINERS: Array<string | undefined> = ["mkv", "mp4", "mov,mp4,m4a,3gp", "avi", "MKV", " webm ", "", undefined, "matroska", "ts", "m2ts,ts", "wmv"];
const VIDEOS: Array<Json | null> = [
  { Codec: "h264" }, { Codec: "hevc" }, { Codec: "h265" }, { Codec: "HEVC", DvProfile: 5 }, { Codec: "hevc", DvProfile: 7 }, { Codec: "hevc", DvProfile: 8 },
  { Codec: "hevc", VideoRangeType: "DOVIWithHDR10" }, { Codec: "hevc", VideoRangeType: 5 }, { Codec: "hevc", DvProfile: null, VideoRangeType: "Dolby Vision" },
  { Codec: "hevc", DvProfile: 4, VideoRangeType: "DOVI" }, { Codec: "mpeg2video", IsInterlaced: true }, { Codec: "h264", IsInterlaced: false },
  { Codec: "av1" }, { Codec: "vc1" }, { Codec: "rv40" }, {}, null,
];
const AUDIOS: string[][] = [[], ["aac"], ["dts"], ["dts", "aac"], ["truehd", "DTS"], ["wmapro"], ["xyz"], ["xyz", "aac", "ac3"], ["mp3", "opus", "flac"]];
const SIZES: unknown[] = [1_500_000_000, 0, -1, undefined, "12", 42.5];

function itemOf(container: string | undefined, video: Json | null, audio: string[], size: unknown, turn: number): Json {
  const streams: Json[] = audio.map((Codec, i) => ({ Type: "Audio", Codec, Index: i + 1, IsDefault: i === 0 }));
  // La vidéo n'est pas toujours la première piste, et un sous-titre s'y mêle.
  if (video !== null) streams.splice(turn % (streams.length + 1), 0, { Type: "Video", Index: 0, IsDefault: true, ...video });
  if (turn % 4 === 3) streams.push({ Type: "Subtitle", Codec: "subrip", Index: 9, IsDefault: false });
  const source: Json = { Id: "ms1", Name: "ms1", MediaStreams: streams };
  if (container !== undefined) source.Container = container;
  if (size !== undefined) source.Size = size;
  return { Id: "film", Name: "Un film", Type: "Movie", MediaSources: turn % 9 === 8 ? [source, { Id: "ms2", Container: "mp4" }] : [source] };
}

const INPUTS: Array<{ name: string; input: Input }> = [];
const push = (item: Json, platform: number, capabilities: number, label: string) => {
  INPUTS.push({ name: `${label} — ${PLATFORM_NAMES[platform]}, droits ${capabilities}`, input: { item, platform: PLATFORM_NAMES[platform]!, capabilities: CAPABILITIES[capabilities]! } });
};
CONTAINERS.forEach((container, c) => VIDEOS.forEach((video, v) => {
  const turn = c * VIDEOS.length + v;
  const audio = AUDIOS[turn % AUDIOS.length]!;
  push(itemOf(container, video, audio, SIZES[turn % SIZES.length], turn), turn % PLATFORM_NAMES.length, turn % 7 === 6 ? 1 : 0, `${String(container)} ${JSON.stringify(video)} ${audio.join("+")}`);
}));
AUDIOS.forEach((audio, a) => PLATFORM_NAMES.forEach((_, p) => {
  const turn = a * 4 + p;
  push(itemOf(CONTAINERS[turn % 4], VIDEOS[turn % 3]!, audio, SIZES[turn % SIZES.length], turn), p, turn % CAPABILITIES.length, `son ${audio.join("+") || "aucun"}`);
}));
for (const item of [{}, { MediaSources: [] }, { MediaSources: [{}] }, { MediaSources: [{ MediaStreams: [] }] }, { MediaSources: [{ Container: "mkv", MediaStreams: [{ Type: "Audio", Codec: "aac" }] }] }, { MediaSources: null }]) {
  push(item, 0, 0, `titre sans gabarit ${JSON.stringify(item)}`);
}

describe("variantes hors ligne — parité", () => {
  parityCases("offline/variants.offlineVariants.cases.json", INPUTS, (input) => ({
    plan: offlineVariantsFor(input.item as unknown as MediaItem, PLATFORMS[input.platform]!, input.capabilities),
    remuxPreset: REMUX_PRESET,
  }));
});
