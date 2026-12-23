/**
 * Parité de la lecture d'un nom de side-car et du classement d'un échec de
 * lecture locale avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/{side_car_names,playback_failure}.rs`).
 */
import { describe } from "vitest";
import { classifyLocalPlaybackFailure } from "./playbackFailure";
import { parseSideCarFileName } from "./sideCarNames";

import { parityCases } from "@tentacle-tv/core/parity";

const NAMES = [
  "3-fre-forced.srt", "3-fre.srt", "0-und.ass", "12-eng-sdh.vtt", "7-FRE-FORCED-SDH.SRT", "7-fre-Forced.Srt", "4-pt-br.srt", "4-pt-br-forced.ass",
  "5-zh-hant-sdh-forced.vtt", "007-jpn.srt", "9--forced.srt", "9-.srt", "9-fre-.srt", "9-fre--sdh.srt", "-fre.srt", "fre.srt", "3fre.srt", "3-fre",
  "3-fre.", "3-fre.sub", "3-fre.srt ", " 3-fre.srt", "3-fre.srt\n", "3-fre.srt.bak", "3-fre.forced.srt", "3-fré.srt", "3-fre_forced.srt", "3-fre forced.srt",
  "3-FRE.ASS", "３-fre.srt", "3-fre.ſrt", "3-fre.SRT", "3-12-forced.vtt", "12-3.vtt", "3-forced.srt", "3-sdh.srt", "3-sdhx-forcedx.srt", "3-a-b-c-d-e.ass",
  "99999999999999999999-fre.srt", "1e3-fre.srt", "3.5-fre.srt", "+3-fre.srt", "3-fre.srtx", "3-fre.xsrt", "", ".srt", "3-.", "3-fre.vtt.srt",
];
const NAME_INPUTS = NAMES.map((fileName) => ({ name: JSON.stringify(fileName), input: { fileName } }));

interface FailureInput {
  isLocalPlayback: boolean;
  localFilePresent: boolean | null;
  detail?: string;
}
const FAILURE_INPUTS: Array<{ name: string; input: FailureInput }> = [];
for (const isLocalPlayback of [false, true]) for (const localFilePresent of [true, false, null]) for (const detail of [undefined, "", "AVFoundationErrorDomain -11800"]) {
  const input: FailureInput = { isLocalPlayback, localFilePresent };
  if (detail !== undefined) input.detail = detail;
  FAILURE_INPUTS.push({ name: `local ${isLocalPlayback}, fichier ${String(localFilePresent)}, détail ${JSON.stringify(detail)}`, input });
}

describe("side-cars et échecs de lecture locale — parité", () => {
  parityCases("offline/localPlayback.sideCarNames.cases.json", NAME_INPUTS, (input) => parseSideCarFileName(input.fileName));
  parityCases("offline/localPlayback.playbackFailure.cases.json", FAILURE_INPUTS, classifyLocalPlaybackFailure);
});
