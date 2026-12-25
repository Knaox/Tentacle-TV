/**
 * Parité des règles pures des side-cars de sous-titres avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/subs.rs`) : l'étiquette
 * nettoyée, la liste relue de la base, et le chemin du fichier — figé, sans
 * quoi les sous-titres déjà gardés deviendraient invisibles.
 */
import { describe } from "vitest";
import { parseSpecs, sanitizeTag, subtitleRelPath, type SubtitleSpec } from "./subs";

import { parityCases } from "@tentacle-tv/core/parity";

const TAGS = [
  "", "fre", "FRE", "fre-forced", "Fre-Forced-SDH", "../evil/FR", "und", "UND", "-", "---", "a b", " fre ", "fre\n", "A_B.c", "0123456789",
  "é", "ÉCOLE", "日本語", "fr😀en", "ı", "\u212A", "ﬁ", "pt_BR", "zh-Hant-TW", "x".repeat(39), "x".repeat(40), "x".repeat(41), "x".repeat(100),
  "X".repeat(45), "é".repeat(50) + "a".repeat(45), "a-".repeat(30), "%2e%2e", "fre/../../etc", "C:\\fre", "fre.srt", "\u0000fre", "FRE\u0301",
];

const LISTS = [
  "pas du json", "", "null", "{}", "[]", "5", "\"x\"", "[", "[{\"index\":3,\"format\":\"srt\",\"langTag\":\"fre\"}",
  "[{\"index\":3,\"format\":\"srt\",\"langTag\":\"fre\"}]",
  "[{\"format\":\"srt\"},{\"index\":1,\"format\":\"vtt\",\"langTag\":\"eng\"}]",
  "[{\"index\":3.9,\"format\":\"ass\"}]", "[{\"index\":-0.5,\"format\":\"srt\",\"langTag\":\"\"}]", "[{\"index\":-7,\"format\":\"srt\"}]",
  "[{\"index\":1e21,\"format\":\"srt\"}]", "[{\"index\":0,\"format\":\"vtt\",\"langTag\":\"fre\"}]",
  "[{\"index\":\"3\",\"format\":\"srt\"}]", "[{\"index\":null,\"format\":\"srt\"}]", "[{\"index\":true,\"format\":\"srt\"}]", "[{\"index\":[3],\"format\":\"srt\"}]",
  "[{\"index\":3,\"format\":\"\"}]", "[{\"index\":3,\"format\":7}]", "[{\"index\":3,\"format\":null}]", "[{\"index\":3}]",
  "[{\"index\":3,\"format\":\"srt\",\"langTag\":5}]", "[{\"index\":3,\"format\":\"srt\",\"langTag\":null}]",
  "[{\"index\":3,\"format\":\"SRT\",\"langTag\":\"FRE\"}]", "[{\"index\":3,\"format\":\"pgs\",\"langTag\":\"../x\"}]",
  "[null,5,\"x\",[],true,{\"index\":2,\"format\":\"vtt\",\"langTag\":\"a\"}]", "[[{\"index\":3,\"format\":\"srt\"}]]",
  "{\"index\":3,\"format\":\"srt\"}", "[{\"Index\":3,\"Format\":\"srt\",\"LangTag\":\"fre\"}]",
  "[{\"index\":3,\"format\":\"srt\",\"langTag\":\"fre\",\"extra\":true}]", "[{\"langTag\":\"fre\",\"format\":\"srt\",\"index\":3}]",
  "[{\"index\":3,\"format\":\"srt\",\"index\":4}]", " [ { \"index\" : 3 , \"format\" : \"srt\" } ] ",
  "[{\"index\":0,\"format\":\"vtt\",\"langTag\":\"fre\"},{\"index\":0,\"format\":\"vtt\",\"langTag\":\"fre\"}]",
  "[{\"index\":2,\"format\":\"srt\",\"langTag\":\"fre\"},{\"index\":5,\"format\":\"ass\",\"langTag\":\"eng-sdh\"},{\"index\":9,\"format\":\"vtt\",\"langTag\":\"und\"}]",
  "[{\"index\":3,\"format\":\"srt\",\"langTag\":\"é😀\"}]",
];

const ITEM_IDS = ["i1", "0123456789abcdef0123456789abcdef", "", "a/b", "é"];
const INDEXES = [0, 3, 12, -1, 1.5, 1e21, 1e-7, 123456789];
const FORMATS = ["srt", "ass", "vtt", "pgs", "", "SRT"];
const PATHS: Array<{ name: string; input: { itemId: string; spec: SubtitleSpec } }> = [];
INDEXES.forEach((index, i) => {
  FORMATS.forEach((format, f) => {
    const itemId = ITEM_IDS[(i + f) % ITEM_IDS.length]!;
    const langTag = TAGS[(i * FORMATS.length + f) % TAGS.length]!;
    PATHS.push({ name: `${JSON.stringify(itemId)} · piste ${index} · ${JSON.stringify(format)} · ${JSON.stringify(langTag.slice(0, 20))}`, input: { itemId, spec: { index, format, langTag } } });
  });
});
PATHS.push({ name: "l'exemple du test : l'étiquette reste confinée", input: { itemId: "i1", spec: { index: 3, format: "srt", langTag: "../fre" } } });

describe("side-cars de sous-titres — parité", () => {
  parityCases("offline/engine.sanitizeTag.cases.json", TAGS.map((tag) => ({ name: JSON.stringify(tag.slice(0, 48)), input: { tag } })), ({ tag }) => sanitizeTag(tag));
  parityCases("offline/engine.parseSpecs.cases.json", LISTS.map((json) => ({ name: json.slice(0, 80), input: { json } })), ({ json }) => parseSpecs(json));
  parityCases("offline/engine.subtitleRelPath.cases.json", PATHS, ({ itemId, spec }) => subtitleRelPath(itemId, spec));
});
