/**
 * Parité de l'étiquette HEVC avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/hevc_tag.rs`) — cas communs
 * `core/parity/playback/device.hevcTag*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { AV_PLAYER_HEVC_TAGS, avPlayerHevcTagCondition, avPlayerReadsHevcTag, hevcTagUnreadable } from "./hevcTag";

type Stream = { Codec?: string | null; CodecTag?: string | null };

/** Les étiquettes : lues, refusées, inconnues ; la casse et les blancs de JavaScript (U+0085 et U+200B n'en sont pas). */
const TAGS: Array<string | null | undefined> = [
  undefined, null, "", "hvc1", "HVC1", " hvc1 ", "dvh1", "DvH1", "hev1", "dvhe", "avc1", "hvc1x", "\thvc1\n", " dvh1﻿",
  "\u0085hvc1", "hvc1​", "hvc 1", "HEV1 ", "av01",
];
const CODECS: Array<string | null | undefined> = ["hevc", "HEVC", " hevc ", "h265", "H265", "h.265", "hvc1", "h264", "av1", "", null, undefined, " H265\n"];

const INPUTS: ParityInput<{ stream: Stream | null | undefined }>[] = [
  { name: "sans flux (absent)", input: { stream: undefined } },
  { name: "sans flux (null)", input: { stream: null } },
  { name: "flux vide", input: { stream: {} } },
];
for (const Codec of CODECS) {
  for (const CodecTag of TAGS) {
    const stream = JSON.parse(JSON.stringify({ Codec, CodecTag })) as Stream;
    INPUTS.push({ name: JSON.stringify(stream), input: { stream } });
  }
}

describe("étiquette HEVC — parité", () => {
  parityCases("playback/device.hevcTag.cases.json", INPUTS, ({ stream }) => ({
    reads: avPlayerReadsHevcTag(stream?.CodecTag),
    unreadable: hevcTagUnreadable(stream as Parameters<typeof hevcTagUnreadable>[0]),
  }));

  parityCases("playback/device.hevcTagCondition.cases.json", [{ name: "la condition dite au serveur", input: null }], () => ({
    tags: [...AV_PLAYER_HEVC_TAGS],
    condition: avPlayerHevcTagCondition(),
  }));
});
