/**
 * Parité des droits de lecture avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/rights{,_query,_stream}.rs`) :
 * la requête lue sans casse, ce que demande une URL de flux, le refus —
 * cas communs `core/parity/playback/device.rights*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  FULL_PLAYBACK_RIGHTS, NO_CONVERSION, PLAYBACK_REFUSALS, isPlaybackRefusal, mayRequestQualityTier, playbackRefusal, queryParam,
  streamConversions, type ConversionSource, type PlaybackRights, type StreamConversions,
} from "./playbackRights";

type Query = Record<string, string | null>;
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** Les fichiers du banc (Jellyfin jetable), puis les sources de bord. */
const video = (Codec: string, extra: object = {}) => ({ Type: "Video", Index: 0, Codec, Width: 640, Height: 360, BitRate: 600_000, ...extra });
const aac = { Type: "Audio", Index: 1, Codec: "aac", Channels: 2, BitRate: 128_000 };
const ac3 = { Type: "Audio", Index: 1, Codec: "ac3", Channels: 6, BitRate: 384_000 };
const SOURCES: Array<[string, ConversionSource | null]> = json([
  ["inconnue", null],
  ["h264 + aac", { MediaStreams: [video("h264"), aac], DefaultAudioStreamIndex: 1 }],
  ["mpeg2 + aac", { MediaStreams: [video("mpeg2video", { BitRate: 2_000_000 }), aac] }],
  ["h264 + ac3 5.1 + aac", { MediaStreams: [video("h264"), ac3, { ...aac, Index: 2 }], DefaultAudioStreamIndex: 1 }],
  ["par défaut la 2", { MediaStreams: [video("H264"), ac3, { ...aac, Index: 2 }], DefaultAudioStreamIndex: 2 }],
  ["sans pistes", {}],
  ["pistes null", { MediaStreams: null, DefaultAudioStreamIndex: null }],
  ["pistes vides", { MediaStreams: [] }],
  ["son seul, sans index", { MediaStreams: [{ Type: "Audio", Codec: "flac" }] }],
  ["index null en second", { MediaStreams: [video("hevc", { Width: 3840, Height: 2160 }), aac, { Type: "Audio", Index: null, Codec: "dts", Channels: 6, BitRate: 1_536_000 }] }],
  ["index absent en second", { MediaStreams: [video("hevc"), aac, { Type: "Audio", Codec: "dts", Channels: 6 }] }],
  ["valeurs nulles", { MediaStreams: [video("h264", { Width: 0, Height: 0, BitRate: 0 }), { ...ac3, Channels: 0, BitRate: 0 }] }],
  ["sans codec", { MediaStreams: [{ Type: "Video", Index: 0 }, { Type: "Audio", Index: 1 }, { Type: "audio", Index: 2, Codec: "aac" }] }],
  ["lourde", { MediaStreams: [video("h264", { Width: 1280, Height: 720, BitRate: 8_000_000 }), { ...ac3, Channels: 8, BitRate: 640_000 }] }],
]) as Array<[string, ConversionSource | null]>;

const HLS: Query = { VideoCodec: "h264,hevc", AudioCodec: "aac", TranscodingMaxAudioChannels: "2" };
/** Les requêtes : chaque paramètre que la règle lit, sa casse, ses valeurs de bord (`Number("")` vaut 0). */
const QUERIES: Query[] = [
  {}, { Static: "true" }, { static: "TRUE" }, { Static: "false" }, { static: null, STATIC: "true" }, { Static: "false", static: "true" }, HLS,
  { ...HLS, VideoCodec: "copy" }, { ...HLS, VideoCodec: " COPY , h264" }, { ...HLS, AllowVideoStreamCopy: "false" }, { allowvideostreamcopy: "FALSE" },
  { ...HLS, MaxHeight: "240" }, { MaxWidth: "320" }, { MaxWidth: "" }, { MaxHeight: "abc" }, { MaxHeight: "0x100" }, { MaxWidth: "1e2" }, { MaxWidth: " 640 " },
  { ...HLS, videobitrate: "300000" }, { ...HLS, VideoBitrate: "139616000", MaxHeight: "2160" }, { VideoBitrate: "599999.5" },
  { ...HLS, SubtitleStreamIndex: "3", SubtitleMethod: "Encode" }, { SubtitleStreamIndex: "-1", SubtitleMethod: "encode" },
  { SubtitleStreamIndex: "", SubtitleMethod: "ENCODE" }, { ...HLS, SubtitleStreamIndex: "3", SubtitleMethod: "Hls" }, { SubtitleMethod: "Encode" },
  { ...HLS, AudioCodec: "aac,ac3" }, { ...HLS, AudioCodec: "aac,ac3", TranscodingMaxAudioChannels: "6" }, { ...HLS, AudioStreamIndex: "2" },
  { AudioStreamIndex: "9", AudioCodec: "ac3" }, { AudioStreamIndex: "x", AudioCodec: "aac" },
  { ...HLS, AudioCodec: "aac,ac3", TranscodingMaxAudioChannels: "6", AudioBitrate: "192000" }, { ...HLS, AllowAudioStreamCopy: "false" },
  { EnableAutoStreamCopy: "False" }, { MaxAudioChannels: "2", AudioChannels: "6" }, { AudioChannels: "1", TranscodingMaxAudioChannels: "8" },
  { AudioCodec: "copy" }, { AudioCodec: "" }, { AudioCodec: " , " }, { VideoCodec: null, videocodec: "mpeg2video" }, { AudioBitrate: "Infinity" },
  { AudioBitrate: "-1" }, { AudioCodec: "AAC, DTS", audiobitrate: "1e6" }, { VideoCodec: "hevc", MaxWidth: "0b1010000000" },
];

const PATHS = [
  "Videos/abc/stream", "Videos/abc/stream.mkv", "videos/ABC/STREAM.mp4", "Videos/abc/master.m3u8", "Videos/abc/main.m3u8", "Videos/abc/live.m3u8",
  "Videos/abc/hls1/main/0.ts", "Videos/abc/xyz/stream.mp4", "Videos/abc/xyz/hls1/main/0.ts", "Videos/abc/x/y/stream", "Videos//stream",
  "Videos/abc/Trickplay/320/0.jpg", "Videos/abc/streams", "Videos/abc/master_m3u8", "Videos/abc/masterXm3u8", "Videos/abc/hls1", "Videos/abc/hls1/",
  "/Videos/abc/stream", "Audio/abc/universal", "audio/abc/stream.mp3", "Audio/abc", "Audio//x", "Audio/abc/", "Items/abc/PlaybackInfo", "", "Videos",
  "Videos/", "Videos/abc/", "xVideos/abc/stream", "Vidéos/abc/stream", "Videos/a b/stream", "Videos/abc/sub/master.m3u8", "Videos/abc/stream/extra",
  "Videos/é😀/Main.M3U8", "AUDIO/é/x",
];

interface StreamInput { path: string; query: Query; source: ConversionSource | null }
const STREAM_INPUTS: ParityInput<StreamInput>[] = [];
const addStream = (path: string, query: Query, [label, source]: [string, ConversionSource | null]) =>
  STREAM_INPUTS.push({ name: `${path} · ${JSON.stringify(query)} · ${label}`, input: { path, query, source } });
// Chaque chemin, sur une source connue, face au fichier tel quel et à un HLS.
for (const path of PATHS) for (const query of [{}, { Static: "true" }, HLS]) addStream(path, query, SOURCES[1]);
// Chaque requête face aux sources, à tour de rôle, sur un flux vidéo ; puis sur un flux audio.
QUERIES.forEach((query, q) => {
  SOURCES.forEach((source, s) => {
    if ((q + s) % 2 === 0) addStream("Videos/abc/master.m3u8", query, source);
  });
  addStream("Audio/abc/universal", query, SOURCES[(q % 5) + 1]);
});

const RIGHTS: PlaybackRights[] = [];
for (let bits = 0; bits < 16; bits++) {
  RIGHTS.push({
    mediaPlayback: (bits & 1) !== 0, videoTranscoding: (bits & 2) !== 0, audioTranscoding: (bits & 4) !== 0, remuxing: (bits & 8) !== 0,
    maxBitrate: bits % 3 === 0 ? 2_000_000 : null,
  });
}
const CONVERSIONS: Array<StreamConversions | null> = [null];
for (let bits = 0; bits < 8; bits++) CONVERSIONS.push({ video: (bits & 1) !== 0, audio: (bits & 2) !== 0, container: (bits & 4) !== 0 });
const REFUSAL_INPUTS: ParityInput<{ rights: PlaybackRights; conversions: StreamConversions | null }>[] = [];
for (const rights of RIGHTS) {
  for (const conversions of CONVERSIONS) REFUSAL_INPUTS.push({ name: `${JSON.stringify(rights)} · ${JSON.stringify(conversions)}`, input: { rights, conversions } });
}

const PARAM_QUERIES: Query[] = [
  {}, { Static: "true" }, { static: "TRUE", Static: "false" }, { STATIC: null, static: "x" }, { MaxWidth: "" }, { a: "1", A: "2" }, { A: "2", a: "1" },
  { "ÀB": "accent" }, { "İ": "point" }, { Static: null }, { "1": "un", b: "deux", "0": "zéro" }, { "ΣΑΣ": "sigma" },
];
const PARAM_NAMES = ["static", "Static", "STATIC", "maxwidth", "absent", "a", "A", "àb", "i̇", "1", "0", "σας", ""];
const PARAM_INPUTS: ParityInput<{ query: Query; name: string }>[] = PARAM_QUERIES.flatMap((query) =>
  PARAM_NAMES.map((name) => ({ name: `${JSON.stringify(query)} · ${JSON.stringify(name)}`, input: { query, name } })));

const CODES: unknown[] = ["playback_not_allowed", "conversion_not_allowed", "PLAYBACK_NOT_ALLOWED", "conversion_not_allowed ", "", null, 0, true, {}, ["playback_not_allowed"]];

describe("droits de lecture — parité", () => {
  parityCases("playback/device.rightsQueryParam.cases.json", PARAM_INPUTS, ({ query, name }) => queryParam(query, name));

  parityCases("playback/device.rightsStream.cases.json", STREAM_INPUTS, ({ path, query, source }) => streamConversions(path, query, source));

  parityCases("playback/device.rightsRefusal.cases.json", REFUSAL_INPUTS, ({ rights, conversions }) => ({
    refusal: playbackRefusal(rights, conversions),
    mayRequestTier: mayRequestQualityTier(rights),
  }));

  parityCases("playback/device.rightsCodes.cases.json", CODES.map((code) => ({ name: `code ${JSON.stringify(code)}`, input: code })), (code) => ({
    isRefusal: isPlaybackRefusal(code),
    refusals: [...PLAYBACK_REFUSALS],
    fullRights: FULL_PLAYBACK_RIGHTS,
    noConversion: NO_CONVERSION,
  }));
});
