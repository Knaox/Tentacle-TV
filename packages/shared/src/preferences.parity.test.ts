/**
 * Parité des pistes choisies par défaut avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/` : `languages.rs`,
 * `lang_match.rs`, `resolve.rs`) — cas communs
 * `core/parity/playback/tracks.*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  LANGUAGES, ORIGINAL_AUDIO_LANG, SUBTITLE_MODES, langMatches, originalAudioIndex, parseVariant, resolveMediaTracks,
  variantMatchesTitle, type AudioTrackInfo, type LibraryPreference, type SubtitleTrackInfo,
} from "./preferences";

type Maybe = string | null | undefined;
/** Tel que le JSON le porte : `undefined` disparaît, `null` reste. */
const plain = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

// ── Langue d'une piste face à une préférence ──
const TRACK_LANGS: Maybe[] = [
  undefined, null, "", "fr", "fre", "FRA", "French", "FRANÇAIS", "francais", "en", "English", "jpn", "jp", "deu", "zho",
  "nob", "ron", "msa", "mal", "tagalog", "und", "original", "CORÉEN", "néerlandais", " fre", "ΣΑΣ", "İ", "scc",
];
const PREF_LANGS = ["fre", "FR", "français", "eng", "ja", "ger", "chi", "nor", "rum", "may", "tl", "", "coréen", "DUT", "σας", "original"];
// Hors de la table croisée : casse à plusieurs unités (« İ » → « i » + point suscrit), alias rares, codes composés.
const LANG_PAIRS: Array<[Maybe, string]> = [
  ["İ", "i\u0307"], ["i\u0307", "İ"], ["scc", "srp"], ["mal", "mal"], ["mal", "ml"], ["slovène", "SLV"], ["pt-br", "pt-br"],
  ["pt-br", "pt"], ["FIL", "Filipino"], ["xx", "xx"], ["fre", "fre-vff"], ["Télougou", "te"],
];
for (const trackLang of TRACK_LANGS) for (const prefLang of PREF_LANGS) LANG_PAIRS.push([trackLang, prefLang]);
const LANG_INPUTS: ParityInput<{ trackLang?: string | null; prefLang: string }>[] = LANG_PAIRS.map(([trackLang, prefLang]) => ({
  name: `piste ${JSON.stringify(trackLang)}, préférence ${JSON.stringify(prefLang)}`,
  input: plain({ trackLang, prefLang }),
}));

// ── Variantes : « fre-vff », et ce que dit le titre ──
const CODES = ["fre-vff", "fre-vfq", "jpn", "", "-", "fre-", "-vff", "fre-vff-2", "fre vff", "FRE-VFF", "original", "é-è", "😀-x"];
const TITLES: Maybe[] = [
  undefined, null, "", "VFF", "French VFF 5.1", "Français (France)", "FRANÇAIS (FRANCE)", "French (France)", "VF ", "VF", "vf2",
  "VF 5.1", "TrueFrench VFI", "International", "Québec", "QUÉBEC", "Quebec", "Québécois", "Quebecois", "Canada", "Canadien",
  "Français (Canada)", "French (Canada)", "VFQ 5.1", "VOSTFR", "France", "Commentaire", "Dolby Atmos", "truefrench", "ΣΑΣ",
];
const VARIANTS = ["vff", "VFF", "vfq", "VfQ", "vfi", "vf", "VF", "", "truefrench", "TRUEFRENCH", "dolby", "atmos ", "σας", "x"];
const VARIANT_INPUTS: ParityInput<{ code: string; title?: string | null; variant: string }>[] = [];
for (const title of TITLES) {
  for (const variant of VARIANTS) {
    const index = VARIANT_INPUTS.length;
    VARIANT_INPUTS.push({
      name: `titre ${JSON.stringify(title)}, variante ${JSON.stringify(variant)}, code ${JSON.stringify(CODES[index % CODES.length])}`,
      input: plain({ code: CODES[index % CODES.length], title, variant }),
    });
  }
}

// ── Pistes audio et sous-titres d'un fichier ──
type Audio = Omit<AudioTrackInfo, "language" | "title" | "isDefault" | "isOriginal"> & { language?: string | null; title?: string | null; isDefault?: boolean | null; isOriginal?: boolean | null };
type Sub = Omit<SubtitleTrackInfo, "language" | "title" | "isForced"> & { language?: string | null; title?: string | null; isForced?: boolean | null };
const AUDIO: Audio[][] = [
  [],
  [{ index: 1 }],
  // Doublage en première piste (par défaut), VO ensuite — l'épisode de Cowboy Bebop du banc.
  [{ index: 1, language: "fra", isDefault: true }, { index: 2, language: "jpn" }],
  [{ index: 1, language: "eng", isDefault: true, title: "English 5.1" }, { index: 2, language: "fre", title: "VFF" }, { index: 3, language: "fre", title: "VFQ" }, { index: 4, language: "jpn", isOriginal: true, title: "Japanese" }],
  [{ index: 0, language: "fr", title: "Français (Canada)" }, { index: 1, language: "FRE", title: "French (France)", isDefault: true }, { index: 2, language: "French", title: "VFI" }, { index: 3, language: "en" }],
  [{ index: 1, language: "eng" }, { index: 2, language: "fre", title: "VF " }, { index: 3, language: "fre", title: "Commentaire VF" }, { index: 5, language: "und", isDefault: true }],
  [{ index: 2, language: null, isDefault: false, title: "Stereo" }, { index: 3, language: "", isDefault: true }, { index: 4, language: "ger" }, { index: 7, language: "jpn", isOriginal: false, title: "Commentary" }, { index: 8, language: "jpn", isOriginal: true }],
  [{ index: 1, language: "kor", isOriginal: true }, { index: 2, language: "eng", isDefault: true }, { index: 3, language: "fra", title: "Québécois" }, { index: 4, language: "fra", title: "TrueFrench xyz" }],
  [{ index: 1, language: "eng", isDefault: true }, { index: 2, language: "fre", isDefault: true, title: "vfq" }, { index: 3, language: "fre", title: null, isOriginal: null }],
  [{ index: 10, language: "chi" }, { index: 11, language: "zho", isOriginal: true }, { index: 12, language: "zh", isDefault: true }, { index: -1, language: "may" }],
];
const SUBS: Sub[][] = [
  [],
  [{ index: 3, language: "fre" }, { index: 4, language: "fre", isForced: true }, { index: 5, language: "eng" }, { index: 6, language: "eng", isForced: true }],
  [{ index: 3, language: "eng", title: "English (Forced)" }, { index: 4, language: "eng", title: "English SDH" }, { index: 5, language: "fre", title: "Français Forcés" }, { index: 6, language: "fre", title: "Français complets" }],
  [{ index: 2, language: "fre", title: "Signs & Songs" }, { index: 3, language: "fre", title: "Full" }, { index: 4, language: "jpn", title: "Songs" }, { index: 5, language: "eng", title: "Dialogue" }, { index: 6, language: "eng", title: "Signs" }],
  [{ index: 1, title: "Forced" }, { index: 2, language: "und", title: "forcé" }, { index: 3, language: "eng", title: "Design notes" }, { index: 4, language: "jpn", title: "Song lyrics" }],
  [{ index: 7, language: "fr", title: "Pas forcément utile" }, { index: 8, language: "FRA", isForced: false, title: "FORCÉE" }, { index: 9, language: "en", title: "Forcedx" }, { index: 10, language: "ja", title: "Forced_" }],
  [{ index: 3, language: "eng", isForced: true, title: "Signs" }, { index: 4, language: "eng" }, { index: 5, language: "jpn", isForced: true }, { index: 6, language: "fre", title: "SONGS only" }],
  [{ index: 4, language: "fre", title: null, isForced: null }, { index: 5, language: "spa", isForced: true }, { index: 6, language: "ger", title: "Erzwungen" }, { index: 0, language: "fra", title: "Forcés (étranger)" }],
];
const ORIGINALS: Maybe[] = [undefined, null, "", "ja", "jpn", "JA", "fr", "ko", "en", "zh"];

const ORIGINAL_INPUTS: ParityInput<{ tracks: Audio[]; originalLanguage?: string | null }>[] = [];
AUDIO.forEach((tracks, set) => {
  for (const originalLanguage of ORIGINALS) {
    ORIGINAL_INPUTS.push({ name: `audio ${set}, langue originale ${JSON.stringify(originalLanguage)}`, input: plain({ tracks, originalLanguage }) });
  }
});

// ── La règle entière ──
interface ResolveInput { pref: Partial<LibraryPreference> | null; audioTracks: Audio[]; subtitleTracks: Sub[]; originalLanguage?: string | null }
const AUDIO_LANGS: Array<string | null> = [null, "", ORIGINAL_AUDIO_LANG, "Original", "fre", "fr", "FRA", "fre-vff", "fre-vfq", "fre-vfi", "fre-vf", "fre-", "fre-xyz", "eng", "jpn", "ger", "kor", "chi", "xx", "und"];
const SUBTITLE_LANGS: Array<string | null> = [null, "", "fre", "eng", "jpn", "xx"];
const MODES = ["none", "always", "forced", "signs", "unknown", "", "FORCED"];
const pref = (audioLang: string | null, subtitleLang: string | null, subtitleMode: string): Partial<LibraryPreference> =>
  ({ jellyfinUserId: "u", libraryId: "l", audioLang, subtitleLang, subtitleMode: subtitleMode as LibraryPreference["subtitleMode"] });
const at = <T>(list: readonly T[], index: number): T => list[index % list.length] as T;

const AUDIO_INPUTS: ParityInput<ResolveInput>[] = [];
AUDIO.forEach((audioTracks, set) => {
  AUDIO_INPUTS.push({ name: `sans préférence, audio ${set}`, input: plain({ pref: null, audioTracks, subtitleTracks: at(SUBS, set), originalLanguage: at(ORIGINALS, set) }) });
  AUDIO_LANGS.forEach((audioLang, lang) => {
    const turn = set * AUDIO_LANGS.length + lang;
    AUDIO_INPUTS.push({
      name: `audio ${set}, préférence ${JSON.stringify(audioLang)} (tour ${turn})`,
      input: plain({ pref: pref(audioLang, at(SUBTITLE_LANGS, turn), at(MODES, turn)), audioTracks, subtitleTracks: at(SUBS, turn % 3), originalLanguage: at(ORIGINALS, turn) }),
    });
  });
  // La préférence « VO » face à chaque langue originale.
  ORIGINALS.forEach((originalLanguage, turn) => {
    AUDIO_INPUTS.push({
      name: `audio ${set}, VO, langue originale ${JSON.stringify(originalLanguage)}`,
      input: plain({ pref: pref(ORIGINAL_AUDIO_LANG, "fre", at(["forced", "none"], turn)), audioTracks, subtitleTracks: at(SUBS, 1 + (turn % 2)), originalLanguage }),
    });
  });
});

const SUBTITLE_INPUTS: ParityInput<ResolveInput>[] = [];
SUBS.forEach((subtitleTracks, set) => {
  MODES.forEach((mode, m) => {
    SUBTITLE_LANGS.forEach((subtitleLang, l) => {
      const turn = (set * MODES.length + m) * SUBTITLE_LANGS.length + l;
      SUBTITLE_INPUTS.push({
        name: `sous-titres ${set}, mode ${JSON.stringify(mode)}, langue ${JSON.stringify(subtitleLang)} (tour ${turn})`,
        input: plain({ pref: pref(at([null, "jpn", "eng", "fre-vfq", "original"], turn), subtitleLang, mode), audioTracks: at(AUDIO, turn % 4), subtitleTracks, originalLanguage: at(ORIGINALS, turn) }),
      });
    });
  });
});
// Une préférence à qui il manque des champs (rangée par une version d'avant).
SUBTITLE_INPUTS.push(
  { name: "préférence sans mode", input: { pref: { jellyfinUserId: "u", libraryId: "l", audioLang: "fre", subtitleLang: "fre" }, audioTracks: AUDIO[3] as Audio[], subtitleTracks: SUBS[1] as Sub[] } },
  { name: "préférence sans langues", input: { pref: { id: "p1", jellyfinUserId: "u", libraryId: "l", subtitleMode: "forced" }, audioTracks: AUDIO[2] as Audio[], subtitleTracks: SUBS[1] as Sub[] } },
);

const resolve = ({ pref: preference, audioTracks, subtitleTracks, originalLanguage }: ResolveInput) =>
  resolveMediaTracks(preference as LibraryPreference | null, audioTracks as AudioTrackInfo[], subtitleTracks as SubtitleTrackInfo[], originalLanguage);

describe("pistes par défaut — parité", () => {
  parityCases("playback/tracks.languageLists.cases.json", [{ name: "les listes proposées", input: null }], () => ({
    originalAudioLang: ORIGINAL_AUDIO_LANG,
    languages: [...LANGUAGES],
    subtitleModes: [...SUBTITLE_MODES],
  }));
  parityCases("playback/tracks.langMatches.cases.json", LANG_INPUTS, ({ trackLang, prefLang }) => langMatches(trackLang as string | undefined, prefLang));
  parityCases("playback/tracks.variant.cases.json", VARIANT_INPUTS, ({ code, title, variant }) => ({
    parsed: parseVariant(code),
    matches: variantMatchesTitle(title as string | undefined, variant),
  }));
  parityCases("playback/tracks.originalAudioIndex.cases.json", ORIGINAL_INPUTS, ({ tracks, originalLanguage }) =>
    originalAudioIndex(tracks as AudioTrackInfo[], originalLanguage));
  parityCases("playback/tracks.resolveAudio.cases.json", AUDIO_INPUTS, resolve);
  parityCases("playback/tracks.resolveSubtitles.cases.json", SUBTITLE_INPUTS, resolve);
});
