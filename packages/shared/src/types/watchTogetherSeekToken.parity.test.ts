/**
 * Parité du jeton de seek avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/seek_token.rs`) — cas communs
 * `core/parity/watch_together/seek_token.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { formatWtSeekToken, isStaleWtSeekToken, parseWtSeekToken } from "./watchTogetherSeekToken";

const PAIRS: Array<[unknown, unknown]> = [
  ["ab12cd34:7", "ab12cd34:9"], ["ab12cd34:9", "ab12cd34:9"], ["ab12cd34:10", "ab12cd34:9"], ["ab12cd34:7", "zz:9"],
  ["wt:1", "wt:1"], ["a:0", "a:0"], ["a:000000007", "a:8"], ["abcdefghijklmnop:1", "abcdefghijklmnop:2"],
  ["abcdefghijklmnopq:1", "abcdefghijklmnopq:2"], ["a:1234567890", "a:1"], ["A1:3", "a1:4"], ["a-b:3", "a-b:4"],
  [":3", ":4"], ["a:", "a:1"], ["a:1:2", "a:3"], ["a:1\n", "a:2"], [" a:1", "a:2"], ["a:1.5", "a:2"], ["a:-1", "a:2"],
  ["a:٣", "a:2"], ["é:1", "é:2"], [null, "a:1"], ["a:1", null], [42, "a:1"], [{ device: "a", seq: 1 }, "a:1"], ["", ""],
  ["a:1", "a:1x"], ["0:0", "0:1"],
];

const INPUTS: ParityInput<{ candidate: unknown; latest: unknown }>[] = PAIRS.map(([candidate, latest]) => ({
  name: `${JSON.stringify(candidate)} face à ${JSON.stringify(latest)}`,
  input: { candidate, latest },
}));

describe("jeton de seek — parité", () => {
  parityCases("watch_together/seek_token.cases.json", INPUTS, ({ candidate, latest }) => {
    const parsed = parseWtSeekToken(candidate);
    return { parsed, formatted: parsed ? formatWtSeekToken(parsed) : null, stale: isStaleWtSeekToken(candidate, latest) };
  });
});
