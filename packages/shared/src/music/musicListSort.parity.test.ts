/**
 * Parité du TRI d'une liste et de l'identité d'un titre (`sortListItems`,
 * `listAlias`) avec le cœur Rust (`octave/lists/list_sort.rs`) — cas communs
 * `core/parity/octave/list-sort.cases.json` et `list-alias.cases.json`.
 *
 * Le cœur ne compare pas les textes lui-même : l'hôte le fait (`Intl.Collator`).
 * Chaque cas porte donc le RANG que le comparateur d'ici donne à ses textes —
 * ce que l'hôte rendrait —, et le test Rust les sert à la place de l'hôte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { listAlias, sortListItems, type MusicListPrefs, type MusicListSortKey, type MusicListSubject } from "./musicListOrder";

/** Mulberry32 : un tirage reproductible. */
function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const TITLES = ["Aube", "aube", "Âme", "Zénith", "Piste 2", "Piste 10", "piste 2", "Éclair", "Eclair", "", "Océan", "100 ans", "9 vies", "été", "Etc."];
const ARTISTS = ["Artiste Un", "artiste un", "Björk", "Bjork", "ABBA", "", "Zaz", "Émile"];
const ALBUMS = ["Alpha", "alpha", "Bêta", "Beta", "", "Volume 2", "Volume 10"];
const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

interface SortInput {
  subjects: MusicListSubject[];
  prefs: MusicListPrefs;
  newcomers?: "after" | "end";
  /** Le rang que l'hôte donnerait à chaque texte du cas (deux textes égaux pour la langue : même rang). */
  collation: [string, number][];
}

function ranksOf(subjects: readonly MusicListSubject[]): [string, number][] {
  const texts = [...new Set(subjects.flatMap((s) => [s.title, s.artist, s.album]))].sort(collator.compare);
  let rank = 0;
  return texts.map((text, i) => {
    if (i > 0 && collator.compare(texts[i - 1] as string, text) !== 0) rank += 1;
    return [text, rank];
  });
}

function subjectsOf(seed: number, count: number): MusicListSubject[] {
  const rand = seeded(seed);
  const pick = <T,>(list: readonly T[]) => list[Math.floor(rand() * list.length)] as T;
  const maybe = (value: number) => (rand() < 0.25 ? null : value);
  return Array.from({ length: count }, (_, i) => ({
    key: `jf:${i}`,
    title: pick(TITLES),
    artist: pick(ARTISTS),
    album: pick(ALBUMS),
    disc: maybe(1 + Math.floor(rand() * 2)),
    track: maybe(1 + Math.floor(rand() * 4)),
    durationMs: maybe(1_000 * Math.floor(rand() * 5)),
    year: maybe(2_000 + Math.floor(rand() * 4)),
    recording: null,
    stats: rand() < 0.2 ? null : { addedAt: maybe(Math.floor(rand() * 4)), plays: Math.floor(rand() * 3), lastPlayedAt: maybe(Math.floor(rand() * 4)) },
  }));
}

const SORTS: MusicListSortKey[] = ["title", "artist", "album", "duration", "year", "added", "plays", "lastPlayed"];
const sortCase = (name: string, subjects: MusicListSubject[], prefs: MusicListPrefs, newcomers?: "after" | "end"): ParityInput<SortInput> => ({
  name,
  input: { subjects, prefs, ...(newcomers ? { newcomers } : {}), collation: ranksOf(subjects) },
});

const SORT_CASES: ParityInput<SortInput>[] = [
  ...SORTS.flatMap((sort, s) =>
    (["asc", "desc"] as const).flatMap((direction, d) =>
      [0, 1].map((n) => sortCase(`par ${sort}, ${direction}, tirage n° ${n}`, subjectsOf(100 * s + 10 * d + n, 6 + 3 * n), { sort, direction, custom: null })),
    ),
  ),
  sortCase("aucun titre", [], { sort: "title", direction: "asc", custom: null }),
  sortCase("un seul titre", subjectsOf(1, 1), { sort: "artist", direction: "desc", custom: null }),
  sortCase("tous les textes vides", subjectsOf(2, 4).map((s) => ({ ...s, title: "", artist: "", album: "" })), { sort: "album", direction: "desc", custom: null }),
  sortCase("ordre personnalisé jamais posé : l'ordre naturel", subjectsOf(3, 5), { sort: "custom", direction: "asc", custom: null }),
  sortCase("ordre personnalisé, un inconnu après son prédécesseur", subjectsOf(4, 5), { sort: "custom", direction: "asc", custom: [{ k: "jf:3" }, { k: "jf:0" }, { k: "jf:4" }] }),
  sortCase("ordre personnalisé, les inconnus à la fin", subjectsOf(4, 5), { sort: "custom", direction: "asc", custom: [{ k: "jf:3" }, { k: "jf:0" }] }, "end"),
];

type AliasInput = { recording: string | null; title: string; artist: string };
const alias = (name: string, recording: string | null, title: string, artist: string): ParityInput<AliasInput> => ({ name, input: { recording, title, artist } });
const ALIAS_CASES: ParityInput<AliasInput>[] = [
  alias("l'enregistrement fait foi", "6b9a509f-6907-4a6e-9345-2f12da09ba4b", "Aube", "Artiste Un"),
  alias("un enregistrement vide ne compte pas", "", "Aube", "Artiste Un"),
  alias("titre et artiste repliés", null, "L'Été Indien (Remasterisé 2019)", "Joe  Dassin"),
  alias("accents et casse", null, "ÉCLAIR — Ça ira !", "Björk"),
  alias("ponctuation seule", null, "?!", "…"),
  alias("ni titre ni artiste", null, "", ""),
  alias("un titre sans artiste", null, "Aube", ""),
  alias("un artiste sans titre", null, "", "ABBA"),
  alias("des chiffres", null, "99 Luftballons", "Nena 2"),
  alias("une autre écriture", null, "東京 Tokyo", "椎名林檎"),
  alias("coupé à 64 caractères", null, "Un titre vraiment très long qui n'en finit pas de s'étirer sur la ligne", "Un artiste au nom interminable"),
  alias("des espaces autour", null, "  Aube  ", "\tArtiste\n"),
  alias("un tiret et une esperluette", null, "Rock & Roll - Live", "AC/DC"),
  alias("un emoji", null, "Aube 🌅", "Artiste"),
  alias("une ligature et un eszett", null, "Cœur de pirate", "Straße"),
];

describe("tri d'une liste et identité d'un titre — parité", () => {
  parityCases("octave/list-sort.cases.json", SORT_CASES, (input) => {
    const sorted = sortListItems(input.subjects, (subject) => subject, input.prefs, ...(input.newcomers ? [input.newcomers] : []));
    return sorted.map((subject) => input.subjects.indexOf(subject));
  });
  parityCases("octave/list-alias.cases.json", ALIAS_CASES, (input) => listAlias(input.recording, input.title, input.artist));
});
