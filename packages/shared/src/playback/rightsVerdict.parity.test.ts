/**
 * Parité du verdict des droits de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/rights_verdict.rs`) : le
 * débit borné, la lecture négociée, l'URL fabriquée, le refus d'avance —
 * cas communs `core/parity/playback/device.rightsVerdict*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaSource } from "../types/media";
import { FULL_PLAYBACK_RIGHTS, type PlaybackRights } from "./playbackRights";
import { builtUrlRefusal, negotiatedRefusal, rightsBitrate, upfrontRefusal } from "./rightsVerdict";

const rights = (patch: Partial<PlaybackRights>): PlaybackRights => ({ ...FULL_PLAYBACK_RIGHTS, ...patch });
const RIGHTS: Array<[string, PlaybackRights]> = [
  ["tous", FULL_PLAYBACK_RIGHTS], ["sans lecture", rights({ mediaPlayback: false })], ["sans image", rights({ videoTranscoding: false })],
  ["sans son", rights({ audioTranscoding: false })], ["sans remux", rights({ remuxing: false })],
  ["aucune conversion", rights({ videoTranscoding: false, audioTranscoding: false, remuxing: false })], ["plafond 2 Mb/s", rights({ maxBitrate: 2_000_000 })],
  ["plafond 2 Mb/s sans image", rights({ maxBitrate: 2_000_000, videoTranscoding: false })], ["plafond nul", rights({ maxBitrate: 0, videoTranscoding: false })],
];

/** Les fichiers du banc : MPEG-2 en MKV, AC3 5.1 en MKV, H.264 à 8 Mb/s — et une source sans rien. */
const SOURCES: Array<[string, MediaSource]> = JSON.parse(JSON.stringify([
  ["mpeg2", { Bitrate: 2_200_000, MediaStreams: [{ Type: "Video", Index: 0, Codec: "mpeg2video", Width: 640, Height: 360 }, { Type: "Audio", Index: 1, Codec: "aac", Channels: 2 }] }],
  ["ac3", { MediaStreams: [{ Type: "Video", Index: 0, Codec: "h264" }, { Type: "Audio", Index: 1, Codec: "ac3", Channels: 6 }], DefaultAudioStreamIndex: 1 }],
  ["lourde", { Bitrate: 8_200_000, MediaStreams: [{ Type: "Video", Codec: "h264", Height: 720, BitRate: 8_000_000 }] }],
  ["débit de piste seul", { MediaStreams: [{ Type: "Audio", Codec: "aac", BitRate: 9e6 }, { Type: "Video", Codec: "hevc", Height: 2160, Width: 3840, BitRate: 30_000_000 }] }],
  ["conteneur à zéro", { Bitrate: 0, MediaStreams: [{ Type: "Video", Codec: "h264", BitRate: 8_000_000 }] }],
  ["vide", {}],
])) as Array<[string, MediaSource]>;

const TRANSCODE = "MediaSourceId=abc&VideoCodec=h264&AudioCodec=aac&TranscodingMaxAudioChannels=2&TranscodeReasons=ContainerNotSupported";
/** Ce que Jellyfin rend (`TranscodingUrl`) : la casse, les `/` de tête, les doublons, l'encodage, un second `?`. */
const PATHS: Array<string | null> = [
  null, "", `/videos/abc/master.m3u8?${TRANSCODE}`, `videos/abc/master.m3u8?${TRANSCODE}`, `///Videos/abc/main.m3u8?${TRANSCODE}&AllowVideoStreamCopy=false`,
  "/videos/abc/master.m3u8", "/videos/abc/master.m3u8?", "/videos/abc/master.m3u8?VideoCodec=h264&VideoCodec=copy&AudioCodec=copy",
  "/videos/abc/master.m3u8?videocodec=copy&VideoCodec=h264&audiocodec=ac3%2Caac&TranscodingMaxAudioChannels=6", "/videos/abc/master.m3u8?VideoCodec=hevc%2Ch264&AudioCodec=aac+,+ac3",
  "/videos/abc/stream.mkv?St%61tic=true", "/videos/abc/stream.mkv?Static=true?VideoCodec=h264", "/videos/abc/stream?static=TRUE&__proto__=x", "/videos/abc/master.m3u8?__proto__=x&AllowAudioStreamCopy=false",
  "/Items/abc/PlaybackInfo?VideoCodec=h264", "?Static=true", "/audio/abc/universal?AudioCodec=mp3&MaxAudioChannels=2", "/videos/abc/master.m3u8?VideoCodec=%zz&AudioBitrate=100%",
  "/videos/abc/hls1/main/0.ts?VideoCodec=h264,mpeg2video&AudioCodec=aac,ac3&MaxWidth=320&=x&&novalue", "/videos/abc/master.m3u8?SubtitleStreamIndex=2&SubtitleMethod=Encode&VideoCodec=copy",
];

interface NegotiatedInput { rights?: PlaybackRights; source: MediaSource; directPlay: boolean; transcodingPath: string | null }
const NEGOTIATED: ParityInput<NegotiatedInput>[] = [];
PATHS.forEach((transcodingPath, p) => {
  RIGHTS.forEach(([rightsLabel, value], r) => {
    const [sourceLabel, source] = SOURCES[(p + r) % 3];
    const directPlay = (p + r) % 7 === 0;
    NEGOTIATED.push({ name: `${rightsLabel} · ${sourceLabel} · ${directPlay ? "tel quel" : "négocié"} · ${JSON.stringify(transcodingPath)}`, input: { rights: value, source, directPlay, transcodingPath } });
  });
  NEGOTIATED.push({ name: `droits inconnus · ${JSON.stringify(transcodingPath)}`, input: { source: SOURCES[0][1], directPlay: false, transcodingPath } });
});

const BASE = "https://tentacle.test/api/jellyfin";
/** Les URL qu'un lecteur fabrique : fichier tel quel, palier, audio — et ce qui n'est pas un flux. */
const URLS = [
  `${BASE}/Videos/abc/stream?Static=true`, `${BASE}/Videos/abc/stream.mkv?static=true&MediaSourceId=abc`, `${BASE}/Videos/abc/stream`,
  `${BASE}/Videos/abc/master.m3u8?VideoCodec=hevc,h264&AudioCodec=aac&AllowVideoStreamCopy=false&VideoBitrate=1800000`,
  `${BASE}/videos/abc/master.m3u8?VideoCodec=hevc,h264&AudioCodec=aac,ac3&TranscodingMaxAudioChannels=6`, `${BASE}/VIDEOS/abc/main.m3u8?VideoCodec=copy&AudioCodec=copy`,
  `${BASE}/Audio/abc/universal?AudioCodec=mp3`, `${BASE}/audio/abc/stream.mp3?static=true`, `https://x.test/audio/y/Videos/abc/stream?Static=true`,
  `https://x.test/videos/y/audio/abc/universal`, `${BASE}/Items/abc/Images/Primary`, `${BASE}/Videos`, "", "Videos/abc/stream?Static=true", "/Videos/abc/stream?Static=true",
  `${BASE}/Videos/abc/stream?Static=true?x=1`, `${BASE}/Vidéos/abc/stream?Static=true`, `${BASE}/Videos/abc/master.m3u8?MaxHeight=240&VideoCodec=h264`,
  `${BASE}/Videos/abc/Trickplay/320/0.jpg`, `${BASE}/é😀/Videos/abc/stream?Static=true`,
];
type MaybeSource = MediaSource | null | undefined;
const URL_SOURCES: Array<[string, MaybeSource]> = [...SOURCES, ["null", null], ["absente", undefined]];
const BUILT: ParityInput<{ rights: PlaybackRights; url: string; source: MaybeSource }>[] = [];
URLS.forEach((url, u) => {
  RIGHTS.forEach(([rightsLabel, value], r) => {
    const [sourceLabel, source] = URL_SOURCES[(u + r * 3) % URL_SOURCES.length];
    BUILT.push({ name: `${rightsLabel} · ${sourceLabel} · ${url}`, input: { rights: value, url, source } });
  });
});

const UPFRONT: ParityInput<{ rights: PlaybackRights; source: MaybeSource }>[] = [];
for (const [rightsLabel, value] of RIGHTS) {
  for (const [sourceLabel, source] of URL_SOURCES) UPFRONT.push({ name: `${rightsLabel} · ${sourceLabel}`, input: { rights: value, source } });
}

const REQUESTED: Array<number | undefined> = [undefined, 0, 1_000_000, 2_000_000, 8_000_000, -5, 1_999_999.5];
const BITRATE: ParityInput<{ requested?: number; rights?: PlaybackRights }>[] = [];
for (const requested of REQUESTED) {
  for (const [label, value] of [["droits inconnus", undefined], ...RIGHTS] as Array<[string, PlaybackRights | undefined]>) {
    BITRATE.push({ name: `${requested ?? "originale"} · ${label}`, input: { requested, rights: value } });
  }
}

describe("verdict des droits de lecture — parité", () => {
  parityCases("playback/device.rightsBitrate.cases.json", BITRATE, ({ requested, rights: value }) => rightsBitrate(requested, value) ?? null);

  parityCases("playback/device.rightsNegotiated.cases.json", NEGOTIATED, ({ rights: value, source, directPlay, transcodingPath }) =>
    negotiatedRefusal(value, source, directPlay, transcodingPath));

  parityCases("playback/device.rightsBuiltUrl.cases.json", BUILT, ({ rights: value, url, source }) => builtUrlRefusal(value, url, source));

  parityCases("playback/device.rightsUpfront.cases.json", UPFRONT, ({ rights: value, source }) => upfrontRefusal(value, source));
});
