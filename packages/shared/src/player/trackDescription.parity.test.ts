/**
 * Parité du libellé d'une piste avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/description.rs`) — cas
 * communs `core/parity/playback/tracks.trackDescription.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describeTrack, trailingCodec, type TrackWords } from "./trackDescription";

const WORDS: TrackWords[] = [
  { default: "Par défaut", forced: "Forcé", external: "Externe" },
  { default: "Default", forced: "Forced", external: "External" },
  // Un mot vide reste un mot ; deux mots qui ne diffèrent que par la casse n'en font qu'un.
  { default: "", forced: "SRT", external: "srt" },
];

const LABELS = [
  // Ce que Jellyfin compose.
  "English - SUBRIP - External", "Français - EAC3 - 5.1 - Default", "Français - Dolby Digital - Default (AC3)", "Commentaires",
  "English", "English - SUBRIP", "English - Dolby Digital+ - 5.1 - Par défaut", "日本語 - AAC - Stereo - Default",
  "Français (Canada) - AC3", "Français (Canada)", "English - TRUEHD - 7.1", "English - PGSSUB - PGS", "English - DVDSUB", "English - DVBSUB",
  "English - webvtt", "English - VTT - Forced", "English - opus", "English - Vorbis - vorbis", "English - MP3", "English - DTS - 5.1",
  "English - ASS - Default - Forced - External", "English - ssa", "English - FLAC - flac (FLAC)", "English - AAC (AAC)",
  "English - Forced - External - Default", "English - Default - default - DEFAULT", "English - forced", "English - srt - SRT - SubRip",
  "English - External (SUBRIP)", "English - Default (DEFAULT)", "English - Externe · SRT", "English - Stereo (EAC3)",
  // Le codec entre parenthèses, et ce qui n'en est pas un.
  "(AC3)", " (AC3)", "English (AC3", "English AC3)", "English ()", "English (A C)", "English (AC-3)", "English (ac3)", "English(DTS)",
  "English   (DTS)", "English\n(DTS)", "Eng\nlish (DTS)", "Eng\rlish (DTS)", "English\u2028 (DTS)", "Eng\u2029lish (DTS)", "English (DTS) ",
  "English (DTS)\n", "\tEnglish (DTS)", "((AC3)", "(AB(CD)", "English (AC3))", "English (AC_3)", "English (É)", "English (AC3é)",
  "Français - AC3 (Canada)", "Titre (AC3) - suite", "English\u00A0(DTS)", "English - (DTS)", "English - Default - (AAC)", "A - B (C) (D)",
  // Les séparateurs.
  "", " ", " - ", " -  - ", "- English", "English -", "English - ", "English -SUBRIP", "English- SUBRIP", "English  -  SUBRIP",
  "English - - SUBRIP", "English - SUBRIP - ", "A - B - C - D - E", "\tEnglish - AAC\t", "English\u00A0-\u00A0AAC", "English - AAC - ",
  "English\n - AAC", "English – AAC", "English - aac - Aac - AAC", "English -  Default  - 5.1",
  // La casse de JavaScript à plusieurs unités : « ß » → « SS », « ﬂ » → « FL ».
  "English - aß", "English - ﬂac", "English - e\u0301ac3", "English - DEFAULT\u0307", "English - forced - İ - i\u0307",
];

const INPUTS: ParityInput<{ label: string; words: TrackWords }>[] = [];
LABELS.forEach((label, index) => {
  WORDS.forEach((words, set) => {
    // Chaque libellé en français ; un sur deux dans les autres mots, en alternance.
    if (set > 0 && (index + set) % 2 === 0) return;
    INPUTS.push({ name: `${JSON.stringify(label)}, mots ${set}`, input: { label, words } });
  });
});

describe("libellé d'une piste — parité", () => {
  parityCases("playback/tracks.trackDescription.cases.json", INPUTS, ({ label, words }) => ({
    description: describeTrack(label, words),
    trailing: trailingCodec(label),
  }));
});
