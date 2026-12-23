/**
 * Parité du segment qui tarde avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/segment_timeout.rs`) : la
 * même expression régulière, écrite à la main côté Rust — cas communs
 * `core/parity/playback/`.
 */
import { describe } from "vitest";
import { isSegmentTimeout } from "./segmentTimeout";

import { parityCases } from "@tentacle-tv/core/parity";

/** Ce qui entoure un code ou les mots : la frontière de mot tient, ou non. */
const BEFORE = ["", " ", "(", "error ", "x", "_", "9", "é", "-"];
const AFTER = ["", ".", ")", " ", "0", "a", "_", "é", "-", "\n"];
const CORES = ["-12889", "-1001", "timed out", "Timed Out", "TIMED OUT", "timed  out", "timedout", "-1004", "12889", "-128", "tımed out"];

const TEXTS: string[] = [
  "The operation couldn’t be completed. (CoreMediaErrorDomain error -12889.)",
  "The request timed out.",
  "NSURLErrorDomain error -1001",
  "Could not connect to the server. (NSURLErrorDomain error -1004.)",
  "Could not open: Cannot Decode",
  "CoreMediaErrorDomain error -128890",
  "http=401",
  "",
  "-10010 puis -1001",
  "untimed out, then timed out",
  "timed outage",
];
CORES.forEach((core, coreIndex) => {
  BEFORE.forEach((before, beforeIndex) => {
    // Chaque avant, avec deux après qui tournent : toutes les paires passent sur l'ensemble des cœurs.
    for (const shift of [0, 3]) TEXTS.push(`${before}${core}${AFTER[(coreIndex + beforeIndex + shift) % AFTER.length]}`);
  });
});

describe("segment qui tarde — parité", () => {
  parityCases("playback/recovery.segmentTimeout.cases.json", TEXTS.map((text) => ({ name: JSON.stringify(text), input: text })), isSegmentTimeout);
});
