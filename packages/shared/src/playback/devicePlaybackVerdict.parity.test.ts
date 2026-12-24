/**
 * Parité des règles qui lisent le profil de l'APPAREIL avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/`) : l'image décodée en
 * matériel (`deviceVideoSupport.ts`), les moteurs d'après l'appareil
 * (`deviceEngines.ts`) et le verdict de lecture (`devicePlaybackVerdict.ts`) —
 * cas communs `core/parity/playback/device.*.cases.json`.
 *
 * Les appareils sont dits UNE fois (`device.profiles.cases.json`) : chaque cas
 * n'en porte que le nom, sinon le profil recopié pèserait des mégaoctets.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { deviceHdr, deviceReadsAudio, exoPlayerEngineFor, mpvEngineFor } from "./deviceEngines";
import { MATRIX_AUDIO, MATRIX_SUBTITLES, MATRIX_VIDEO } from "./deviceMatrix.fixtures";
import type { DeviceMediaProfile, VideoDecoderCaps } from "./deviceMediaProfile";
import {
  dolbyVisionProfile, normalizeVideoCodec, sourceFrameRate, transcodeMaxHeight, videoUnsupportedReason, type DeviceVideoSource,
} from "./deviceVideoSupport";
import {
  deviceAudioPath, devicePlaybackVerdict, normalizeAudioCodec, type AudioSourceInfo, type DevicePlaybackInput, type SubtitleSourceInfo,
} from "./devicePlaybackVerdict";
import { litePlaybackPolicy, type LitePlaybackPolicy } from "./litePlayback";
import { BCM7271_PROFILE as BCM, SHIELD_PRO_2019_PROFILE as SHIELD } from "./simulatedDeviceProfiles";

const decoder = (codec: string) => BCM.video.find((d) => d.codec === codec)!;
const editVideo = (edit: (d: VideoDecoderCaps) => VideoDecoderCaps): VideoDecoderCaps[] => BCM.video.map(edit);
const UHD_DISPLAY = { width: 3840, height: 2160, refreshRate: 60, maxWidth: 3840, maxHeight: 2160 };

/** Les appareils : les deux profils relevés ou simulés, et leurs variantes de bord. */
const DEVICES: DeviceMediaProfile[] = [
  BCM,
  SHIELD,
  { ...BCM, name: "h264-seul", video: [decoder("h264")], audio: { passthrough: [], decoded: ["aac", "mp3"], maxPcmChannels: 2 } },
  { ...BCM, name: "hevc-8-bits", video: editVideo((d) => (d.codec === "hevc" ? { ...d, tenBit: false, profiles: ["Main"] } : d)) },
  { ...BCM, name: "dolby-vision-5", hdr: { ...BCM.hdr, dolbyVisionProfiles: [5, 8] } },
  { ...BCM, name: "dolby-vision-8", hdr: { ...BCM.hdr, dolbyVisionProfiles: [8] } },
  {
    ...BCM, name: "av1-materiel", display: UHD_DISPLAY,
    video: [...BCM.video, { ...decoder("hevc"), codec: "av1", decoder: "c2.av1.decoder", profiles: ["Main"], maxLevel: 13 }],
  },
  {
    ...BCM, name: "decodeurs-1080p", display: UHD_DISPLAY,
    video: editVideo((d) => (d.codec === "hevc" || d.codec === "h264"
      ? { ...d, maxWidth: 1920, maxHeight: 1088, sizes: d.sizes.map((s) => (s.height > 1088 ? { ...s, maxFrameRate: 0 } : s)) }
      : d)),
  },
  { ...BCM, name: "sans-decodeur", video: [] },
  {
    ...BCM, name: "rien-de-declare", display: { ...BCM.display, height: 0 },
    video: editVideo((d) => ({ ...d, profiles: [], sizes: [], maxWidth: 0, maxHeight: 0, maxLevel: null })),
  },
  {
    ...SHIELD, name: "points-en-desordre",
    video: SHIELD.video.map((d) => (d.codec === "h264" ? {
      ...d, maxWidth: 4096, maxHeight: 2304, profiles: [" high", "MAIN", "Baseline"],
      sizes: [
        { width: 4096, height: 2160, maxFrameRate: 24 }, { width: 1920, height: 1080, maxFrameRate: 120 },
        { width: 3840, height: 2160, maxFrameRate: 30 }, { width: 1080, height: 1920, maxFrameRate: 48 }, { width: 1280, height: 720, maxFrameRate: 0 },
      ],
    } : d)),
  },
  { ...BCM, name: "sans-ffmpeg", audio: { passthrough: ["ac3"], decoded: ["aac", "ac3", "mp3"], maxPcmChannels: 2 } },
  { ...BCM, name: "sortie-coeur", audio: { passthrough: ["dts", "eac3"], decoded: ["aac"], maxPcmChannels: 2 } },
  { ...SHIELD, name: "sortie-hd", audio: { passthrough: ["dtshd", "eac3-joc", "truehd"], decoded: [], maxPcmChannels: 8 } },
  { ...BCM, name: "hevc-seul", video: [decoder("hevc")], display: { ...BCM.display, height: 720 } },
];
const DEVICE_BY_NAME = new Map(DEVICES.map((device) => [device.name, device]));
const device = (name: string) => DEVICE_BY_NAME.get(name)!;

const M = MATRIX_VIDEO;
const M4A = MATRIX_AUDIO["AAC 2.0"];
const H264 = M["H.264 1080p"];
const HEVC = M["HEVC 10 bits 4K"];
const UHD = { Width: 3840, Height: 2160 };

/** Les images : la matrice de la fiche, puis ce qui tranche (profil, profondeur, définition, cadence, Dolby Vision). */
const VIDEOS: DeviceVideoSource[] = ([
  ...Object.values(M),
  { ...H264, ...UHD }, { ...H264, ...UHD, RealFrameRate: 59.94 }, { ...H264, ...UHD, RealFrameRate: 30.5 }, { ...H264, ...UHD, RealFrameRate: 30.51 },
  { ...H264, Profile: "High 10", BitDepth: 10 }, { ...H264, Profile: "Constrained Baseline" }, { ...H264, Profile: "  HIGH  " },
  { ...H264, Profile: "High 4:4:4 Predictive" }, { ...H264, Profile: "" }, { ...H264, Profile: null }, { ...H264, Profile: "Format Range Maybe" },
  { ...H264, Codec: "AVC" }, { ...H264, Codec: "H.264" }, { ...H264, Codec: "avc1", BitDepth: null }, { ...H264, BitDepth: 10 },
  { ...H264, Width: 1920, Height: 1088 }, { ...H264, Width: 2560, Height: 1440 }, { ...H264, Width: 4096, Height: 2160 }, { ...H264, Width: 320, Height: 240 },
  { ...H264, Width: 1920, Height: undefined }, { ...H264, Width: 0, Height: 1080 }, { ...H264, Width: null, Height: null }, { ...H264, Width: 1080, Height: 1920 },
  { ...H264, RealFrameRate: 0, AverageFrameRate: 59.94 }, { ...H264, RealFrameRate: null, AverageFrameRate: 25 }, { ...H264, RealFrameRate: undefined },
  { ...H264, RealFrameRate: -24, AverageFrameRate: 50 }, { ...H264, RealFrameRate: 60.5 }, { ...H264, RealFrameRate: 60.51 }, { ...H264, RealFrameRate: 120 },
  { ...H264, RealFrameRate: undefined, AverageFrameRate: 0 }, { ...H264, RealFrameRate: 119.88, ...UHD },
  { ...HEVC, Codec: "h265" }, { ...HEVC, Codec: "HVC1" }, { ...HEVC, Codec: "hev1" }, { ...HEVC, Codec: "dvhe" }, { ...HEVC, Codec: "dvh1" },
  { ...HEVC, Profile: "Rext", BitDepth: 12 }, { ...HEVC, Profile: "Main Still Picture", BitDepth: 8 }, { ...HEVC, Width: 7680, Height: 4320 },
  { ...HEVC, RealFrameRate: 50, Width: 1920, Height: 1080 }, { ...HEVC, RealFrameRate: 60, BitDepth: 12 }, { ...HEVC, BitDepth: 8, Profile: "Main 10" },
  { ...M["DV P8 4K"], DvBlSignalCompatibilityId: 0 }, { ...M["DV P8 4K"], DvBlSignalCompatibilityId: 4 }, { ...M["DV P8 4K"], DvBlSignalCompatibilityId: null },
  { ...M["DV P5 4K"], DvProfile: undefined, DvBlSignalCompatibilityId: undefined }, { ...M["DV P5 4K"], DvProfile: 0, VideoRangeType: "dovi" },
  { ...M["DV P5 4K"], DvProfile: null, VideoRangeType: 5 }, { ...M["DV P5 4K"], DvProfile: -1, VideoRangeType: "DOVIWithHDR10" },
  { ...M["DV P7 4K"], DvBlSignalCompatibilityId: 0 }, { ...M["DV P5 4K"], DvProfile: 4, DvBlSignalCompatibilityId: 2 }, { ...HEVC, VideoRangeType: 7 },
  { ...M["AV1 4K"], DvProfile: 10, DvBlSignalCompatibilityId: 0, VideoRangeType: "DOVI" }, { ...M["AV1 4K"], Codec: "AV01", BitDepth: 8, Width: 1920, Height: 1080 },
  { ...M["AV1 4K"], Profile: "High" }, { ...M["VP9 4K"], Profile: "Profile 2", BitDepth: 10, VideoRangeType: "HDR10" }, { ...M["VP9 4K"], Profile: "profile 1" },
  { Codec: "mpeg2video", Profile: "Main", Width: 1920, Height: 1080, RealFrameRate: 25 }, { Codec: "MPEG2", Profile: "Simple", Width: 720, Height: 576, AverageFrameRate: 25 },
  { Codec: "mpeg2video", Profile: "High", Width: 3840, Height: 2160 }, { Codec: "vc-1", Width: 1920, Height: 1080, RealFrameRate: 23.976 }, { Codec: "WVC1", Profile: "Advanced" },
  { Codec: "mpeg4", Width: 720, Height: 480 }, { Codec: "vp8", Width: 1280, Height: 720, RealFrameRate: 30 }, { Codec: "" }, { Codec: null }, {}, { Codec: "theora", Height: 2160 },
] as unknown[]).map((video) => JSON.parse(JSON.stringify(video)) as DeviceVideoSource);

interface VideoInput { profile: string; video: DeviceVideoSource }
const VIDEO_INPUTS: ParityInput<VideoInput>[] = [];
VIDEOS.forEach((video, videoIndex) => {
  DEVICES.forEach((profile, deviceIndex) => {
    // Les deux appareils réels face à tout ; les variantes à tour de rôle.
    if (deviceIndex >= 2 && (videoIndex + deviceIndex) % 3 !== 0) return;
    VIDEO_INPUTS.push({ name: `${profile.name} · ${JSON.stringify(video)}`, input: { profile: profile.name, video } });
  });
});

/** Les sons qu'un appareil lit ou non : décodés, reçus tels quels, casse comprise. */
const READ_CODECS = ["aac", "AC3", "eac3", "dts", "DTS", "truehd", "TrueHD", "dtshd", "eac3-joc", "flac", "opus", "mp3", "vorbis", "pcm_s16le", "", "dca", "mlp"];
const READ_INPUTS: ParityInput<{ profile: string; codec: string }>[] = DEVICES.flatMap((profile) =>
  READ_CODECS.map((codec) => ({ name: `${profile.name} · ${JSON.stringify(codec)}`, input: { profile: profile.name, codec } })));

const jsonList = <T>(values: unknown[]): T[] => values.map((value) => (value === undefined ? undefined : JSON.parse(JSON.stringify(value))) as T);

/** Les sons : la matrice, puis ce qui départage la sortie (Atmos, DTS-HD), le décodage, la conversion, et le budget Lite. */
const AUDIOS = jsonList<AudioSourceInfo | null | undefined>([
  ...Object.values(MATRIX_AUDIO), undefined, null, {}, { Codec: "" }, { Codec: null, Profile: "Dolby Atmos" },
  { Codec: "eac3", Channels: 6 }, { Codec: "eac3", DisplayTitle: "English - Dolby Digital+ - 5.1 JOC" }, { Codec: "E-AC-3", Profile: "ATMOS" }, { Codec: "ec-3" },
  { Codec: "dts", Profile: "DTS", Channels: 6 }, { Codec: "DCA", Profile: "DTS-HD HRA", Channels: 8 }, { Codec: "dts", DisplayTitle: "DTS:X 7.1" },
  { Codec: "dts-hd", Profile: "MA" }, { Codec: "dts", Profile: "Mama" }, { Codec: "dts", Profile: "DTS-HD MA", Channels: 2, SampleRate: 48_000 },
  { Codec: "truehd", Channels: 2 }, { Codec: "mlp", Channels: 6, SampleRate: 96_000 }, { Codec: "truehd", Channels: 8, SampleRate: 192_000 }, { Codec: "TrueHD" },
  { Codec: "flac", Channels: 2 }, { Codec: "flac", Channels: 8, SampleRate: 192_000 }, { Codec: "opus", Channels: 6 }, { Codec: "mp3" }, { Codec: "vorbis" },
  { Codec: "pcm_s24le", Channels: 2 }, { Codec: "wmapro", Channels: 6 }, { Codec: "AAC", Profile: "HE-AAC", Channels: 6 }, { Codec: "ac3", Profile: "Dolby Atmos" },
]);

/** Les sous-titres : texte, image (les cinq noms, casse comprise), embarqué ou d'un fichier à part. */
const SUBTITLES = jsonList<SubtitleSourceInfo | null | undefined>([
  undefined, ...Object.values(MATRIX_SUBTITLES), null, { Codec: "pgssub", IsExternal: true }, { Codec: "subrip", IsExternal: true }, { Codec: "dvdsub" },
  { Codec: "DVBSUB", IsExternal: false }, { Codec: "hdmv_pgs_subtitle" }, { Codec: "Pgs", IsExternal: null }, { Codec: "pgs2" }, { Codec: " pgs" },
  { Codec: "", IsExternal: true }, { Codec: null }, { Codec: "webvtt" }, {},
]);

const LITES: Array<LitePlaybackPolicy | null | undefined> = [
  undefined, litePlaybackPolicy("lite"), null, { directPlayMaxBitrate: 20_000_000, audioDecodeBudget: 30 }, litePlaybackPolicy("lite"), { directPlayMaxBitrate: 0, audioDecodeBudget: 0 },
];
const BITRATES: Array<number | null | undefined> = [undefined, 72_000_000, 20_000_000, null, 50_000_000, 50_000_001, 0, 80_000_000, 20_000_001];

type VerdictInput = Omit<DevicePlaybackInput, "profile"> & { profile: string };
const VERDICT_INPUTS: ParityInput<VerdictInput>[] = [];
/** Un nom court (l'entrée entière doublerait le fichier) : le rang, l'appareil, puis ce qui est lu. */
const addVerdict = (input: VerdictInput) => {
  const { profile, video, audio, subtitle, lite, videoBitrate } = input;
  const read = [video ? `${video.Codec} ${video.Height ?? ""}` : "sans image", audio?.Codec ?? "sans son", subtitle?.Codec ?? "sans sous-titre"];
  const mode = lite ? `Lite ${lite.directPlayMaxBitrate}/${lite.audioDecodeBudget} à ${videoBitrate ?? "?"} b/s` : "normal";
  VERDICT_INPUTS.push({ name: `#${VERDICT_INPUTS.length} ${profile} · ${read.join(" · ")} · ${mode}`, input });
};
const pick = <T,>(list: T[], index: number): T => list[index % list.length];
// Chaque image (et « sans image ») face aux appareils : les deux réels toujours, les variantes à tour de rôle ; le reste tourne.
[undefined, null, ...VIDEOS].forEach((video, v) => {
  DEVICES.forEach((profile, d) => {
    if (d >= 2 && (v + d) % 8 !== 0) return;
    addVerdict({
      profile: profile.name, video, audio: pick(AUDIOS, v * 7 + d * 3), subtitle: pick(SUBTITLES, v + d * 5),
      lite: pick(LITES, v + d), videoBitrate: pick(BITRATES, v * 3 + d),
    });
  });
});
// Chaque son face aux appareils, sur une image lisible : la sortie, le décodage, la conversion — et le budget Lite.
AUDIOS.forEach((audio, a) => {
  DEVICES.forEach((profile, d) => {
    if ((a + d) % 5 !== 0) return;
    addVerdict({ profile: profile.name, video: pick([M["HDR10 4K"], H264, undefined], a + d), audio, subtitle: pick(SUBTITLES, a), lite: pick(LITES, a + d + 1) });
  });
});
// Chaque sous-titre dans les quatre situations : lecture directe, son converti, image réencodée, appareil qui refuse.
SUBTITLES.forEach((subtitle) => {
  addVerdict({ profile: BCM.name, video: H264, audio: M4A, subtitle });
  addVerdict({ profile: "sans-ffmpeg", video: H264, audio: MATRIX_AUDIO["DTS-HD MA"], subtitle });
  addVerdict({ profile: BCM.name, video: M["AV1 4K"], audio: M4A, subtitle });
  addVerdict({ profile: "sans-decodeur", video: H264, subtitle });
});
// Le plafond Lite : chaque débit face à chaque politique, sur une image lisible et sur l'AV1.
BITRATES.forEach((videoBitrate) => {
  [...new Set(LITES)].forEach((lite) => {
    addVerdict({ profile: BCM.name, video: M["HDR10 4K"], audio: MATRIX_AUDIO["E-AC3 Atmos"], lite, videoBitrate });
    addVerdict({ profile: SHIELD.name, video: M["AV1 4K"], audio: MATRIX_AUDIO["TrueHD Atmos"], lite, videoBitrate });
  });
});

/** Le chemin du son seul : chaque son face à chaque appareil. */
const AUDIO_PATH_INPUTS: ParityInput<{ profile: string; audio: AudioSourceInfo | null | undefined }>[] = DEVICES.flatMap((profile) =>
  AUDIOS.map((audio) => ({ name: `${profile.name} · ${JSON.stringify(audio) ?? "sans piste"}`, input: { profile: profile.name, audio } })));

describe("appareil — parité", () => {
  parityCases("playback/device.profiles.cases.json", DEVICES.map((profile) => ({ name: profile.name, input: profile.name })), (name) => device(name));

  parityCases("playback/device.videoSupport.cases.json", VIDEO_INPUTS, ({ profile, video }) => ({
    codec: normalizeVideoCodec(video.Codec),
    reason: videoUnsupportedReason(device(profile), video),
    maxHeight: transcodeMaxHeight(device(profile), video),
    frameRate: sourceFrameRate(video),
    dolbyVision: dolbyVisionProfile(video),
  }));

  parityCases(
    "playback/device.engines.cases.json",
    [{ name: "sans profil", input: null }, ...DEVICES.map((profile) => ({ name: profile.name, input: profile.name }))] as ParityInput<string | null>[],
    (name) => {
      const profile = name === null ? null : device(name);
      return { exo: exoPlayerEngineFor(profile), mpv: mpvEngineFor(profile), hdr: profile ? deviceHdr(profile) : null };
    },
  );

  parityCases("playback/device.readsAudio.cases.json", READ_INPUTS, ({ profile, codec }) => deviceReadsAudio(device(profile), codec));

  parityCases("playback/device.audioPath.cases.json", AUDIO_PATH_INPUTS, ({ profile, audio }) => ({
    path: deviceAudioPath(device(profile), audio),
    codec: normalizeAudioCodec(audio?.Codec),
  }));

  parityCases("playback/device.verdict.cases.json", VERDICT_INPUTS, (input) => devicePlaybackVerdict({ ...input, profile: device(input.profile) }));
});
