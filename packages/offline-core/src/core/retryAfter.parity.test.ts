/**
 * Parité du `Retry-After` d'un serveur qui prépare avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/retry/retry_after.rs`) :
 * secondes ou date HTTP, bornée. Les dates portent toutes un fuseau (ou sont
 * illisibles) : sans fuseau, `Date.parse` lit l'heure de l'appareil.
 */
import { describe } from "vitest";
import { serverWaitMs } from "./retryAfter";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  status: number;
  header: string | null;
  nowMs: number;
}

const AT = 784_111_777_000; // Sun, 06 Nov 1994 08:49:37 GMT
const HEADERS: Array<string | null> = [
  null, "", " ", "0", "1", "120", " 120 ", "\t5\n", "007", "3599", "21600", "21601", "999999", "99999999999999999999999", "1".repeat(400),
  "1.5 GMT", "-5", "+5", "120s", "1e3", "0x10", "١٢٠", "bientôt", "GMT", "Nov", "Z",
  "Sun, 06 Nov 1994 08:49:37 GMT", "Sunday, 06-Nov-94 08:49:37 GMT", "sun, 06 nov 1994 08:49:37 gmt", " Sun, 06 Nov 1994 08:49:37 GMT ",
  "Sun, 06 Nov 1994 08:49:37 UTC", "Sun, 06 Nov 1994 08:49:37 UT", "Sun, 06 Nov 1994 08:49:37 Z", "Sun, 06 Nov 1994 08:49:37 +0100",
  "Sun, 06 Nov 1994 08:49:37 -0530", "Sun, 06 Nov 1994 08:49:37 +01:00", "Sun, 06 Nov 1994 08:49:37 GMT+1", "Sun, 06 Nov 1994 08:49:37 GMT-08",
  "Sun, 06 Nov 1994 08:49:37 EST", "Sun, 06 Nov 1994 08:49:37 PDT", "Sun, 06 Nov 1994 08:49:37 MST", "Sun, 06 Nov 1994 08:49:37 XYZ",
  "Sun, 06 Nov 1994 08:49:37GMT", "Sun,06 Nov 1994 08:49:37 GMT", "06 Nov 1994 08:49:37 GMT", "Sun, 06 Nov 1994 08:49 GMT", "Sun, 06 Nov 1994 GMT",
  "Sun, 06 Nov 1994 08:49:37.5 GMT", "Sun, 06 Nov 1994 08:49:37.123456 GMT", "Sun, 06 Nov 1994 08:49:60 GMT", "Sun, 06 Nov 1994 24:00:00 GMT",
  "Sun, 06 Nov 1994 24:00:01 GMT", "Sun, 06 Nov 1994 25:00:00 GMT", "Sun, 32 Nov 1994 08:49:37 GMT", "Sun, 00 Nov 1994 08:49:37 GMT",
  "Sun, 06 Nov 94 08:49:37 GMT", "Sun, 06 Nov 49 08:49:37 GMT", "Sun, 06 Nov 50 08:49:37 GMT", "Mon, 01 Jan 0001 00:00:00 GMT",
  "Sun, 06 Nov 1994 8:49:37 pm GMT", "Sun, 06 Nov 1994 12:00 AM GMT", "Sun, 06 Nov 1994 13:00 PM GMT", "6 Novembre 1994 08:49:37 GMT",
  "November 6, 1994 08:49:37 GMT", "Nov 6 GMT", "12/25/2024 GMT", "1994/11/06 08:49:37 GMT", "Tue, 29 Feb 2023 00:00:00 GMT",
  "Thu, 01 Jan 1970 00:00:00 GMT", "Fri, 31 Dec 9999 23:59:59 GMT", "13 Sep 275760 GMT", "14 Sep 275760 GMT", "1 Jan 999999999 GMT",
  "Tue Nov 15 1994 08:12:31 GMT+0100 (CET)", "Sun, 06 Nov 1994 08:49:37 GMT (commentaire (imbriqué))", "(dim) 06 Nov 1994 08:49:37 GMT",
  "Sun, 06 Nov 1994 08:49:37 GMT+99:99", "Sun, 06 Nov 1994 08:49:37 GMT+12345", "Sun, 06 Nov 1994 08:49:37 +0100 +0200", "Sun, 06 Nov 1994 08:49:37 GMT;",
  "Sun, 06 Nov 1994 08:49:37 GMT", "Dimanche, 06 Nov 1994 08:49:37 GMT", "é 06 Nov 1994 08:49:37 GMT", "😀 06 Nov 1994 08:49:37 GMT",
  "1994-11-06T08:49:37Z", "1994-11-06T08:49:37.123+01:00", "1994-11-06T08:49:37-0530", "1994-11-06", "1994-11", "1994", "1994-11-06T08:49Z",
  "1994-11-06T24:00:00Z", "1994-11-06T24:00:01Z", "1994-11-06T8:49:37Z", "1994-13-06", "1994-11-32", "1994-11-06 08:49:37Z", "1994-11-06 GMT",
  "+001994-11-06T08:49:37Z", "-000001-01-01T00:00:00Z", "-000000-01-01T00:00:00Z", "+275760-09-13T00:00:00.000Z", "+275760-09-13T00:00:00.001Z",
  "1994-11-06T08:49:37Z ", "1994-11-06T08:49:37 Z", "1994-11-06t08:49:37z", "19941106 GMT", "2000-02-29", "1900-02-29",
];
const NOWS = [0, 30_000, AT - 60_000, AT + 10_000, AT - 7 * 3_600_000, 1e15];

const INPUTS: Array<{ name: string; input: Input }> = [];
HEADERS.forEach((header, h) => {
  for (const nowMs of [NOWS[h % NOWS.length]!, NOWS[(h + 2) % NOWS.length]!]) {
    INPUTS.push({ name: `503, en-tête ${JSON.stringify(header?.slice(0, 60) ?? null)}, à ${nowMs}`, input: { status: 503, header, nowMs } });
  }
});
for (const status of [200, 404, 429, 500, 502, 503.5, 504, 0]) {
  INPUTS.push({ name: `statut ${status} : rien à dire`, input: { status, header: "120", nowMs: 0 } });
}

describe("Retry-After d'un serveur qui prépare — parité", () => {
  parityCases("offline/retry.retryAfter.cases.json", INPUTS, (input) => {
    const asked: string[] = [];
    const ms = serverWaitMs(input.status, (name) => { asked.push(name); return input.header; }, input.nowMs);
    return { ms: ms ?? null, asked };
  });
});
