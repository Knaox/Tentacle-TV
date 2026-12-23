/**
 * Parité du choix de pistes mémorisé avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/choice.rs`, et les deux
 * motifs de titre de `track_titles.rs`) — cas communs
 * `core/parity/playback/tracks.trackChoice.cases.json` et
 * `tracks.titleMarks.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { resolveMediaTracks, type LibraryPreference } from "./preferences";
import { itemTrackChoiceFromStreams } from "./trackChoice";
import type { MediaStream } from "./types/media";

type Stream = { Type?: string; Index?: number; Language?: string | null; Title?: string | null; DisplayTitle?: string | null; IsForced?: boolean | null };
interface ChoiceInput { streams: Stream[]; audioIndex: number; subtitleIndex: number | null }

const choice = ({ streams, audioIndex, subtitleIndex }: ChoiceInput) =>
  itemTrackChoiceFromStreams(streams as MediaStream[], audioIndex, subtitleIndex);

// ── Des fichiers : pistes de tous genres, champs absents, index partagés entre genres ──
const STREAMS: Stream[][] = [
  [],
  [
    { Type: "Video", Index: 0 },
    { Type: "Audio", Index: 1, Language: "jpn" },
    { Type: "Audio", Index: 2, Language: "fre" },
    { Type: "Subtitle", Index: 3, Language: "fre", IsForced: true, DisplayTitle: "Français - Forced" },
    { Type: "Subtitle", Index: 4, Language: "fre", Title: "Signs & Songs" },
    { Type: "Subtitle", Index: 5, Language: "eng" },
  ],
  // Jellyfin 12 nomme les pistes dans la langue de la requête.
  [
    { Type: "Audio", Index: 1, Language: "jpn" },
    { Type: "Subtitle", Index: 3, Language: "eng", DisplayTitle: "English - Forcé - SUBRIP" },
    { Type: "Subtitle", Index: 4, Language: "fre", Title: "Pas forcément utile" },
    { Type: "Subtitle", Index: 5, Language: "", Title: "Signs", DisplayTitle: "Français - Forcé" },
  ],
  // Un même index pour deux genres ; des flux que la règle ne lit pas ; un flux sans index.
  [
    { Type: "EmbeddedImage", Index: 1, Language: "xxx" },
    { Type: "Subtitle", Index: 1, Language: "ger", IsForced: false, Title: "", DisplayTitle: "Deutsch" },
    { Type: "Audio", Index: 1, Language: null },
    { Type: "Audio", Index: 3, Language: "" },
    { Type: "Subtitle", Language: "spa", IsForced: true },
    { Type: "Subtitle", Index: 3, IsForced: null, Title: "Songs", DisplayTitle: "Songs" },
    { Type: "subtitle", Index: 4, Language: "ita", IsForced: true },
    { Index: 5, Language: "por" },
  ],
  // Deux flux du même genre au même index : le premier gagne.
  [
    { Type: "Audio", Index: 2, Language: "eng" },
    { Type: "Audio", Index: 2, Language: "fre" },
    { Type: "Subtitle", Index: 0, Language: "eng", Title: "forc", DisplayTitle: "ed" },
    { Type: "Subtitle", Index: 0, Language: "fre", IsForced: true },
    { Type: "Subtitle", Index: 4, Language: "jpn", IsForced: true, Title: "Signature" },
    { Type: "Subtitle", Index: 5, Title: "Forced", DisplayTitle: "sign" },
  ],
];
const AUDIO_INDEXES = [1, 2, 3, 0, 99, -1, 1.5];
const SUBTITLE_INDEXES: Array<number | null> = [null, -1, -0.5, 0, 1, 3, 4, 5, 99];
const CHOICE_INPUTS: ParityInput<ChoiceInput>[] = [];
STREAMS.forEach((streams, set) => {
  SUBTITLE_INDEXES.forEach((subtitleIndex, turn) => {
    for (const audioIndex of [AUDIO_INDEXES[turn % AUDIO_INDEXES.length] as number, AUDIO_INDEXES[(turn + set + 1) % AUDIO_INDEXES.length] as number]) {
      CHOICE_INPUTS.push({ name: `fichier ${set}, audio ${audioIndex}, sous-titre ${subtitleIndex}`, input: { streams, audioIndex, subtitleIndex } });
    }
  });
});

// ── Ce que dit un titre : forcée (les deux copies du motif), « signs & songs » ──
const TITLES = [
  "", "Forced", "forced", "FORCED", "English (Forced)", "Forced)", "(Forced", "Forcé", "FORCÉ", "forcé", "Forcée", "Forcées", "forcés",
  "FORCÉES", "Forcede", "forcedes", "forceds", "forcedse", "forcedx", "Forced_", "forced1", "forced-fr", "forced.srt", "forcément",
  "Pas forcément utile", "renforcé", "Enforced", "reinforced subtitles", "é-forced", "éforced", "_forced", "9forced", "forcedé",
  "forcedÀ", "forcedÖ", "forced×", "forcedØ", "forcedÞ", "forcedß", "forcedà", "forcedö", "forced÷", "forcedø", "forcedÿ", "forcedŸ",
  "forcedĀ", "forced\u212A", "forced\u017F", "forcéé", "forcéÉ", "forcée!", "force", "forcee", "forc", "forcd", "forcè", "forcÉ",
  "force\u0301", "FORCED\u00A0FR", "forced\nline", "Français - Forcé - SUBRIP", "Forcé(s)", "forcés/complets", "forces", "forcedd",
  "forced forcedx", "forcedx forced", "xforced forced", "ForcEDeS", "FORCÉS!", "\u017Forced", "forced😀", "😀forced", "for ced", "förced",
  "Signs", "signs", "SIGNS", "Sign", "Song", "Songs", "Signs & Songs", "Signs/Songs", "signs_songs", "Design", "Signature", "Signs1",
  "songs2", "asigns", "sign's", "Sing-along songs", "SONGS only", "signe", "Signé", "chansons", "Song lyrics", "\u017Figns", "s\u0131gns",
  "SİGNS", "Signs (Forced)", "Forced Signs", "forced-signs", "Songs forcés", "signsong", "sign song", "song.", "é-song", "songé",
  "Commentaire", "Complets", "SDH", "Français", "English - SUBRIP - External",
];
const forcedPreference = { jellyfinUserId: "u", libraryId: "l", audioLang: null, subtitleLang: null, subtitleMode: "forced" } satisfies LibraryPreference;
const TITLE_INPUTS: ParityInput<{ title: string }>[] = TITLES.map((title) => ({ name: `titre ${JSON.stringify(title)}`, input: { title } }));

describe("choix de pistes mémorisé — parité", () => {
  parityCases("playback/tracks.trackChoice.cases.json", CHOICE_INPUTS, choice);
  parityCases("playback/tracks.titleMarks.cases.json", TITLE_INPUTS, ({ title }) => ({
    // Le motif de `preferences.ts` : une piste que seul son titre dit forcée.
    forcedByPreferences: resolveMediaTracks(forcedPreference, [], [{ index: 7, title }]).subtitleIndex !== null,
    // Celui de `trackChoice.ts`, par le titre puis par le libellé composé.
    byTitle: choice({ streams: [{ Type: "Subtitle", Index: 2, Title: title }], audioIndex: 1, subtitleIndex: 2 }).subtitleMode,
    byDisplayTitle: choice({ streams: [{ Type: "Subtitle", Index: 2, DisplayTitle: title }], audioIndex: 1, subtitleIndex: 2 }).subtitleMode,
  }));
});
