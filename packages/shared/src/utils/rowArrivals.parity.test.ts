/**
 * Parité des clés et des arrivées d'une rangée avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/rows.rs`) : intentions
 * `library.rowKeys` et `library.rowShift`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { rowItemKeys, rowShift } from "./rowArrivals";

const KEYS: ParityInput<{ ids: string[] }>[] = [
  { name: "rangée vide", input: { ids: [] } },
  { name: "titres distincts", input: { ids: ["a", "b", "c"] } },
  { name: "un doublon", input: { ids: ["a", "b", "a"] } },
  { name: "un titre trois fois, un autre deux", input: { ids: ["a", "a", "b", "a", "b", "c"] } },
  { name: "un identifiant qui ressemble à une clé de doublon", input: { ids: ["a~2", "a", "a", "a~2"] } },
  { name: "identifiant vide", input: { ids: ["", "", "x"] } },
];

const SHIFTS: ParityInput<{ previous: string[] | null; next: string[] }>[] = [
  { name: "pas de version précédente", input: { previous: null, next: ["a", "b"] } },
  { name: "depuis une rangée vide", input: { previous: [], next: ["a", "b"] } },
  { name: "rien n'a bougé", input: { previous: ["a", "b", "c"], next: ["a", "b", "c"] } },
  { name: "une arrivée en tête décale tout", input: { previous: ["a", "b", "c"], next: ["n", "a", "b", "c"] } },
  { name: "une arrivée au milieu", input: { previous: ["a", "b", "c"], next: ["a", "n", "b", "c"] } },
  { name: "un départ", input: { previous: ["a", "b", "c"], next: ["b", "c"] } },
  { name: "deux arrivées, un départ, un échange", input: { previous: ["a", "b", "c", "d"], next: ["n1", "c", "b", "n2", "d"] } },
  { name: "vers une rangée vide", input: { previous: ["a"], next: [] } },
  { name: "tout est remplacé", input: { previous: ["a", "b"], next: ["x", "y", "z"] } },
  { name: "une clé en double dans la nouvelle version", input: { previous: ["a", "b"], next: ["n", "n", "b", "a", "a"] } },
  { name: "une clé en double dans l'ancienne version", input: { previous: ["a", "a", "b"], next: ["a", "b", "a"] } },
];

describe("clés et arrivées d'une rangée — parité", () => {
  parityCases("library/row-keys.cases.json", KEYS, ({ ids }) => rowItemKeys(ids));
  parityCases("library/row-shift.cases.json", SHIFTS, ({ previous, next }) => {
    const shift = rowShift(previous, next);
    return { arrived: [...shift.arrived], moved: [...shift.moved].map(([key, by]) => ({ key, by })) };
  });
});
