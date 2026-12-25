/**
 * Parité de la garde du décodeur de mpv avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/mpv_guard.rs`) — cas communs
 * `core/parity/playback/device.mpv*.cases.json`.
 */
import { describe } from "vitest";
import { MPV_COPY_MAX_HEIGHT, MPV_SOFTWARE_DECODE, mpvDecoderVerdict, parseMpvHwdec, type MpvHwdec } from "./mpvDecoderGuard";

import { parityCases } from "@tentacle-tv/core/parity";

/** Ce que `hwdec-current` peut dire : les deux décodeurs matériels, leur casse, les blancs de JavaScript, et tout le reste. */
const VALUES: Array<string | null> = [
  null, "", "mediacodec", "MEDIACODEC", " MediaCodec ", "mediacodec-copy", "Mediacodec-Copy\n", " mediacodec﻿", "\u0085mediacodec",
  "no", "vaapi", "videotoolbox", "auto", "mediacodec_copy", "mediacodec-copy,mediacodec", "mediacodec copy", "software", "yes",
];

const HWDECS: MpvHwdec[] = ["mediacodec", "mediacodec-copy", "software"];
const HEIGHTS = [0, 480, 720, 1080, 1087.5, 1088, 1088.5, 1089, 1440, 2160, -1];
const VERDICT_INPUTS: Array<{ name: string; input: { lite: boolean; hwdec: MpvHwdec; videoHeight: number } }> = [];
for (const lite of [true, false]) {
  for (const hwdec of HWDECS) {
    for (const videoHeight of HEIGHTS) VERDICT_INPUTS.push({ name: `${lite ? "Lite" : "normal"} · ${hwdec} · ${videoHeight}`, input: { lite, hwdec, videoHeight } });
  }
}

describe("garde du décodeur de mpv — parité", () => {
  parityCases("playback/device.mpvHwdec.cases.json", VALUES.map((value) => ({ name: `hwdec-current ${JSON.stringify(value)}`, input: value })), (value) => ({
    hwdec: parseMpvHwdec(value),
    copyMaxHeight: MPV_COPY_MAX_HEIGHT,
    softwareDecode: MPV_SOFTWARE_DECODE,
  }));

  parityCases("playback/device.mpvDecoderVerdict.cases.json", VERDICT_INPUTS, (input) => mpvDecoderVerdict(input));
});
