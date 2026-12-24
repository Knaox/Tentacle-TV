/**
 * Parité des codes et des noms de langues avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/local_playback/{lang_subtags,lang_names}.rs`) :
 * les deux tables, le sous-tag primaire, le nom affiché.
 */
import { describe } from "vitest";
import { LANGUAGE_NAMES, languageDisplayName } from "./langNames";
import { LANGUAGE_CODE_GROUPS, primaryLangSubtag } from "./langSubtags";

import { parityCases } from "@tentacle-tv/core/parity";

const ODD_CODES: Array<string | null> = [null, "", "FR", "Fre", "FRA", "xx", "x", "xyz", "fr-BE", "zz", "É", "en ", " en", "e1", "EN", "ab", "abc", "fil", "scc", "und", "mul", "zxx", "éé"];
const CODES: Array<string | null> = [...LANGUAGE_CODE_GROUPS.flat(), ...ODD_CODES];
const CODE_INPUTS = CODES.map((code) => ({ name: `code ${JSON.stringify(code)}`, input: { code } }));

const ODD_TAGS: Array<string | null> = [
  null, "", " ", " fr ", "fre", "fra", "FRE", "jpn", "ger", "deu", "chi", "zho", "fr-be", "FR_be", "fr_BE", "fre-CA", "fra_ch", "ger-AT", "de-ch", "nl-be", "dut-BE",
  "zh-hant", "zh_Hant_TW", "zh-TW-Hant", "zho-Hans", "chi-hans-cn", "zh-CN", "pt-br", "por-PT", "pt-AO", "es-419", "spa-419", "es-MX", "es-ES", "en-us-posix",
  "en-GB-oxendict", "en-001", "fr-XX", "fr-", "-fr", "fr--BE", "fr-B", "fr-BEL", "sr-Latn", "sr-Latn-RS", "xx", "xyz", "x", "und", "mul", "zxx", "qaa-QM", "É-FR", "tlh",
  "fr-FRAN", "fr-1234", "fr-12", "en-AU", "eng-au", "fil", "tgl-PH", "nb-NO", "nob", "no", "nn",
];
const TAGS: Array<string | null> = [...Object.keys(LANGUAGE_NAMES), ...ODD_TAGS];
const LOCALES = ["fr", "en", "FR-ca", "de", "", "fr-BE", "English"];
const NAME_INPUTS: Array<{ name: string; input: { tag: string | null; locale: string } }> = [];
TAGS.forEach((tag, t) => {
  for (const locale of [LOCALES[t % 2]!, LOCALES[2 + (t % (LOCALES.length - 2))]!]) {
    NAME_INPUTS.push({ name: `${JSON.stringify(tag)} en ${JSON.stringify(locale)}`, input: { tag, locale } });
  }
});

describe("codes et noms de langues — parité", () => {
  parityCases("offline/localPlayback.langSubtags.cases.json", CODE_INPUTS, (input) => primaryLangSubtag(input.code ?? undefined));
  parityCases("offline/localPlayback.langNames.cases.json", NAME_INPUTS, (input) => languageDisplayName(input.tag ?? undefined, input.locale));
  parityCases("offline/localPlayback.langTables.cases.json", [{ name: "les deux tables", input: {} }], () => ({
    groups: LANGUAGE_CODE_GROUPS,
    names: Object.entries(LANGUAGE_NAMES).map(([key, names]) => [key, names.fr, names.en]),
  }));
});
