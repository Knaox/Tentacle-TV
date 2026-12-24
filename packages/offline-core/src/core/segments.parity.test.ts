/**
 * Parité de la garde des segments persistés avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/snapshot/segments.rs`) : le
 * contrat plausible, et l'analyse en attente à redemander.
 */
import { describe } from "vitest";
import type { Volume } from "./adapters";
import { analysisPending, needsRefresh } from "./segments";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un fragment JSON brut par champ ; null : le champ est absent. */
const VERSIONS = ["1", "1.0", "\"1\"", "2", null, "null", "true"];
const ITEM_IDS = ["\"x\"", "\"\"", "5", null, "null"];
const SEGMENTS = ["[]", "[{\"type\":\"intro\",\"startMs\":0,\"endMs\":90000}]", "{}", "\"x\"", null, "null"];
const PENDING = ["true", "false", "\"true\"", "1", null, "null"];

function body(fields: Array<[string, string | null]>): string {
  return `{${fields.filter(([, value]) => value !== null).map(([key, value]) => `${JSON.stringify(key)}:${value}`).join(",")}}`;
}

const INPUTS: Array<{ name: string; input: { text: string } }> = [];
VERSIONS.forEach((version, v) => ITEM_IDS.forEach((itemId, i) => SEGMENTS.forEach((segments, s) => {
  const pending = PENDING[(v + i + s) % PENDING.length]!;
  const text = body([["version", version], ["itemId", itemId], ["segments", segments], ["analysisPending", pending]]);
  INPUTS.push({ name: text, input: { text } });
})));
for (const text of [
  "", "null", "[]", "\"x\"", "5", "true", "{oops", "[1,2", "{\"version\":1,\"itemId\":\"x\",\"segments\":[],\"analysisPending\":true",
  "[{\"version\":1,\"itemId\":\"x\",\"segments\":[],\"analysisPending\":true}]",
  " {\"analysisPending\":true,\"segments\":[],\"itemId\":\"x\",\"version\":1,\"autre\":{\"a\":[1]}} ",
  "{\"version\":1,\"version\":2,\"itemId\":\"x\",\"segments\":[],\"analysisPending\":true}",
  "{\"version\":2,\"version\":1,\"itemId\":\"x\",\"segments\":[],\"analysisPending\":false,\"analysisPending\":true}",
  "{\"version\":1e0,\"itemId\":\"é😀\",\"segments\":[null],\"analysisPending\":true}",
  "﻿{\"version\":1,\"itemId\":\"x\",\"segments\":[],\"analysisPending\":true}",
]) INPUTS.push({ name: `hors gabarit ${JSON.stringify(text)}`, input: { text } });

/** Un volume d'un seul fichier : `meta/x/segments.json`, tel que relu. */
function volumeWith(text: string): Volume {
  const files = { exists: () => true, readText: () => text, join: (...parts: string[]) => parts.join("/"), sep: "/" };
  return { root: "/racine", files } as unknown as Volume;
}

describe("segments persistés — parité", () => {
  parityCases("offline/snapshot.segments.cases.json", INPUTS, (input) => {
    let raw: unknown;
    let readable = true;
    try {
      raw = JSON.parse(input.text);
    } catch {
      readable = false;
    }
    return { readable, pending: readable ? analysisPending(raw) : false, needsRefresh: needsRefresh(volumeWith(input.text), "x") };
  });
});
