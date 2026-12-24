/**
 * Parité des URL de flux que le client fabrique avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/url/{stream_url,query}.rs`) :
 * `buildStreamUrl`, `buildHlsUrl`, `buildSubtitleUrl` — ordre des paramètres
 * et encodage à l'octet près — et leur primitive `encodeURIComponent`.
 *
 * `resolveMediaUrl` reste à l'appelant : ici, l'identité.
 */
import { describe } from "vitest";
import {
  AVPLAYER_ENGINE, BCM7271_PROFILE, EXOPLAYER_ENGINE, MPV_ENGINE, SAFE_FALLBACK_ENGINE, exoPlayerEngineFor,
  type AudioSource, type EngineCapabilities,
} from "@tentacle-tv/shared";
import { buildHlsUrl, buildStreamUrl, buildSubtitleUrl, type StreamUrlOptions } from "./urlBuilder";

import { parityCases } from "@tentacle-tv/core/parity";

interface Context { baseUrl: string; deviceId: string; accessToken: string | null; useCredentials: boolean }
interface StreamInput { context: Context; itemId: string; options?: StreamUrlOptions }

const CONTEXTS: Context[] = [
  { baseUrl: "http://jf.test", deviceId: "dev", accessToken: "tok", useCredentials: false },
  { baseUrl: "", deviceId: "dev", accessToken: "tok", useCredentials: true },
  { baseUrl: "https://tv.example/api/jellyfin", deviceId: "d é&=+/", accessToken: null, useCredentials: false },
  { baseUrl: "http://jf.test", deviceId: "", accessToken: "t+k/=é ~'()*!", useCredentials: false },
];
const ITEMS = ["item", "a1b2c3d4e5f6", "it em/é?x"];
const DTS: AudioSource = { Codec: "dts", BitRate: 768_000, Channels: 6 };
const EAC3: AudioSource = { Codec: "eac3", BitRate: 640_000, Channels: 6 };
const BOX = exoPlayerEngineFor(BCM7271_PROFILE);

const STREAM_INPUTS: Array<{ name: string; input: StreamInput }> = [];
const stream = (name: string, options: StreamUrlOptions | undefined, context = CONTEXTS[0], itemId = "item") =>
  STREAM_INPUTS.push({ name, input: { context, itemId, options } });

// Les entrées des tests de `urlBuilder.test.ts` : les cas réels, dits en mots.
stream("sans options : lecture directe", undefined);
stream("options vides", {});
stream("palier 540p", { directPlay: false, maxBitrate: 2_528_000, maxHeight: 540 });
stream("palier 1080p", { directPlay: false, maxBitrate: 8_384_000, maxHeight: 1080 });
stream("repli codec : débit sans hauteur", { directPlay: false, maxBitrate: 8_000_000 });
stream("lecture directe d'une version", { directPlay: true, mediaSourceId: "ms" });
stream("mpv, palier 1080p, DTS copié", { directPlay: false, maxBitrate: 8_384_000, maxHeight: 1080, engine: MPV_ENGINE, sourceAudio: DTS });
stream("AVPlayer : fMP4, DTS converti", { directPlay: false, maxBitrate: 8_384_000, maxHeight: 1080, engine: AVPLAYER_ENGINE, sourceAudio: DTS });
stream("remux HLS : l'image copiée", { directPlay: false, useProgressiveRemux: false, engine: MPV_ENGINE, sourceAudio: DTS });
stream("AV1 sur la box : conversion en HEVC, 1080p pour l'écran", {
  directPlay: false, useProgressiveRemux: false, engine: BOX, transcodeReasons: ["VideoCodecNotSupported"], outputMaxHeight: 1080, sourceAudio: EAC3,
});
stream("remux HLS sans définition de sortie", { directPlay: false, useProgressiveRemux: false });
stream("palier : la définition de sortie est ignorée", { directPlay: false, maxBitrate: 2_528_000, maxHeight: 540, outputMaxHeight: 1080 });
stream("plafond de débit, piste 2", { directPlay: false, maxBitrate: 16_484_000, maxHeight: 1080, audioIndex: 2 });
stream("sous-titre incrusté sous palier", { directPlay: false, maxBitrate: 8_000_000, subtitleStreamIndex: 4 });
stream("repli après erreur", { directPlay: false, maxBitrate: 8_000_000, transcodeReasons: ["DirectPlayError"] });
stream("remux progressif", { directPlay: false });

/** La branche : lecture directe, remux progressif, remux HLS, palier. */
const BRANCHES: StreamUrlOptions[] = [
  {}, { directPlay: true }, { directPlay: null as unknown as undefined }, { directPlay: false }, { directPlay: false, useProgressiveRemux: true },
  { directPlay: false, useProgressiveRemux: false }, { maxBitrate: 8_384_000, maxHeight: 1080 }, { directPlay: true, maxBitrate: 2_528_000, maxHeight: 540 },
  { directPlay: false, maxBitrate: 4_384_000, maxHeight: 720, useProgressiveRemux: true }, { directPlay: false, maxBitrate: 0 },
  { directPlay: false, maxBitrate: 1_128_000, maxHeight: null as unknown as undefined }, { directPlay: false, maxBitrate: 3_000_000.5, maxHeight: 0 },
];
const MODIFIERS: StreamUrlOptions[] = [
  {}, { mediaSourceId: "ms" }, { mediaSourceId: "" }, { audioIndex: 0 }, { audioIndex: 3 }, { startTimeTicks: 0 }, { startTimeTicks: 1_234_567_890 },
  { subtitleStreamIndex: 4 }, { subtitleStreamIndex: 0, burnInSubtitle: true }, { subtitleStreamIndex: -1 }, { burnInSubtitle: true },
  { subtitleStreamIndex: 2, burnInSubtitle: false }, { playSessionId: "ps 1/é" }, { playSessionId: "" }, { transcodeReasons: [] },
  { transcodeReasons: ["DirectPlayError"] }, { transcodeReasons: ["VideoCodecNotSupported", "VideoCodecNotSupported", "AudioCodecNotSupported"] },
  { transcodeReasons: [""] }, { outputMaxHeight: 1080 }, { outputMaxHeight: 0 }, { outputMaxHeight: null }, { sourceVideoCodec: "hevc" },
  { audioIndex: 1, startTimeTicks: 5e9, subtitleStreamIndex: 3, playSessionId: "ps", mediaSourceId: "abc", burnInSubtitle: true },
];
const ENGINES: Array<EngineCapabilities | undefined> = [
  undefined, MPV_ENGINE, AVPLAYER_ENGINE, EXOPLAYER_ENGINE, SAFE_FALLBACK_ENGINE, BOX, { ...EXOPLAYER_ENGINE, engine: "exoplayer-eac3", audioOutput: "eac3" },
];
const AUDIOS: Array<AudioSource | null | undefined> = [
  undefined, null, DTS, EAC3, { Codec: "truehd", BitRate: 4_000_000, Channels: 8 }, { Codec: "aac", BitRate: 128_000, Channels: 2 },
  { Codec: "ac3", BitRate: 640_000, Channels: 6 }, { Codec: "dts", Channels: 8 },
];
// Chaque branche face à chaque retouche ; le moteur, la piste, le client et le titre à tour de rôle.
BRANCHES.forEach((branch, branchIndex) => {
  MODIFIERS.forEach((modifier, modifierIndex) => {
    const index = branchIndex * MODIFIERS.length + modifierIndex;
    const options = { ...branch, ...modifier, engine: ENGINES[index % ENGINES.length], sourceAudio: AUDIOS[index % AUDIOS.length] };
    stream(
      `${JSON.stringify(branch)} · ${JSON.stringify(modifier)} · ${options.engine?.engine ?? "repli sûr"} · ${JSON.stringify(options.sourceAudio)} · n° ${index}`,
      options, CONTEXTS[index % CONTEXTS.length], ITEMS[index % ITEMS.length],
    );
  });
});

const HLS_PARAMS: Array<Record<string, string>> = [
  {}, { StartTimeTicks: "5", api_key: "tok" }, { SubtitleStreamIndex: "3", SubtitleMethod: "Encode" }, { SubtitleMethod: "Hls" }, { SubtitleMethod: "encode" },
  { SegmentContainer: "mp4", VideoCodec: "hevc,h264" }, { SegmentContainer: "" },
  // Des clés déjà là : réécrites à leur place.
  { MinSegments: "9", BreakOnNonKeyFrames: "false", x: "1", RequireNonAnamorphic: "true", EnableSubtitlesInManifest: "false" },
  { "é è": "a&b=c d", x: "~!*'()", "+": "%", "a/b?c#d": " €😀" },
  { api_key: "tok", DeviceId: "dev", TranscodingMaxAudioChannels: "6", VideoCodec: "h264", AudioCodec: "aac", StartTimeTicks: "0", CopyTimestamps: "true" },
];
const HLS_INPUTS = HLS_PARAMS.map((params, index) => ({
  name: `paramètres n° ${index} : ${JSON.stringify(params)}`,
  input: { baseUrl: CONTEXTS[index % CONTEXTS.length].baseUrl, itemId: ITEMS[index % ITEMS.length], params },
}));

interface SubtitleInput { baseUrl: string; itemId: string; mediaSourceId: string; streamIndex: number; format: string; accessToken: string | null; useCredentials: boolean }
const SUBTITLE_INPUTS: Array<{ name: string; input: SubtitleInput }> = [];
[0, 3, 12, 2.5, -1].forEach((streamIndex, indexAt) => {
  ["vtt", "srt", "ass", ""].forEach((format, formatAt) => {
    [null, "tok", "t k&é"].forEach((accessToken, tokenAt) => {
      const index = (indexAt * 4 + formatAt) * 3 + tokenAt;
      const input = {
        baseUrl: CONTEXTS[index % CONTEXTS.length].baseUrl, itemId: ITEMS[index % ITEMS.length], mediaSourceId: ["ms", "a b"][index % 2],
        streamIndex, format, accessToken, useCredentials: index % 4 === 3,
      };
      SUBTITLE_INPUTS.push({ name: `piste ${streamIndex} · ${format} · jeton ${JSON.stringify(accessToken)} · n° ${index}`, input });
    });
  });
});

const TEXTS = [
  "", "abc", "hevc,h264", "a b&c=d/é", "-_.!~*'()Az09", " €", "😀+", "100%", "ligne\nsuivante\t", "\u0000\u007f",
  Array.from({ length: 95 }, (_, index) => String.fromCharCode(32 + index)).join(""), "été à Zoë — « ça »", "中文/日本語?한국어", "%2C déjà encodé",
];

describe("URL de flux fabriquées par le client — parité", () => {
  parityCases("playback/url.buildStreamUrl.cases.json", STREAM_INPUTS, ({ context, itemId, options }) =>
    buildStreamUrl({ ...context, resolveMediaUrl: (proxyUrl) => proxyUrl }, itemId, options));

  parityCases("playback/url.buildHlsUrl.cases.json", HLS_INPUTS, ({ baseUrl, itemId, params }) => {
    // La règle COMPLÈTE l'objet reçu : on en rend une copie, et l'ordre de ses clés.
    const completed = { ...params };
    const url = buildHlsUrl(baseUrl, itemId, completed, (proxyUrl) => proxyUrl);
    return { url, params: completed, order: Object.keys(completed) };
  });

  parityCases("playback/url.buildSubtitleUrl.cases.json", SUBTITLE_INPUTS, (input) =>
    buildSubtitleUrl(input.baseUrl, input.itemId, input.mediaSourceId, input.streamIndex, input.format, input.accessToken, input.useCredentials));

  parityCases("playback/url.jsEncodeUri.cases.json", TEXTS.map((text) => ({ name: JSON.stringify(text), input: text })), (text) => encodeURIComponent(text));
});
