/**
 * Parité des versions d'un titre avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/versions.rs`), et de sa
 * primitive `localeCompare(…, undefined, { numeric: true })` (`js_collate.rs`).
 *
 * ⚠️ `undefined` désigne la langue DU SYSTÈME : ces cas valent pour l'ordre de
 * la racine CLDR (anglais, français…), celui que rend le cœur. Ils ne sortent
 * pas du répertoire de sa table (latin, marques combinantes, ponctuation
 * courante) : au-delà, le cœur approche l'ordre (dit dans `js_collate.rs`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { mediaVersions, pickMediaSource } from "./mediaVersions";

/** Hasard reproductible (xorshift32) : les mêmes cas à chaque passage. */
function seeded(seed: number): (bound: number) => number {
  let state = seed >>> 0;
  return (bound) => {
    state ^= state << 13; state >>>= 0;
    state ^= state >>> 17;
    state ^= state << 5; state >>>= 0;
    return state % bound;
  };
}
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => from + index);
/** Ce qui porte un chiffre sans en être un (², ½…) et « ŉ » sortent de la table du cœur. */
const OUT_OF_TABLE = new Set([0xb2, 0xb3, 0xb9, 0xbc, 0xbd, 0xbe, 0x149]);
const REPERTOIRE = [
  ...range(0x09, 0x0d), ...range(0x20, 0x7e), 0x85, ...range(0xa0, 0x17f), ...range(0x300, 0x36f),
  ...range(0x2010, 0x2027), ...range(0x2030, 0x203a), 0x20ac, 0x2122, 0x01, 0x7f, 0x200b, 0xfeff,
].filter((code) => !OUT_OF_TABLE.has(code)).map((code) => String.fromCodePoint(code));

const LABELS = [
  "1080p", "720p", "2160p", "4K", "4k", "4K HDR", "Director's Cut", "Director’s Cut", "director's cut", "Théâtrale",
  "Theatrale", "Théâtrale", "THÉÂTRALE", "Version 1", "Version 2", "Version 10", "Version 02", "version 2",
  "Extended", "Extended Cut", "Édition spéciale", "Edition speciale", "Remux", "REMUX", "remux-1080p", "Blu-ray", "Bluray",
  "Blu ray", "WEB-DL", "x264", "x265", "h.264", "H264", "10bit", "8bit", "HDR10+", "HDR10", "3D", "", " ", "1080i", "1080P",
  "Œuvre", "Oeuvre", "Straße", "Strasse", "naïve", "naive", "Ångström", "Zoë", "Łódź", "Lodz", "[1080p]", "(1080p)",
  "1080p (2)", "1080p (10)", "007", "7", "7a", "1.5", "1.10", "l·l", "ŀl", "ȩ́", "ȩ́",
];
const FAMILIES = [
  "eéèêëEÉÈ́̀", "aàâäåAÅæÆªa", "oöøØœŒ0O", "sßSſ5", "'‘’‚‛\"“”", "  -_‐–.",
  "0123456789", "lŀĿL·łŁ", "dđðÐĐD", "iıİIĳĲj", "nñŋŊN", "̴̧̨̛̣́﻿e",
];
const COMPARE_INPUTS: ParityInput<[string, string]>[] = [];
const pair = (a: string, b: string) => COMPARE_INPUTS.push({ name: `${JSON.stringify(a)} · ${JSON.stringify(b)}`, input: [a, b] });
// Chaque libellé face aux cinq suivants, dans les deux sens.
LABELS.forEach((label, index) => {
  for (let step = 1; step <= 5; step++) {
    const other = LABELS[(index + step * 7) % LABELS.length];
    if (step % 2 === 0) pair(other, label);
    else pair(label, other);
  }
});
const random = seeded(20261112);
const word = (alphabet: string[], max: number) => Array.from({ length: random(max) }, () => alphabet[random(alphabet.length)]).join("");
// Des familles (casse, accents, guillemets, chiffres) : chaque niveau de la collation tranche.
for (let index = 0; index < 220; index++) {
  const family = [...FAMILIES[random(FAMILIES.length)], ...FAMILIES[random(FAMILIES.length)]];
  pair(word(family, 5), word(family, 5));
}
// Tout le répertoire, par petits alphabets, et des nombres longs.
for (let index = 0; index < 160; index++) {
  const alphabet = Array.from({ length: 2 + random(4) }, () => (random(4) === 0 ? String(random(10)) : REPERTOIRE[random(REPERTOIRE.length)]));
  pair(word(alphabet, 7), word(alphabet, 7));
}
for (let index = 0; index < 60; index++) {
  const digits = () => Array.from({ length: 1 + random(index % 6 === 0 ? 28 : 5) }, () => String(random(index % 3 === 0 ? 2 : 10))).join("");
  const left = `${digits()}${["", "p", " ", "x", "é"][random(5)]}${random(2) ? digits() : ""}`;
  pair(left, random(2) ? left.replace(/\d/, () => String(random(10))) : `${"0".repeat(random(3))}${left}`);
}

type Source = { Id: string; Name?: string | null; MediaStreams?: Array<Record<string, unknown>> | null };
const NAMES = [
  undefined, null, "", "  ", " 1080p ", "4K", "Director's Cut", "director's cut", "Version 10", "Version 2", "720P", "1080px",
  "x1080p", "12345p", "480p_", "2160p HDR", "Édition spéciale", "Extended", "Théâtrale", "576p-remux", "99p", "1080 p",
];
const STREAMS: Array<Source["MediaStreams"]> = [
  undefined, null, [], [{ Type: "Audio", Height: 4320 }], [{ Type: "Video" }], [{ Type: "Video", Height: null }],
  [{ Type: "Video", Height: 0 }], [{ Type: "Video", Height: 480 }], [{ Type: "Video", Height: 720 }],
  [{ Type: "Audio" }, { Type: "Video", Height: 1080 }], [{ Type: "Video", Height: 1080 }, { Type: "Video", Height: 2160 }],
  [{ Type: "Video", Height: 2160 }], [{ Type: "Video", Height: 1080.5 }],
];
const VERSION_INPUTS: ParityInput<Source[] | null>[] = [
  { name: "aucune liste", input: null },
  { name: "liste vide", input: [] },
  { name: "une seule source", input: [{ Id: "a", Name: "1080p" }] },
  { name: "les noms de Jellyfin", input: [{ Id: "b", Name: "720p" }, { Id: "a", Name: "1080p" }] },
  { name: "même définition : par nom", input: [{ Id: "t", Name: "Théâtrale", MediaStreams: [{ Type: "Video", Height: 1080 }] }, { Id: "d", Name: "Director's Cut", MediaStreams: [{ Type: "Video", Height: 1080 }] }] },
  { name: "sans nom ni définition", input: [{ Id: "a", Name: "", MediaStreams: [{ Type: "Video", Height: 2160 }] }, { Id: "b" }] },
  { name: "trois anonymes : l'ordre de Jellyfin tient", input: [{ Id: "c" }, { Id: "a" }, { Id: "b" }] },
];
for (let index = 0; index < 150; index++) {
  const sources: Source[] = Array.from({ length: 2 + (index % 4) }, (_, at) => ({
    Id: `s${at}`, Name: NAMES[(index * 5 + at * 3) % NAMES.length], MediaStreams: STREAMS[(index + at * 4) % STREAMS.length],
  }));
  VERSION_INPUTS.push({ name: `liste n° ${index} : ${sources.map((source) => JSON.stringify(source.Name)).join(", ")}`, input: sources });
}

const PICK_INPUTS: ParityInput<{ ids: string[] | null; versionId: string | null }>[] = [];
for (const ids of [null, [], ["a"], ["a", "b", "c"], ["b", "a", "b"]]) {
  for (const versionId of [null, "", "a", "b", "c", "inconnue", "A"]) {
    PICK_INPUTS.push({ name: `${JSON.stringify(ids)} · version ${JSON.stringify(versionId)}`, input: { ids, versionId } });
  }
}

describe("versions d'un titre — parité", () => {
  parityCases("playback/quality.jsLocaleCompare.cases.json", COMPARE_INPUTS, ([a, b]) => Math.sign(a.localeCompare(b, undefined, { numeric: true })));

  parityCases("playback/quality.mediaVersions.cases.json", VERSION_INPUTS, (input) => mediaVersions(input as Parameters<typeof mediaVersions>[0]));

  parityCases("playback/quality.pickMediaSource.cases.json", PICK_INPUTS, ({ ids, versionId }) => {
    const sources = ids?.map((Id, index) => ({ Id, index }));
    // L'index dit QUELLE source est rendue quand deux portent le même identifiant.
    return pickMediaSource(sources, versionId)?.index ?? null;
  });
});
