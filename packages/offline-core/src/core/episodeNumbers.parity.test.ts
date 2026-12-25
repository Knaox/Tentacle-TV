/**
 * Parité de la lecture des numéros d'épisode avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/snapshot/episode_numbers.rs`) :
 * `IndexNumber` et `ParentIndexNumber` d'un `item.json`, tels qu'ils partent en base.
 */
import { describe } from "vitest";
import type { DatabaseHandle } from "./adapters";
import { apply } from "./episodeNumbers";
import { encodeUtf8 } from "./utf8";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un fragment JSON brut par numéro ; null : le champ est absent. */
const NUMBERS = [null, "null", "0", "3", "3.7", "-2.5", "-0.5", "1e21", "9007199254740993", "\"3\"", "true", "[3]", "{\"a\":1}"];

const INPUTS: Array<{ name: string; input: { bytes: number[] } }> = [];
const push = (name: string, bytes: Uint8Array | number[]) => INPUTS.push({ name, input: { bytes: Array.from(bytes) } });
for (const index of NUMBERS) for (const parent of NUMBERS) {
  const fields = [["Name", "\"Épisode\""], ["IndexNumber", index], ["ParentIndexNumber", parent]].filter(([, value]) => value !== null);
  const text = `{${fields.map(([key, value]) => `"${key}":${value}`).join(",")}}`;
  push(text, encodeUtf8(text));
}
for (const text of [
  "", "null", "[]", "5", "\"x\"", "{oops", "[{\"IndexNumber\":3,\"ParentIndexNumber\":1}]",
  " {\"ParentIndexNumber\":2,\"IndexNumber\":4,\"IndexNumber\":5} ", "{\"indexNumber\":3,\"parentIndexNumber\":1}",
  "{\"IndexNumber\":3,\"ParentIndexNumber\":1}trop",
]) push(`hors gabarit ${JSON.stringify(text)}`, encodeUtf8(text));
const GOOD = Array.from(encodeUtf8("{\"IndexNumber\":3,\"ParentIndexNumber\":1}"));
push("une marque d'ordre d'octets en tête", [0xef, 0xbb, 0xbf, ...GOOD]);
push("un octet invalide dans une chaîne", Array.from(encodeUtf8("{\"Name\":\"")).concat([0xff], Array.from(encodeUtf8("\",\"IndexNumber\":7}"))));
push("un octet invalide hors d'une chaîne", [0xc3, ...GOOD]);
push("une séquence tronquée en fin", [...GOOD, 0xe2, 0x82]);

describe("numéros d'épisode — parité", () => {
  parityCases("offline/snapshot.episodeNumbers.cases.json", INPUTS, (input) => {
    let written: unknown[] | null = null;
    const db = { prepare: () => ({ run: (...params: unknown[]) => { written = params; } }) } as unknown as DatabaseHandle;
    const applied = apply(db, "item", Uint8Array.from(input.bytes));
    const [index, parent] = (written ?? [null, null]) as [number | null, number | null];
    return { applied, index, parent };
  });
});
