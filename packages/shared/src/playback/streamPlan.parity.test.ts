/**
 * Parité du plan de flux avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/{engines,plan}/`) : moteurs, son
 * copié ou converti, plan, profils — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  AVPLAYER_ENGINE, EXOPLAYER_ENGINE, MPV_ENGINE, SAFE_FALLBACK_ENGINE, openWebEngine, readableRangeTypes, withHdr,
  type EngineCapabilities, type HdrSupport, type WebDecodeProbe,
} from "./engineCapabilities";
import { engineTranscodingProfiles } from "./engineProfiles";
import {
  audioCodecParam, audioCopyBitrate, keptAudioCopyBitrate, planStream, segmentAudioCodecs, segmentVideoCodecs,
  type AudioSource, type ServedAudioParams, type StreamPlanInput,
} from "./streamPlan";

const CEF: WebDecodeProbe = { h264: false, aac: false, av1: true, av1TenBit: true, opus: true, flac: true, mp3: true };

/** Les moteurs réels, et quelques moteurs de bord (conteneur, sortie, codecs en double). */
const ENGINES: EngineCapabilities[] = [
  MPV_ENGINE,
  AVPLAYER_ENGINE,
  withHdr(AVPLAYER_ENGINE, { dolbyVision: true }),
  EXOPLAYER_ENGINE,
  withHdr(EXOPLAYER_ENGINE, { dolbyVision: true, hdr10Plus: true, hlg: false }),
  SAFE_FALLBACK_ENGINE,
  openWebEngine(CEF)!,
  openWebEngine({ ...CEF, av1TenBit: false, opus: false })!,
  { ...EXOPLAYER_ENGINE, engine: "exoplayer-lite", audioOutput: "eac3" },
  { ...EXOPLAYER_ENGINE, engine: "sortie-inconnue", audioOutput: "dts" },
  { ...MPV_ENGINE, engine: "mpv-fmp4", segmentContainer: "mp4" },
  { ...MPV_ENGINE, engine: "mpv-stereo", maxAudioChannels: 2, audioCodecs: ["aac", "aac", "dts", "DTS", ""] },
  { ...SAFE_FALLBACK_ENGINE, engine: "muet", videoCodecs: [], audioCodecs: [] },
];

const AUDIOS: Array<AudioSource | null | undefined> = [
  undefined,
  null,
  { Codec: "dts", BitRate: 768_000, Channels: 6 },
  { Codec: "dts", Channels: 6 },
  { Codec: "DTS", BitRate: 1_536_000, Channels: 8 },
  { Codec: "truehd", BitRate: 4_000_000, Channels: 8 },
  { Codec: "truehd" },
  { Codec: "ac3", BitRate: 640_000, Channels: 6 },
  { Codec: "eac3", BitRate: 768_000, Channels: 6 },
  { Codec: "aac", BitRate: 128_000, Channels: 2 },
  { Codec: "aac", BitRate: 256_000, Channels: 8 },
  { Codec: "flac", BitRate: 0, Channels: 2 },
  { Codec: "opus", BitRate: -1, Channels: 6 },
  { Codec: "vorbis", BitRate: 192_000 },
  { Codec: "pcm_s24le", Channels: 2 },
  { Codec: "mp3", BitRate: 320_000.5, Channels: 2 },
  { Codec: "", BitRate: 640_000, Channels: 6 },
  { Codec: "wmapro", BitRate: 440_000, Channels: 6 },
] as Array<AudioSource | null | undefined>;

type Tier = Pick<StreamPlanInput, "tier" | "outputMaxHeight">;
const MAIN_TIERS: Tier[] = [{ tier: null }, { tier: { totalBitrate: 8_384_000, height: 1080 } }, { tier: { totalBitrate: 2_528_000, height: 540 } }];
const TIER_SWEEP: Tier[] = [
  { tier: null, outputMaxHeight: 1080 },
  { tier: null, outputMaxHeight: 2160 },
  { tier: null, outputMaxHeight: 0 },
  { tier: null, outputMaxHeight: -720 },
  { tier: null, outputMaxHeight: 800 },
  { tier: { totalBitrate: 20_384_000, height: 1080 } },
  { tier: { totalBitrate: 4_384_000, height: 720 } },
  { tier: { totalBitrate: 2_528_000, height: 540 }, outputMaxHeight: 1080 },
  { tier: { totalBitrate: 1_128_000, height: 360 } },
  { tier: { totalBitrate: 8_000_000 } },
  { tier: { totalBitrate: 8_000_000, height: null } },
  { tier: { totalBitrate: 6_000_000, height: 0 } },
  { tier: { totalBitrate: 200_000, height: 360 } },
  { tier: { totalBitrate: 3_000_000.5, height: 480 } },
  { tier: { totalBitrate: 40_000_000, height: 2160 } },
];

const audioName = (audio: AudioSource | null | undefined) => (audio === undefined ? "sans piste" : JSON.stringify(audio));

const PLAN_INPUTS: ParityInput<StreamPlanInput>[] = [];
// Chaque moteur face à chaque piste, les paliers à tour de rôle (le fichier de cas reste lisible).
ENGINES.forEach((engine, engineIndex) => {
  AUDIOS.forEach((audio, audioIndex) => {
    const tier = MAIN_TIERS[(engineIndex + audioIndex) % MAIN_TIERS.length];
    PLAN_INPUTS.push({ name: `${engine.engine} · ${audioName(audio)} · ${JSON.stringify(tier)}`, input: { engine, audio, ...tier } });
  });
});
// Tous les paliers, sur les moteurs réels et les pistes qui tranchent (copiée, trop lourde, convertie).
for (const engine of [MPV_ENGINE, AVPLAYER_ENGINE, openWebEngine(CEF)!]) {
  for (const audio of [AUDIOS[2], AUDIOS[5], AUDIOS[7]]) {
    for (const tier of TIER_SWEEP) {
      PLAN_INPUTS.push({ name: `${engine.engine} · ${audioName(audio)} · ${JSON.stringify(tier)}`, input: { engine, audio, ...tier } });
    }
  }
}

/** Les 32 combinaisons de plages HDR, et ce que l'appareil y pose. */
const HDR_INPUTS: ParityInput<{ hdr: HdrSupport; override: Partial<HdrSupport> }>[] = [];
for (let bits = 0; bits < 32; bits++) {
  const hdr: HdrSupport = {
    hdr10: (bits & 1) !== 0, hdr10Plus: (bits & 2) !== 0, hlg: (bits & 4) !== 0,
    dolbyVision: (bits & 8) !== 0, dolbyVisionEnhancementLayer: (bits & 16) !== 0,
  };
  const override: Partial<HdrSupport> = bits % 3 === 0 ? {} : bits % 3 === 1 ? { dolbyVision: true } : { hdr10: false, hlg: true };
  HDR_INPUTS.push({ name: `plages ${bits.toString(2).padStart(5, "0")}`, input: { hdr, override } });
}

/** Les 128 réponses possibles de la sonde d'un lecteur web. */
const PROBE_INPUTS: ParityInput<WebDecodeProbe>[] = [];
for (let bits = 0; bits < 128; bits++) {
  PROBE_INPUTS.push({
    name: `sonde ${bits.toString(2).padStart(7, "0")}`,
    input: {
      h264: (bits & 1) !== 0, aac: (bits & 2) !== 0, av1: (bits & 4) !== 0, av1TenBit: (bits & 8) !== 0,
      opus: (bits & 16) !== 0, flac: (bits & 32) !== 0, mp3: (bits & 64) !== 0,
    },
  });
}

const SERVED: ServedAudioParams[] = [
  { audioCodecs: ["aac", "dts", "ac3"], audioBitrate: 768_000, allowCopy: true },
  { audioCodecs: ["aac"], audioBitrate: 768_000, allowCopy: true },
  { audioCodecs: ["aac", "dts"], audioBitrate: 384_000, allowCopy: true },
  { audioCodecs: ["aac", "dts"], audioBitrate: null, allowCopy: true },
  { audioCodecs: ["aac", "dts", "truehd"], audioBitrate: 4_000_000, allowCopy: false },
  { audioCodecs: ["aac", "dts", "truehd", "eac3"], audioBitrate: 4_000_000, allowCopy: true },
];
const AUDIO_INPUTS: ParityInput<{ engine: EngineCapabilities; audio: AudioSource | null; served: ServedAudioParams; totalBitrate: number | null }>[] = [];
for (const engine of ENGINES) {
  for (const audio of AUDIOS.slice(1) as Array<AudioSource | null>) {
    const index = AUDIO_INPUTS.length;
    const totalBitrate = [null, 8_384_000, 2_524_000, 0][index % 4];
    AUDIO_INPUTS.push({
      name: `${engine.engine} · ${audioName(audio)} · total ${totalBitrate}`,
      input: { engine, audio, served: SERVED[index % SERVED.length], totalBitrate },
    });
  }
}

type ProfileOptions = NonNullable<Parameters<typeof engineTranscodingProfiles>[1]>;
const PROFILE_OPTIONS: ProfileOptions[] = [
  {}, { sourceAudioCodec: "dts" }, { sourceAudioCodec: "DTS" }, { sourceAudioCodec: "ac3" }, { sourceAudioCodec: "truehd" },
  { sourceAudioCodec: null }, { sourceAudioCodec: "" }, { sourceAudioCodec: "opus", minSegments: 1, breakOnNonKeyFrames: false },
  { universalFallback: false }, { universalFallback: false, sourceAudioCodec: "flac" }, { universalFallback: true, minSegments: 0 },
];
const PROFILE_INPUTS: ParityInput<{ engine: EngineCapabilities; options: ProfileOptions }>[] = [];
for (const engine of ENGINES) {
  for (const options of PROFILE_OPTIONS) {
    PROFILE_INPUTS.push({ name: `${engine.engine} · ${JSON.stringify(options)}`, input: { engine, options } });
  }
}

/** Les moteurs partagés, tels que le cœur les déclare d'après leur nom. */
const SHARED_ENGINES: Record<string, EngineCapabilities> = {
  mpv: MPV_ENGINE, avplayer: AVPLAYER_ENGINE, exoplayer: EXOPLAYER_ENGINE, safe: SAFE_FALLBACK_ENGINE,
};

describe("plan de flux — parité", () => {
  parityCases(
    "playback/sharedEngines.cases.json",
    Object.keys(SHARED_ENGINES).map((name) => ({ name: `moteur ${name}`, input: name })),
    (name) => SHARED_ENGINES[name],
  );

  parityCases("playback/streamPlan.cases.json", PLAN_INPUTS, (input) => {
    const plan = planStream(input);
    return { ...plan, paramOrder: Object.keys(plan.params) };
  });

  parityCases("playback/engineHdr.cases.json", HDR_INPUTS, ({ hdr, override }) => ({
    ranges: readableRangeTypes(hdr),
    overridden: withHdr({ ...AVPLAYER_ENGINE, hdr }, override),
  }));

  parityCases("playback/openWebEngine.cases.json", PROBE_INPUTS, (probe) => openWebEngine(probe));

  parityCases("playback/streamAudio.cases.json", AUDIO_INPUTS, ({ engine, audio, served, totalBitrate }) => ({
    segmentAudioCodecs: segmentAudioCodecs(engine),
    segmentVideoCodecs: segmentVideoCodecs(engine),
    copyBitrate: audioCopyBitrate(engine, audio, totalBitrate),
    codecParam: audioCodecParam(engine, audio?.Codec),
    keptCopyBitrate: keptAudioCopyBitrate(served, audio, totalBitrate ?? 8_384_000),
  }));

  parityCases("playback/engineProfiles.cases.json", PROFILE_INPUTS, ({ engine, options }) => engineTranscodingProfiles(engine, options));
});
