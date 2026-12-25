/**
 * Parité de la relecture d'une réponse incomplète avec le cœur Rust
 * (`core/crates/tentacle-core/src/extensions/search_read.rs`,
 * `finalize_external_result`) — cas communs
 * `core/parity/extensions/finalizeExternalResult.cases.json`, posés par la porte.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ExternalSearchResult } from "@tentacle-tv/shared";
import { finalizeExternalResult } from "./useExternalSearch";

const result = (complete: boolean): ExternalSearchResult => ({
  provider: { pluginId: "guet", path: "/search", personPath: null, types: null, label: "Ailleurs", source: "Guet" },
  query: "du", correction: null, complete, items: [], moreHref: null,
});

const INPUTS: ParityInput<{ result: ExternalSearchResult | null; updates: number }>[] = [
  { result: result(false), updates: 0 }, { result: result(false), updates: 4 }, { result: result(false), updates: 5 },
  { result: result(false), updates: 9 }, { result: result(true), updates: 0 }, { result: null, updates: 7 },
].map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("relecture d'une recherche hors bibliothèque — parité", () => {
  parityCases("extensions/finalizeExternalResult.cases.json", INPUTS, ({ result: given, updates }) =>
    finalizeExternalResult(given, updates));
});
