/**
 * Parité des rappels masquables du compte avec le cœur Rust
 * (`core/crates/tentacle-core/src/accounts/hints.rs`) — cas communs
 * `core/parity/accounts/hints.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  DISMISSIBLE_HINTS, HINT_MARK_MAX_LENGTH, LEGACY_KNOWN_HINTS, isDismissibleHint, isHintMark, normalizeDismissedHints,
  normalizeHintMarks, normalizeKnownHints, storedHintEntries, type DismissedHintMarks, type DismissibleHint,
} from "./dismissibleHints";

type Op =
  | { op: "contract" }
  | { op: "isDismissibleHint"; value?: unknown }
  | { op: "isHintMark"; value?: unknown }
  | { op: "normalize"; raw?: unknown }
  | { op: "stored"; dismissed?: unknown; marks?: unknown };

const INPUTS: ParityInput<Op>[] = [{ name: "la liste fermée, dans l'ordre du contrat", input: { op: "contract" } }];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

for (const value of [...DISMISSIBLE_HINTS, "popupPublicitaire", "TrailerHelp", "toString", "", 4, null, ["familyPin"]]) {
  add(`isDismissibleHint — ${JSON.stringify(value)}`, { op: "isDismissibleHint", value });
}
for (const value of ["1.23.0", "1.40.0+preview.abc", "a_b-c.d", "x".repeat(32), "x".repeat(33), "", "1 2", "é", "1.0/2", 12, null]) {
  add(`isHintMark — ${JSON.stringify(value)}`, { op: "isHintMark", value });
}
const RAWS: unknown[] = [
  [],
  ["familyPin", "trailerHelp"],
  ["trailerHelp", "trailerHelp", "inconnu", 3, null],
  [{ hint: "serverUpdate", mark: "1.30.0" }, "tmdbKey"],
  [{ hint: "serverUpdate", mark: "1.30.0" }, { hint: "serverUpdate", mark: "1.31.0" }, { hint: "autoQuality", mark: "pas une marque !" }],
  [{ hint: "inconnu", mark: "1.0.0" }, { mark: "1.0.0" }, { hint: "familyPin" }, ["trailerHelp"]],
  { serverUpdate: "1.40.0", familyPin: "1.30.0", inconnu: "1.0.0", tmdbKey: 3 },
  { autoQuality: "2", serverUpdate: "1", trailerHelp: "" },
  DISMISSIBLE_HINTS,
  "familyPin",
  null,
  42,
  {},
];
RAWS.forEach((raw, index) => add(`normalize — valeur ${index}`, { op: "normalize", raw }));
RAWS.forEach((dismissed, i) => {
  for (const j of [3, 4, 6, 7, 10]) add(`stored — masqués ${i}, marques ${j}`, { op: "stored", dismissed, marks: RAWS[j] });
});

function run(input: Op): unknown {
  switch (input.op) {
    case "contract": return { hints: DISMISSIBLE_HINTS, legacyKnown: LEGACY_KNOWN_HINTS, markMaxLength: HINT_MARK_MAX_LENGTH };
    case "isDismissibleHint": return isDismissibleHint(input.value);
    case "isHintMark": return isHintMark(input.value);
    case "normalize":
      return {
        dismissed: normalizeDismissedHints(input.raw),
        marks: normalizeHintMarks(input.raw),
        known: normalizeKnownHints(input.raw),
      };
    case "stored":
      return storedHintEntries(normalizeDismissedHints(input.dismissed) as DismissibleHint[], normalizeHintMarks(input.marks) as DismissedHintMarks);
  }
}

describe("rappels masquables du compte — parité", () => {
  parityCases("accounts/hints.cases.json", INPUTS, run);
});
