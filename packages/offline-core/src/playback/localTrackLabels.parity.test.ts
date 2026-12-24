/**
 * Parité des libellés des pistes d'un fichier local avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/local_track_labels.rs`).
 *
 * Le cœur n'a pas `Intl.DisplayNames` : comme sous Hermes (l'app mobile), une
 * langue absente de la table rend son code brut. Le moteur du test en est donc
 * privé le temps des cas.
 */
import { afterAll, beforeAll, describe, vi } from "vitest";
import { formatLocalTrackLabel, type LocalTrackInput } from "./localTrackLabels";

import { parityCases } from "@tentacle-tv/core/parity";

const LANGS: Array<string | undefined> = [undefined, "", "fr", "fre", "fr-BE", "eng", "en-US", "jpn", "und", "UND", " ger ", "zzz", "sa", "zh-Hant", "pt_br", "straße"];
const TITLES: Array<string | undefined> = [
  undefined, "", "Forced", "forced", "FORCÉ", "Forcée", "Forcés", "forcees", "Forcedx", "Forcéz", "Forcé2", "Reinforced", "non-forced", "Forced subtitles",
  "SDH", "sdh", "CC", "[CC]", "Hearing Impaired", "hearing-impaired", "Malentendants", "malentendant", "accès", "SDHx", "Français", "français", "FRENCH",
  "Commentaire du réalisateur", "VFF - Forced", "English (SDH)", "Full [Forced] (CC)", " — Forced — ", "Forced / SDH", "Signs & Songs", "  double   espace\tici  ",
  "Titre, ; / · — -", "-- Titre --", "(  )", "Japonais", "Anglais (États-Unis)", "forcé·e", "Forcéé", "Forcedé", "FORCEES SDH CC",
];
const CODECS: Array<string | undefined> = [undefined, "", "aac", "AAC", "subrip", "mov_text", "truehd", "hdmv_pgs_subtitle", "dvd_subtitle", "pcm_s16le", "x", "wmapro", "verylongcodecname", "e-ac-3", "dtshd", "é1"];

const INPUTS: Array<{ name: string; input: { track: LocalTrackInput; locale: string; fallback: string } }> = [];
const push = (lang: string | undefined, title: string | undefined, codec: string | undefined, turn: number) => {
  const track: LocalTrackInput = {};
  if (lang !== undefined) track.lang = lang;
  if (title !== undefined) track.title = title;
  if (codec !== undefined) track.codec = codec;
  if (turn % 7 === 3) track.forced = true;
  if (turn % 7 === 5) track.forced = false;
  if (turn % 5 === 2) track.sdh = true;
  const locale = ["fr", "en", "fr-CA", "de"][turn % 4]!;
  INPUTS.push({ name: `${JSON.stringify(track)} en ${locale}`, input: { track, locale, fallback: locale.startsWith("fr") ? "Piste 3" : "Track 3" } });
};
TITLES.forEach((title, t) => LANGS.forEach((lang, l) => {
  if ((t + l) % 3 === 0) push(lang, title, CODECS[(t + l) % CODECS.length], t * LANGS.length + l);
}));
LANGS.forEach((lang, l) => CODECS.forEach((codec, c) => push(lang, TITLES[(l + c) % 4], codec, l * CODECS.length + c)));

const withoutDisplayNames = Object.fromEntries(
  Object.getOwnPropertyNames(Intl).filter((key) => key !== "DisplayNames").map((key) => [key, (Intl as unknown as Record<string, unknown>)[key]]),
);

describe("libellés des pistes d'un fichier local — parité", () => {
  beforeAll(() => vi.stubGlobal("Intl", withoutDisplayNames));
  afterAll(() => vi.unstubAllGlobals());
  parityCases("offline/localPlayback.trackLabels.cases.json", INPUTS, (input) => formatLocalTrackLabel(input.track, { locale: input.locale, fallback: input.fallback }));
});
