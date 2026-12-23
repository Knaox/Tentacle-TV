/**
 * Parité des titres cachés par le serveur avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rights/offline_hidden.rs`) : le
 * stockage relu, le verdict appliqué, la liste réduite, la comparaison.
 */
import { describe } from "vitest";
import { applyOfflineVerdict, isOfflineHidden, parseOfflineHidden, sameOfflineHidden, withoutOfflineHidden } from "./offlineHidden";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  raw: string | null;
  otherRaw: string | null;
  identity: string | null;
  hidden: string[];
  itemId: string;
  entries: Array<{ itemId: string; name: string }>;
}

const PULP = "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB";
const TOY = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ENTRIES = [{ itemId: TOY, name: "Toy Story" }, { itemId: PULP.toLowerCase(), name: "Pulp Fiction" }, { itemId: "A", name: "A" }, { itemId: "zzz", name: "Z" }];

const RAWS: Array<string | null> = [
  null, "", "{oops", "[1]", "null", "5", "\"x\"", "{}",
  JSON.stringify({ m: [PULP, "a"] }),
  JSON.stringify({ "M-1": ["x"], m1: ["y", PULP] }),
  "{\"m\":\"pas un tableau\",\"n\":[1,\"A-b\",null,\"c\",[\"d\"]],\"M\":[]}",
  JSON.stringify({ b: ["c"], 10: ["a"], 2: ["d"], autre: [TOY] }),
  JSON.stringify({ "é": ["É-È"], m: [TOY, TOY] }),
  JSON.stringify({ m: ["a", PULP], autre: ["zzz"] }),
];
const IDENTITIES: Array<string | null> = [null, "", "m", "M-1", "autre", "10", "É"];
const VERDICTS: string[][] = [[], [PULP], [PULP, PULP, TOY], ["b", "a", "B", "-a-", "A"], ["\u{1F600}", "�", "é", "z"], ["zzz"]];
const ITEMS = [PULP, TOY, "a", "ZZZ", "c"];

const INPUTS: Array<{ name: string; input: Input }> = [];
RAWS.forEach((raw, r) => IDENTITIES.forEach((identity, i) => {
  const hidden = VERDICTS[(r + i) % VERDICTS.length]!;
  INPUTS.push({
    name: `stockage ${JSON.stringify(raw)}, identité ${JSON.stringify(identity)}, verdict ${JSON.stringify(hidden)}`,
    input: { raw, otherRaw: RAWS[(r + i + 1) % RAWS.length]!, identity, hidden, itemId: ITEMS[(r + i) % ITEMS.length]!, entries: ENTRIES },
  });
}));
RAWS.forEach((raw, r) => VERDICTS.forEach((hidden, v) => {
  INPUTS.push({
    name: `stockage ${JSON.stringify(raw)}, verdict ${JSON.stringify(hidden)} pour « m »`,
    input: { raw, otherRaw: raw, identity: "m", hidden, itemId: ITEMS[(r + v) % ITEMS.length]!, entries: ENTRIES.slice(0, 1 + ((r + v) % 4)) },
  });
}));

describe("titres cachés par le serveur — parité", () => {
  parityCases("offline/rights.offlineHidden.cases.json", INPUTS, (input) => {
    const parsed = parseOfflineHidden(input.raw);
    const applied = applyOfflineVerdict(parsed, input.identity ?? "", { visible: [], hidden: input.hidden, gone: [] });
    return {
      parsed,
      parsedKeys: Object.keys(parsed),
      applied,
      appliedKeys: Object.keys(applied),
      hiddenBefore: isOfflineHidden(parsed, input.identity, input.itemId),
      hiddenAfter: isOfflineHidden(applied, input.identity, input.itemId),
      keptBefore: withoutOfflineHidden(parsed, input.identity, input.entries),
      keptAfter: withoutOfflineHidden(applied, input.identity, input.entries),
      sameAsOther: sameOfflineHidden(parsed, parseOfflineHidden(input.otherRaw)),
      sameAfter: sameOfflineHidden(parsed, applied),
    };
  });
});
