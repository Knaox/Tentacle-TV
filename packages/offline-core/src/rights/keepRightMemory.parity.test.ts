/**
 * Parité du dernier mot retenu sur le droit `keepOffline` avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rights/keep_right_memory.rs`) : la
 * valeur lue du stockage, et celle à y écrire.
 */
import { describe } from "vitest";
import { lastKeepRight, rememberKeepRight } from "./keepRightMemory";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  raw: string | null;
  accountId: string | null;
  right: boolean;
}

const RAWS: Array<string | null> = [
  null, "", "{oops", "[true]", "null", "true", "{}",
  "{\"abcd\":false}",
  "{\"AB-CD\":true,\"x\":\"non\",\"y\":1,\"z\":null}",
  "{\"abcd\":true,\"ABCD\":false,\"b\":true}",
  "{\"b\":false,\"10\":true,\"a\":true,\"2\":false}",
  " {\"é\" : true , \"A-\\\"b\" : false} ",
];
const ACCOUNTS: Array<string | null> = [null, "", "abcd", "AB-CD", "autre", "2", "10", "b", "É", "a\"B"];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const raw of RAWS) for (const accountId of ACCOUNTS) for (const right of [true, false]) {
  INPUTS.push({ name: `stockage ${JSON.stringify(raw)}, compte ${JSON.stringify(accountId)}, mot ${right}`, input: { raw, accountId, right } });
}

describe("dernier mot du droit keepOffline — parité", () => {
  parityCases("offline/rights.keepRightMemory.cases.json", INPUTS, (input) => ({
    last: lastKeepRight(input.raw, input.accountId),
    remembered: rememberKeepRight(input.raw, input.accountId ?? "", input.right),
  }));
});
