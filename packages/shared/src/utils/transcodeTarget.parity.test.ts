/**
 * Parité de la cible de transcodage avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/plan/transcode_target.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  audioChannelsFor, codecEfficiency, frameRateFactor, reservedAudioBitrate, tierWidth, transcodeTarget,
} from "./transcodeTarget";

interface Input {
  totalBitrate: number;
  height: number | null;
  copiedAudioBitrate: number | null;
  codec: string | null;
  fps: number | null;
}

const TOTALS = [20_384_000, 8_384_000, 4_384_000, 2_528_000, 1_128_000, 500_000, 300_000, 0, 8_000_000.5];
const HEIGHTS: Array<number | null> = [null, 0, 2160, 1440, 1080, 720, 719, 540, 480, 360, 240, 1081];
const COPIED: Array<number | null> = [null, 0, -1, 768_000, 4_000_000, 640_000.5];
const CODECS: Array<string | null> = [null, "", "hevc", "HEVC", "h265", "vp9", "av1", "AV1", "h264", "mpeg2video"];
const FPS: Array<number | null> = [null, 0, 23.976, 24, 30, 30.01, 50, 59.94, 60, 120];

const INPUTS: ParityInput<Input>[] = [];
// Chaque hauteur à chaque débit, sans copie du son.
for (const totalBitrate of TOTALS) {
  for (const height of HEIGHTS) {
    const index = INPUTS.length;
    INPUTS.push({
      name: `total ${totalBitrate}, hauteur ${height}`,
      input: { totalBitrate, height, copiedAudioBitrate: null, codec: CODECS[index % CODECS.length], fps: FPS[index % FPS.length] },
    });
  }
}
// La copie du son : son débit sort du budget de l'image.
for (const copiedAudioBitrate of COPIED) {
  for (const height of [null, 1080, 540]) {
    INPUTS.push({
      name: `son copié ${copiedAudioBitrate}, hauteur ${height}`,
      input: { totalBitrate: 8_384_000, height, copiedAudioBitrate, codec: "hevc", fps: 24 },
    });
  }
}

describe("cible de transcodage — parité", () => {
  parityCases("playback/transcodeTarget.cases.json", INPUTS, (input) => ({
    target: transcodeTarget(input.totalBitrate, input.height, input.copiedAudioBitrate),
    reservedAudioBitrate: reservedAudioBitrate(input.height),
    audioChannels: audioChannelsFor(input.height),
    tierWidth: tierWidth(input.height),
    codecEfficiency: codecEfficiency(input.codec),
    frameRateFactor: frameRateFactor(input.fps),
  }));
});
