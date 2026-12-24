/**
 * Parité du mode sélection avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/catalog/selection.rs`) : les
 * ensembles y sont des listes sans doublon, dans l'ordre d'insertion.
 */
import { describe } from "vitest";
import { prune, state, toggle, toggleAll } from "./selection";

import { parityCases } from "@tentacle-tv/core/parity";

const SELECTIONS = [[], [1], [1, 2, 3], [3, 1], [5, 6], [2], [4, 3, 2, 1]];
const PRESENTS = [[], [1], [1, 2, 3], [2, 1], [1, 1, 2], [4], [3, 2, 1, 0]];
const IDS = [1, 4, 0];
const INPUTS: Array<{ name: string; input: { selection: number[]; present: number[]; id: number } }> = [];
for (const selection of SELECTIONS) for (const present of PRESENTS) for (const id of IDS) {
  INPUTS.push({ name: `sélection [${selection.join(",")}], liste [${present.join(",")}], ligne ${id}`, input: { selection, present, id } });
}

describe("mode sélection — parité", () => {
  parityCases("offline/catalog.selection.cases.json", INPUTS, (input) => {
    const selection = new Set(input.selection);
    return {
      pruned: [...prune(selection, input.present)],
      toggled: [...toggle(selection, input.id)],
      state: state(selection, input.present),
      toggledAll: [...toggleAll(selection, input.present)],
    };
  });
});
