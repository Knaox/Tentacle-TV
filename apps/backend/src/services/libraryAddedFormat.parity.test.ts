/**
 * Parité des MOTS d'une arrivée dans la bibliothèque avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/additions_format.rs`) — cas
 * communs `core/parity/discovery/*.cases.json`, posés au cœur par la porte.
 * En direct (sans serveur), la notification locale dit ce que dit ce fichier.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { LibItem } from "./jellyfinLibrary";
import type { PushLang } from "./pushLang";
import { composeItems, composeRequested, pushTarget, releasedSuffix } from "./libraryAddedFormat";

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

const movie = (Id: string, Name: string): LibItem => ({ Id, Name, Type: "Movie" });
const episode = (Id: string, Name: string, SeriesName: string | undefined, season?: number, number?: number, SeriesId?: string): LibItem => ({
  Id, Name, Type: "Episode", SeriesName, SeriesId, ParentIndexNumber: season, IndexNumber: number,
});

const LISTS: LibItem[][] = [
  [],
  [movie("m1", "Dune")],
  [movie("m1", "Dune"), movie("m2", "Charade")],
  [movie("m1", "Dune"), movie("m2", "Dune")],
  [movie("m1", "A"), movie("m2", "B"), movie("m3", "C"), movie("m4", "D"), movie("m5", "E")],
  [episode("e1", "Felina", "Breaking Bad", 5, 16, "s1")],
  [episode("e1", "Breaking Bad", "Breaking Bad", 1, 1, "s1")],
  [episode("e1", "Pilote", undefined, 1, 1)],
  [episode("e1", "Sans numéro", "Série", undefined, 3, "s1")],
  [episode("e1", "Épisode 100", "Longue", 12, 104, "s1")],
  [episode("e1", "Un", "The Bear", 2, 1, "s1"), episode("e2", "Deux", "The Bear", 2, 2, "s1")],
  [episode("e1", "Un", "The Bear", 2, 1, "s1"), episode("e2", "Deux", "The Bear", 3, 1, "s1")],
  [episode("e1", "Un", "The Bear", undefined, 1, "s1"), episode("e2", "Deux", "The Bear", undefined, 2, "s1")],
  [movie("m1", "Dune"), episode("e1", "Un", "The Bear", 2, 1, "s1"), episode("e2", "Deux", "The Bear", 2, 2, "s1"), episode("e3", "Felina", "Breaking Bad", 5, 16, "s2")],
  [episode("e1", "Un", "The Bear", 2, 1, "s1"), movie("m1", "Dune"), episode("e2", "Felina", "Breaking Bad", 5, 16, "s2"), movie("m2", "Charade"), movie("m3", "Sintel")],
  [{ Id: "s1", Name: "The Bear", Type: "Series" }, { Id: "x", Name: "Saison 1", Type: "Season" }],
  [movie("m1", ""), movie("m2", "Dune")],
  [episode("e1", "Un", "The Bear", 2, 1, "s1"), episode("e2", "Autre", "Autre série", 1, 1, "s2")],
  [episode("e1", "Un", "The Bear", 2, 1, "s1"), episode("e2", "Deux", "The Bear", 2, 2, "s1"), episode("e3", "Sans série", "Orpheline", 1, 1)],
  [episode("e1", "Un", "The Bear", 2, 1, ""), movie("m1", "Dune")],
];

const WITH_LANG: Array<{ items: LibItem[]; lang?: PushLang }> = [
  ...LISTS.map((items) => ({ items })),
  ...LISTS.map((items) => ({ items, lang: "en" as PushLang })),
  { items: LISTS[1], lang: "fr" },
];

describe("mots d'une arrivée dans la bibliothèque — parité", () => {
  parityCases("discovery/composeItems.cases.json", named(WITH_LANG), ({ items, lang }) => composeItems(items, lang));
  parityCases("discovery/composeRequested.cases.json", named(WITH_LANG), ({ items, lang }) => composeRequested(items, lang));
  // Rien à ouvrir : `null` dans les cas communs (JSON n'a pas d'`undefined`).
  parityCases("discovery/pushTarget.cases.json", named(LISTS.map((items) => ({ items }))), ({ items }) => pushTarget(items) ?? null);
  parityCases(
    "discovery/releasedSuffix.cases.json",
    named<{ gender: "m" | "f"; plural: boolean }>([
      { gender: "m", plural: false }, { gender: "f", plural: false }, { gender: "m", plural: true }, { gender: "f", plural: true },
    ]),
    ({ gender, plural }) => releasedSuffix(gender, plural),
  );
});
