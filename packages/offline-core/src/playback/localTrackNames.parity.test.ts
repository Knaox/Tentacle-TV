/**
 * Parité de l'appariement des pistes d'un fichier local avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/local_track_names.rs`) :
 * les flux audio du snapshot, piste native → flux, libellé, mode de sous-titres.
 */
import { describe } from "vitest";
import {
  audioStreamsOf, matchAudioStreams, snapshotTrackLabel, subtitleModeOf,
  type FileAudioHint, type NativeAudioTrack, type SnapshotStream,
} from "./localTrackNames";

import { parityCases } from "@tentacle-tv/core/parity";

const audio = (Index: number, Language: string | undefined, extra: Partial<SnapshotStream> = {}): SnapshotStream => {
  const stream: SnapshotStream = { Type: "Audio", Index, Codec: "aac", ...extra };
  if (Language !== undefined) stream.Language = Language;
  return stream;
};
const VIDEO: SnapshotStream = { Type: "Video", Index: 0, Codec: "hevc", DisplayTitle: "4K HEVC" };
const SUBTITLE: SnapshotStream = { Type: "Subtitle", Index: 9, Language: "fre", IsForced: true };

const STREAM_SETS: SnapshotStream[][] = [
  [],
  [VIDEO, SUBTITLE],
  [VIDEO, audio(1, "fre", { DisplayTitle: "Français - AAC - Stereo - Default", IsDefault: true })],
  [VIDEO, audio(2, "eng", { DisplayTitle: " English - DTS ", Title: "Commentary" }), audio(1, "fre", { Title: "VFF", IsDefault: true }), SUBTITLE],
  [audio(3, "jpn", { DisplayTitle: "" , Title: "  " }), audio(1, "fra"), audio(2, "en-US", { IsDefault: false }), audio(4, undefined), audio(5, "und")],
  [audio(1, "fre"), audio(2, "FR-ca", { IsDefault: true }), audio(3, "ger"), audio(4, "deu")],
  [audio(2, "zxx"), audio(1, "  "), audio(3, "pt_BR")],
];
const NATIVE_SETS: NativeAudioTrack[][] = [
  [],
  [{ index: 0, language: "fr" }],
  [{ index: 0 }],
  [{ index: 0, language: "eng", title: "English" }, { index: 1, language: "fra", selected: true }],
  [{ index: 0, language: "de" }, { index: 1, language: "fr-FR" }, { index: 2, language: "und" }],
  [{ index: 0, language: "ja" }, { index: 1, language: "EN" }, { index: 2, language: "fr" }, { index: 3, language: "fr" }, { index: 4 }],
  [{ index: 0, language: "pt-br" }, { index: 1, language: " zxx " }, { index: 2, language: "" }],
];
const HINTS: FileAudioHint[] = [
  { variant: "original", audioStreamIndex: null }, { variant: "light", audioStreamIndex: 2 }, { variant: "light", audioStreamIndex: null },
  { variant: "light", audioStreamIndex: 7 }, { variant: "original", audioStreamIndex: 1 },
];

const MATCH_INPUTS: Array<{ name: string; input: { native: NativeAudioTrack[]; streams: SnapshotStream[]; file: FileAudioHint } }> = [];
STREAM_SETS.forEach((streams, s) => NATIVE_SETS.forEach((native, n) => {
  for (const file of [HINTS[(s + n) % HINTS.length]!, HINTS[(s + n + 1) % HINTS.length]!]) {
    MATCH_INPUTS.push({ name: `flux ${s}, pistes ${n}, ${file.variant} / ${file.audioStreamIndex}`, input: { native, streams, file } });
  }
}));

const TITLES: Array<string | undefined> = [undefined, "", "Signs", "signs & songs", "Songs only", "Français (Signs)", "Designs", "songsmith", "SIGN", "song", "Sign's", "sing", "Full", "sous-titres_signs", "signs2", "ｓｉｇｎｓ"];
const MODE_INPUTS: Array<{ name: string; input: { forced: boolean; sdh: boolean; title?: string; displayTitle?: string } }> = [];
TITLES.forEach((title, t) => {
  for (const forced of [false, true]) {
    const input: { forced: boolean; sdh: boolean; title?: string; displayTitle?: string } = { forced, sdh: t % 3 === 0 };
    if (title !== undefined && t % 2 === 0) input.title = title;
    if (title !== undefined && t % 2 === 1) input.displayTitle = title;
    MODE_INPUTS.push({ name: `forcée ${forced}, titre ${JSON.stringify(title)}`, input });
  }
});

describe("pistes d'un fichier local — parité", () => {
  parityCases("offline/localPlayback.trackNames.cases.json", MATCH_INPUTS, (input) => {
    const matched = matchAudioStreams(input.native, input.streams, input.file);
    return { audio: audioStreamsOf(input.streams), matched, labels: matched.map((stream, i) => snapshotTrackLabel(stream, () => `Piste ${i + 1}`)) };
  });
  parityCases("offline/localPlayback.subtitleMode.cases.json", MODE_INPUTS, subtitleModeOf);
});
