/**
 * Parité du reclassement d'une recherche élargie avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/search/text.rs`) : intention
 * `library.searchRank`.
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import { rankResults } from "./useSearchItems";


const NAMES = ["The Amazing Spider-Man 2", "Spider-Man", "Man of Steel", "Spider-Man: No Way Home", "Iron Man", "Spiderman", "Spider-Man"];
const ITEMS = NAMES.map((Name, index) => ({ Id: `i${index}`, Name, Type: "Movie" }) as MediaItem);

describe("recherche élargie reclassée — parité", () => {
  parityCases(
    "library/search-rank.cases.json",
    ["spider man", "spider-man no way", "man", "batman", "", "SPIDERMAN"].map((query): ParityInput<{ items: MediaItem[]; query: string }> => ({
      name: `« ${query} »`, input: { items: ITEMS, query },
    })).concat([{ name: "aucun titre", input: { items: [], query: "spider" } }]),
    ({ items, query }) => rankResults(items, query),
  );
});
