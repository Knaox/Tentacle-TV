/**
 * Parité du mode Lite avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/lite.rs`) : tampon
 * d'ExoPlayer, politique de lecture, options de mpv, sortie du son converti —
 * cas communs `core/parity/playback/device.lite*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { exoPlayerEngineFor, mpvEngineFor } from "./deviceEngines";
import type { PassthroughEncoding } from "./deviceMediaProfile";
import { AVPLAYER_ENGINE, EXOPLAYER_ENGINE, MPV_ENGINE, SAFE_FALLBACK_ENGINE, type EngineCapabilities } from "./engineCapabilities";
import {
  LITE_AUDIO_DECODE_BUDGET, LITE_DIRECT_PLAY_MAX_BITRATE, LITE_EXO_BUFFER, NORMAL_EXO_BUFFER,
  exoBufferPolicy, liteConvertedAudioEngine, litePlaybackPolicy, mpvOptionOverrides, type PlaybackTier,
} from "./litePlayback";
import { BCM7271_PROFILE, SHIELD_PRO_2019_PROFILE } from "./simulatedDeviceProfiles";

const TIERS: PlaybackTier[] = ["normal", "lite"];

/** Les moteurs : les déclarations fixes, celles d'un appareil, et des moteurs de bord (sortie déjà dite, codec absent, casse). */
const ENGINES: EngineCapabilities[] = [
  EXOPLAYER_ENGINE, MPV_ENGINE, AVPLAYER_ENGINE, SAFE_FALLBACK_ENGINE,
  exoPlayerEngineFor(BCM7271_PROFILE), mpvEngineFor(SHIELD_PRO_2019_PROFILE),
  exoPlayerEngineFor({ ...BCM7271_PROFILE, name: "sans-ac3", audio: { passthrough: [], decoded: ["aac", "mp3"], maxPcmChannels: 2 } }),
  { ...EXOPLAYER_ENGINE, engine: "sortie-deja-dite", audioOutput: "ac3" },
  { ...EXOPLAYER_ENGINE, engine: "sortie-autre", audioOutput: "opus" },
  { ...EXOPLAYER_ENGINE, engine: "ac3-seul", audioCodecs: ["aac", "ac3"] },
  { ...EXOPLAYER_ENGINE, engine: "eac3-seul", audioCodecs: ["eac3", "aac"] },
  { ...EXOPLAYER_ENGINE, engine: "casse", audioCodecs: ["aac", "AC3", "EAC3"] },
  { ...EXOPLAYER_ENGINE, engine: "muet", audioCodecs: [] },
];

/** Ce que la sortie HDMI reçoit tel quel : rien, l'un, l'autre, les deux (dans les deux ordres), et ce qui ne compte pas. */
const SINKS: PassthroughEncoding[][] = [
  [], ["ac3"], ["eac3"], ["ac3", "eac3"], ["eac3", "ac3"], ["eac3-joc"], ["dts"], ["truehd", "dtshd"], ["eac3-joc", "ac3"],
  ["ac3", "eac3", "eac3-joc", "truehd", "dts", "dtshd"], ["dts", "eac3"], ["ac3", "ac3"],
];

const OUTPUT_INPUTS: ParityInput<{ engine: EngineCapabilities; passthrough: PassthroughEncoding[] }>[] = [];
for (const engine of ENGINES) {
  for (const passthrough of SINKS) OUTPUT_INPUTS.push({ name: `${engine.engine} · ${JSON.stringify(passthrough)}`, input: { engine, passthrough } });
}

describe("mode Lite — parité", () => {
  parityCases("playback/device.lite.cases.json", TIERS.map((tier) => ({ name: `niveau ${tier}`, input: tier })), (tier) => ({
    exoBuffer: exoBufferPolicy(tier),
    policy: litePlaybackPolicy(tier),
    mpvOptions: mpvOptionOverrides(tier),
    normalExoBuffer: NORMAL_EXO_BUFFER,
    liteExoBuffer: LITE_EXO_BUFFER,
    directPlayMaxBitrate: LITE_DIRECT_PLAY_MAX_BITRATE,
    audioDecodeBudget: LITE_AUDIO_DECODE_BUDGET,
  }));

  parityCases("playback/device.liteAudioOutput.cases.json", OUTPUT_INPUTS, ({ engine, passthrough }) => liteConvertedAudioEngine(engine, passthrough));
});
