/**
 * Parité des sorties de « Qui regarde ? » sans serveur avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rights/picker_unreachable.rs`) —
 * toutes les entrées possibles.
 */
import { describe } from "vitest";
import type { KeepRight } from "./offlineOwner";
import { pickerUnreachableExits, type PickerUnreachableInput } from "./pickerUnreachable";

import { parityCases } from "@tentacle-tv/core/parity";

const RIGHTS: KeepRight[] = ["granted", "refused", "legacy", "unknown"];
const INPUTS: Array<{ name: string; input: PickerUnreachableInput }> = [];
for (const offlineSupported of [false, true]) for (const keepRight of RIGHTS) for (const hasContent of [null, false, true]) {
  INPUTS.push({ name: `hors ligne ${offlineSupported}, droit ${keepRight}, contenu ${hasContent}`, input: { offlineSupported, keepRight, hasContent } });
}

describe("« Qui regarde ? » sans serveur — parité", () => {
  parityCases("offline/rights.pickerUnreachable.cases.json", INPUTS, pickerUnreachableExits);
});
