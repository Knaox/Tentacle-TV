/**
 * Parité du profil de diffusion (Google Cast) avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/cast.rs`) — cas communs
 * `core/parity/playback/device.cast*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  buildCastDeviceProfile, CAST_DEFAULT_MAX_BITRATE, CAST_ENGINE, CAST_MAX_HEIGHT, CAST_MAX_WIDTH, CAST_TEXT_SUBTITLES, castContentType,
} from "./castProfile";

/** Le débit demandé : absent, nul, négatif (le débit de Wi-Fi par défaut), puis ce qu'un réglage peut donner. */
const BITRATES: Array<number | null> = [
  null, 0, -1, -20_000_000, 1, 0.5, 192_000, 1_500_000, 4_000_000, 7_999_999.5, 8_000_000, 19_999_999, 20_000_000, 20_000_001, 40_000_000,
  139_616_000, 1e9, 1e21, 1.5e21,
];

const CONTAINERS: Array<string | null | undefined> = [
  undefined, null, "", "mp4", "MP4", "m4v", "mov", "mkv", "ts", "mp3", "MP3", "Mp3", " mp3", "aac", "AAC", "m4a", "M4A", "flac", "webm", "mp3,aac", "m4b",
];
const CONTENT_INPUTS: ParityInput<{ directPlay: boolean; container?: string | null }>[] = [];
for (const directPlay of [true, false]) {
  for (const container of CONTAINERS) {
    CONTENT_INPUTS.push({ name: `${directPlay ? "tel quel" : "converti"} · ${JSON.stringify(container) ?? "sans conteneur"}`, input: { directPlay, container } });
  }
}

describe("profil de diffusion — parité", () => {
  parityCases(
    "playback/device.castProfile.cases.json",
    BITRATES.map((maxBitrate) => ({ name: `débit ${maxBitrate ?? "absent"}`, input: maxBitrate })),
    (maxBitrate) => buildCastDeviceProfile(maxBitrate ?? undefined),
  );

  parityCases("playback/device.castContentType.cases.json", CONTENT_INPUTS, ({ directPlay, container }) => castContentType(directPlay, container));

  parityCases("playback/device.castConstants.cases.json", [{ name: "le récepteur par défaut", input: null }], () => ({
    engine: CAST_ENGINE,
    maxWidth: CAST_MAX_WIDTH,
    maxHeight: CAST_MAX_HEIGHT,
    textSubtitles: [...CAST_TEXT_SUBTITLES],
    defaultMaxBitrate: CAST_DEFAULT_MAX_BITRATE,
  }));
});
