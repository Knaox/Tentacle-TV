/**
 * Parité des langues d'un média avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/stream_languages.rs`) — cas
 * communs `core/parity/playback/tracks.languageCode.cases.json` et
 * `tracks.streamLanguages.cases.json`.
 *
 * Le NOM d'une langue vient d'`Intl.DisplayNames` (les données d'ICU), que le
 * cœur n'embarque pas. La parité porte donc sur ce qui n'en dépend pas : le
 * code ramené à deux lettres, le repli de la règle sans `Intl.DisplayNames`
 * (le code en capitales), et la liste des codes que la règle demande à
 * `Intl.DisplayNames` de nommer (lue par un `DisplayNames` qui rend son code).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaStream } from "../types/media";
import { languageName, normalizeLanguageCode, streamLanguages } from "./streamLanguages";

const intl = Intl as unknown as { DisplayNames?: unknown };
/** Joue `run` avec un autre `Intl.DisplayNames` (ou aucun), puis le remet. */
function withDisplayNames<T>(replacement: unknown, run: () => T): T {
  const saved = intl.DisplayNames;
  intl.DisplayNames = replacement;
  try {
    return run();
  } finally {
    intl.DisplayNames = saved;
  }
}
/** Un `Intl.DisplayNames` qui « nomme » un code par ce code, marqué. */
const ECHO = function EchoDisplayNames(this: { of: (code: string) => string }) {
  this.of = (code) => `=${code}`;
};

const CODES: Array<string | null | undefined> = [
  undefined, null, "", " ", "und", "UND", " Und ", "mis", "zxx", "mul", "fre", "FRE", " fre ", "fra", "ger", "deu", "eng", "jpn", "chi",
  "zho", "nob", "nor", "ice", "isl", "per", "slo", "tel", "fr", "FR", "Fr", "pt-br", "PT-BR", "pt-BR", "zh-hans", "zh-Hans-CN", "en-",
  "en-us1", "es-419", "sr-latn", "e", "eng-us", "xx1", "xxx", "tlh", "x1", "1x", "f r", "fr_fr", "-fr", "fr--x", "français", "french",
  "İ", "\u017Fr", "\u212Ar", "\u00A0fre\uFEFF", "\u0085fre", "fr\n", "\tjpn\r\n", "fre\u2028", "ab-c d", "é", "fr-é", "aa", "zz-9",
];
const CODE_INPUTS: ParityInput<{ code?: string | null }>[] = CODES.map((code) => ({
  name: `code ${JSON.stringify(code)}`,
  input: JSON.parse(JSON.stringify({ code })) as { code?: string | null },
}));

type Stream = { Type?: string; Language?: string | null; Index?: number };
/** Des pistes en tous genres, dans un ordre qui tourne : doublons par forme (fre / fra / fr), codes muets, casse. */
const POOL: Stream[] = [
  { Type: "Video", Language: "eng" }, { Type: "Audio", Language: "fre" }, { Type: "Audio", Language: "eng" }, { Type: "Audio", Language: "fra" },
  { Type: "Subtitle", Language: "eng" }, { Type: "Subtitle", Language: "und" }, { Type: "Audio", Language: "FR" }, { Type: "Subtitle", Language: "pt-BR" },
  { Type: "Audio" }, { Type: "Subtitle", Language: null }, { Type: "Audio", Language: "jpn" }, { Type: "Subtitle", Language: "pt-br" },
  { Type: "audio", Language: "ita" }, { Type: "Audio", Language: " ger " }, { Type: "Subtitle", Language: "deu" }, { Type: "Subtitle", Language: "zxx" },
  { Type: "Audio", Language: "zh-hans-cn" }, { Type: "Subtitle", Language: "chi" }, { Type: "Audio", Language: "" }, { Type: "Subtitle", Language: "zho" },
  { Language: "spa" }, { Type: "Audio", Language: "nob" }, { Type: "Audio", Language: "nor" }, { Type: "Subtitle", Language: "xx1" },
  { Type: "EmbeddedImage", Language: "kor" }, { Type: "Subtitle", Language: "Français" }, { Type: "Audio", Language: "pt" }, { Type: "Subtitle", Language: "JPN" },
];
const STREAM_INPUTS: ParityInput<{ streams?: Stream[] | null; type: "Audio" | "Subtitle" }>[] = [
  { name: "sans pistes (absentes)", input: { type: "Audio" } },
  { name: "sans pistes (null)", input: { streams: null, type: "Subtitle" } },
  { name: "aucune piste", input: { streams: [], type: "Audio" } },
  { name: "toutes les pistes, audio", input: { streams: POOL, type: "Audio" } },
  { name: "toutes les pistes, sous-titres", input: { streams: POOL, type: "Subtitle" } },
];
for (let start = 0; start < POOL.length; start++) {
  for (const length of [3, 9]) {
    const streams = Array.from({ length }, (_, offset) => ({ ...POOL[(start + offset * (length === 3 ? 5 : 1)) % POOL.length], Index: offset }));
    const type = (start + length) % 2 === 0 ? "Audio" : "Subtitle";
    STREAM_INPUTS.push({ name: `pistes ${start} (${length}), ${type}`, input: { streams, type } });
  }
}

describe("langues d'un média — parité", () => {
  parityCases("playback/tracks.languageCode.cases.json", CODE_INPUTS, ({ code }) => ({
    code: normalizeLanguageCode(code),
    // Sans `Intl.DisplayNames` (Hermes, vieux moteurs) : le code en capitales.
    fallbackName: typeof code === "string" ? withDisplayNames(undefined, () => languageName(code, "fr")) : null,
  }));
  parityCases("playback/tracks.streamLanguages.cases.json", STREAM_INPUTS, ({ streams, type }) => ({
    withoutIntl: withDisplayNames(undefined, () => streamLanguages(streams as MediaStream[] | null | undefined, type, "fr")),
    // Les codes que la règle demande à `Intl.DisplayNames` de nommer, dans l'ordre.
    codes: withDisplayNames(ECHO, () => streamLanguages(streams as MediaStream[] | null | undefined, type, "en")).map((name) => name.slice(1)),
  }));
});
