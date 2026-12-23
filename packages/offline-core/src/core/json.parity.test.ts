/**
 * Parité de la lecture prudente d'un JSON avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/json.rs`) : ce qui n'est pas
 * du JSON vaut `null`, et chaque lecteur (`asRecord`, `asArray`, `asInteger`,
 * `asString`, `field`) rend la valeur ou rien.
 *
 * Les clés HÉRITÉES d'un objet JavaScript (`constructor`, `__proto__`,
 * `toString`…) n'y sont pas : `field` les rendrait, aucun appelant ne les lit.
 */
import { describe } from "vitest";
import { asArray, asInteger, asRecord, asString, field, parseJson, parseJsonText } from "./json";
import { encodeUtf8 } from "./utf8";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  /** Le texte à analyser ; `null` : ce sont des octets. */
  text: string | null;
  bytes: number[] | null;
  key: string;
}

const TEXTS = [
  "{}", "[]", "null", "true", "false", "0", "-0", "3", "1.5", "-2.5", "-0.5", "1e21", "1e-7", "36000000000", "9007199254740993",
  "\"texte\"", "\"\"", "\" \"", "\"\\u00e9\\n\"", "\"é😀\"",
  "{\"a\":1}", "{\"a\":1.9}", "{\"a\":-1.9}", "{\"a\":\"x\"}", "{\"a\":\"\"}", "{\"a\":null}", "{\"a\":true}", "{\"a\":[1,2]}", "{\"a\":{\"b\":2}}",
  "{\"b\":1,\"10\":2,\"a\":3,\"2\":4}", "{\"a\":1,\"b\":2,\"a\":\"dernier\"}", "{\"\":7}", "{\"é\":\"accent\"}",
  "[1,2,3]", "[{\"a\":1}]", "[[]]", " \n{\"a\" : 1}\t", "{\"IndexNumber\":4,\"ParentIndexNumber\":2,\"Name\":\"Épisode\"}",
  "", " ", "{", "{oops", "{'a':1}", "[1,]", "{\"a\":1,}", "{\"a\":}", "NaN", "undefined", "Infinity", "01", "1.", ".5", "+1", "\"a", "nul", "TRUE",
  "{\"a\":1}x", "// c\n{}", "﻿{}", "{\"a\":1}{\"a\":2}",
];
const KEYS = ["a", "b", "10", "", "é", "IndexNumber", "length", "absent"];

const INPUTS: Array<{ name: string; input: Input }> = [];
TEXTS.forEach((text, index) => {
  for (const key of new Set([KEYS[index % KEYS.length]!, "a"])) {
    INPUTS.push({ name: `texte ${JSON.stringify(text)} · champ ${JSON.stringify(key)}`, input: { text, bytes: null, key } });
  }
});
const AIMED: Array<[string, string]> = [
  ["[1,2,3]", "length"], ["\"texte\"", "length"], ["[{\"a\":1}]", "0"], ["{\"b\":1,\"10\":2,\"a\":3,\"2\":4}", "10"],
  ["{\"\":7}", ""], ["{\"é\":\"accent\"}", "é"], ["{\"a\":{\"b\":2}}", "b"], ["{\"A\":1}", "a"], ["null", "a"],
];
for (const [text, key] of AIMED) {
  INPUTS.push({ name: `visé — texte ${JSON.stringify(text)} · champ ${JSON.stringify(key)}`, input: { text, bytes: null, key } });
}
const quoted = (inner: number[]): number[] => [...encodeUtf8("{\"a\":\""), ...inner, ...encodeUtf8("\"}")];
const BYTES: Array<[string, number[]]> = [
  ["rien", []],
  ["un objet simple", [...encodeUtf8("{\"a\":\"é😀\"}")]],
  ["une marque d'ordre d'octets en tête", [0xef, 0xbb, 0xbf, ...encodeUtf8("{\"a\":1}")]],
  ["deux marques d'ordre d'octets", [0xef, 0xbb, 0xbf, 0xef, 0xbb, 0xbf, ...encodeUtf8("{\"a\":1}")]],
  ["une marque d'ordre d'octets seule", [0xef, 0xbb, 0xbf]],
  ["un octet invalide dans une chaîne", quoted([0xff])],
  ["un octet invalide hors d'une chaîne", [0xc3, ...encodeUtf8("{\"a\":1}")]],
  ["une séquence tronquée dans une chaîne", quoted([0xe2, 0x82])],
  ["une séquence tronquée en fin", [...encodeUtf8("{\"a\":1}"), 0xe2, 0x82]],
  ["une forme trop longue", quoted([0xc0, 0x80])],
  ["un demi-couple encodé", quoted([0xed, 0xa0, 0x80])],
  ["au-delà d'Unicode", quoted([0xf4, 0x90, 0x80, 0x80])],
  ["cinq octets", quoted([0xf8, 0x88, 0x80, 0x80, 0x80])],
  ["une suite seule", quoted([0x80, 0xbf])],
  ["quatre octets valides", quoted([0xf0, 0x9f, 0x98, 0x80])],
  ["quatre octets tronqués à trois", quoted([0xf0, 0x9f, 0x98])],
];
for (const [name, bytes] of BYTES) INPUTS.push({ name: `octets — ${name}`, input: { text: null, bytes, key: "a" } });

function shape(value: unknown) {
  return {
    json: JSON.stringify(value) ?? null,
    record: asRecord(value) !== null,
    arrayLength: asArray(value)?.length ?? null,
    integer: asInteger(value),
    string: asString(value),
  };
}

describe("lecture prudente d'un JSON — parité", () => {
  parityCases("offline/engine.json.cases.json", INPUTS, ({ text, bytes, key }) => {
    const parsed = bytes === null ? parseJsonText(text ?? "") : parseJson(Uint8Array.from(bytes));
    const inner = field(parsed, key);
    return { value: shape(parsed), field: inner === undefined ? null : shape(inner) };
  });
});
