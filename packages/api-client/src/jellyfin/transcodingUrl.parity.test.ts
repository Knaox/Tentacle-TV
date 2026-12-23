/**
 * Parité du palier posé sur les URL de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/url/transcoding_url.rs`) :
 * `applyTranscodeTarget` et `fitServerCappedTranscode`, à l'octet près.
 */
import { describe } from "vitest";
import type { MediaSource } from "@tentacle-tv/shared";
import { applyTranscodeTarget, fitServerCappedTranscode, type TranscodeTier } from "./transcodingUrl";

import { parityCases } from "@tentacle-tv/core/parity";

/** Une levée de `decodeURIComponent` (un `%` mal formé) se dit par son code, comme un refus du cœur. */
function attempt(run: () => string): { ok: string } | { error: string } {
  try {
    return { ok: run() };
  } catch (error) {
    if (error instanceof URIError) return { error: "malformed_uri" };
    throw error;
  }
}

// La forme exacte que Jellyfin 10.11 rend en PlaybackInfo (relevée au banc).
const JELLYFIN =
  "/videos/abc/master.m3u8?&DeviceId=d&MediaSourceId=abc&VideoCodec=h264&AudioCodec=aac&AudioStreamIndex=1" +
  "&VideoBitrate=1308000&AudioBitrate=640000&MaxFramerate=23.976025&SegmentContainer=ts&PlaySessionId=ps" +
  "&TranscodingMaxAudioChannels=6&hevc-level=120&h264-level=51&TranscodeReasons=VideoCodecNotSupported";
const PLANNED = JELLYFIN.replace("AudioCodec=aac", "AudioCodec=aac,dts").replace("AudioBitrate=640000", "AudioBitrate=768000");
const URLS = [
  JELLYFIN,
  PLANNED,
  PLANNED.replace("AudioStreamIndex=1", "AudioStreamIndex=2"),
  PLANNED.replace("AudioCodec=aac,dts", "AudioCodec=AAC%2CDTS").replace("&AudioStreamIndex=1", ""),
  `${PLANNED}&AllowAudioStreamCopy=false`,
  `${PLANNED}&allowaudiostreamcopy=False`,
  `${PLANNED}&AllowAudioStreamCopy=true&AudioCodec=aac`,
  PLANNED.replace("AudioBitrate=768000", "AudioBitrate=384000"),
  PLANNED.replace("AudioCodec=aac,dts", "AudioCodec=aac,dts,truehd").replace("AudioBitrate=768000", "AudioBitrate=4000000"),
  PLANNED.replace("AudioCodec=aac,dts", "AudioCodec=").replace("AudioBitrate=768000", "AudioBitrate=abc&AudioBitrate=900000"),
  "/v/master.m3u8?videobitrate=1&maxwidth=2",
  "/v/master.m3u8?VIDEOBITRATE=1&MaxHeight=2&maxHEIGHT=3&TranscodingMaxAudioChannels=8&x=VideoBitrate=9",
  "/videos/abc/stream",
  "/videos/abc/stream?",
  "x?&&a=1&&flag&MaxWidth&b=c=d&",
  "http://jf.test:8096/videos/abc/main.m3u8?api_key=tok&Tag=a%20b+c&%C3%A9t%C3%A9=%E2%82%AC#fragment?VideoBitrate=5",
  // Un `%` mal formé dans ce que la règle décode : levée. Ailleurs : rendu tel quel.
  `${JELLYFIN}&AudioCodec=%E0%A4%A`.replace("AudioCodec=aac&", ""),
  `${JELLYFIN}&AllowAudioStreamCopy=%zz`,
  `${JELLYFIN}&Tag=%zz&Other=%`,
];

const VIDEO = { Type: "Video", Codec: "hevc", Index: 0, IsDefault: true, Height: 2160, BitRate: 40_000_000 };
const DTS = { Type: "Audio", Codec: "dts", Index: 1, IsDefault: true, BitRate: 768_000, Channels: 6 };
const SOURCES: unknown[] = [
  undefined,
  null,
  { MediaStreams: [VIDEO, DTS] },
  // Deux pistes : celle de l'URL (`AudioStreamIndex`), sinon celle par défaut de la source.
  { DefaultAudioStreamIndex: 2, MediaStreams: [VIDEO, { Type: "Audio", Codec: "aac", Index: 1, BitRate: 192_000, Channels: 2 }, { Type: "Audio", Codec: "DTS", Index: 2, BitRate: 1_536_000, Channels: 8 }] },
  { MediaStreams: [VIDEO, { Type: "Audio", Codec: "truehd", Index: 1, BitRate: 4_000_000, Channels: 8 }] },
  { MediaStreams: [VIDEO, { Type: "Audio", Codec: "dts", Index: 1 }] },
  { MediaStreams: [VIDEO, { Type: "Audio", Codec: "dts", Index: 5, BitRate: 768_000 }, { Type: "Subtitle", Codec: "dts", Index: 1 }] },
  { MediaStreams: [VIDEO] },
  { DefaultAudioStreamIndex: 1 },
];
const TIERS: TranscodeTier[] = [
  { totalBitrate: 8_384_000, height: 1080 }, { totalBitrate: 2_528_000, height: 540 }, { totalBitrate: 4_384_000, height: 720 },
  { totalBitrate: 8_000_000 }, { totalBitrate: 8_000_000, height: null }, { totalBitrate: 1_128_000, height: 360 },
  { totalBitrate: 20_384_000, height: 1080 }, { totalBitrate: 6_000_000, height: 0 }, { totalBitrate: 200_000, height: 360 },
  { totalBitrate: 3_000_000.5, height: 480 },
];

interface ApplyInput { url: string; tier: TranscodeTier; source?: unknown }
const APPLY_INPUTS: Array<{ name: string; input: ApplyInput }> = [];
// Chaque URL face à chaque source, les paliers à tour de rôle ; puis chaque palier sur les URL qui tranchent.
URLS.forEach((url, urlIndex) => {
  SOURCES.forEach((source, sourceIndex) => {
    const tier = TIERS[(urlIndex * 3 + sourceIndex) % TIERS.length];
    APPLY_INPUTS.push({ name: `URL n° ${urlIndex} · source n° ${sourceIndex} · ${JSON.stringify(tier)}`, input: { url, tier, source } });
  });
});
[0, 1, 8].forEach((urlIndex) => {
  TIERS.forEach((tier) => {
    [2, 3, 4].forEach((sourceIndex) => {
      APPLY_INPUTS.push({ name: `URL n° ${urlIndex} · source n° ${sourceIndex} · ${JSON.stringify(tier)} (tous les paliers)`, input: { url: URLS[urlIndex], tier, source: SOURCES[sourceIndex] } });
    });
  });
});

const jellyfin = (videoBitrate: number | string, audioBitrate?: number) =>
  `/videos/abc/master.m3u8?&DeviceId=d&VideoCodec=h264&VideoBitrate=${videoBitrate}${audioBitrate === undefined ? "" : `&AudioBitrate=${audioBitrate}`}&PlaySessionId=ps`;
const film = (bitrate: number | undefined, height: number, videoBitrate?: number | null, codec = "hevc") => ({
  Bitrate: bitrate, MediaStreams: [{ Type: "Audio", Codec: "eac3", Index: 1, BitRate: 640_000, Channels: 6 }, { Type: "Video", Codec: codec, Index: 0, Height: height, BitRate: videoBitrate }],
});
const FIT_SOURCES: unknown[] = [
  film(60_000_000, 2160, 59_800_000), film(4_600_000, 1080, 4_400_000), film(9_000_000, 1080, 8_800_000, "h264"), film(2_000_000, 720, 1_800_000),
  film(25_000_000, 1080), film(25_000_000, 1080, 0), film(undefined, 1080, 12_000_000), film(undefined, 1080), { Bitrate: 30_000_000 },
  undefined, null,
];
const FIT_BITRATES: Array<number | string> = [
  0, 500_000, 1_308_000, 2_808_000, 4_000_000, 6_499_999, 6_500_000, 39_808_000, 149_808_000, "abc", "2808000.9", "",
];
const FIT_INPUTS: Array<{ name: string; input: { url: string; source?: unknown } }> = [];
FIT_BITRATES.forEach((videoBitrate, bitrateIndex) => {
  FIT_SOURCES.forEach((source, sourceIndex) => {
    const audioBitrate = [192_000, undefined, 640_000][(bitrateIndex + sourceIndex) % 3];
    FIT_INPUTS.push({ name: `vidéo ${videoBitrate} · son ${audioBitrate} · source n° ${sourceIndex}`, input: { url: jellyfin(videoBitrate, audioBitrate), source } });
  });
});
FIT_INPUTS.push(
  { name: "URL sans débit", input: { url: "/videos/abc/master.m3u8?&DeviceId=d", source: FIT_SOURCES[0] } },
  { name: "URL sans requête", input: { url: "/videos/abc/stream", source: FIT_SOURCES[0] } },
  { name: "un % mal formé là où le palier lit", input: { url: `${jellyfin(2_808_000, 192_000)}&AudioCodec=%zz`, source: FIT_SOURCES[0] } },
  { name: "un % mal formé, mais rien à poser", input: { url: `${jellyfin(39_808_000, 192_000)}&AudioCodec=%zz`, source: FIT_SOURCES[0] } },
);

describe("palier posé sur les URL de Jellyfin — parité", () => {
  parityCases("playback/url.applyTranscodeTarget.cases.json", APPLY_INPUTS, ({ url, tier, source }) =>
    attempt(() => applyTranscodeTarget(url, tier, source as MediaSource | null | undefined)));

  parityCases("playback/url.fitServerCappedTranscode.cases.json", FIT_INPUTS, ({ url, source }) =>
    attempt(() => fitServerCappedTranscode(url, source as MediaSource | null | undefined)));
});
