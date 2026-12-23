/**
 * Parité de ce qui repart vers Jellyfin après une lecture hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/sync/report_body.rs`) : le
 * corps, la requête, la politique du drain, « le serveur est plus récent ».
 */
import { describe } from "vitest";
import type { PendingReport } from "../core/playback";
import type { ServerUserData } from "../core/reconcile";
import { drainOutcome, reportBody, reportRequest, serverIsNewer } from "./reportBody";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  report: PendingReport;
  userId: string;
  /** Absent : le serveur n'a rien dit de ce titre. */
  server?: ServerUserData;
  status: number | null;
}

const POSITIONS = [0, 12_000_000_000, 1.5];
// Du passé lointain à la dernière date que JavaScript sait écrire.
const DATES = [
  0, -1, 1, 1_700_000_000_123, 1_700_000_000_123.7, 951_782_400_000, 253_402_300_799_999, 253_402_300_800_000, 8.64e15, 0.5, 86_399_999, 1_709_164_800_000,
];
const USERS = ["0123456789abcdef0123456789abcdef", "AB-CD ef/é?&=#+'()*!~._", ""];
const STATUSES: Array<number | null> = [null, 200, 204, 299, 299.5, 300, 301, 199, 400, 401, 403, 404, 408, 410, 422, 429, 500, 503];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const played of [true, false]) POSITIONS.forEach((positionTicks, p) => DATES.forEach((occurredAtUtc, d) => {
  const turn = INPUTS.length;
  const report: PendingReport = { id: turn + 1, itemId: `item-${turn % 7}`, positionTicks, played, occurredAtUtc };
  const lastPlayedAtMs = [null, occurredAtUtc - 1, occurredAtUtc, occurredAtUtc + 1][(p + d) % 4]!;
  const input: Input = { report, userId: USERS[(p + d) % USERS.length]!, status: STATUSES[turn % STATUSES.length]! };
  if (turn % 5 !== 4) input.server = { itemId: report.itemId, played: turn % 2 === 0, positionTicks: 7, lastPlayedAtMs };
  INPUTS.push({ name: `${played ? "vu" : "arrêt"} à ${positionTicks}, le ${occurredAtUtc}, serveur ${String(input.server?.lastPlayedAtMs)}, statut ${input.status}`, input });
}));
for (const status of STATUSES) {
  INPUTS.push({ name: `statut ${status}`, input: { report: { id: 1, itemId: "item", positionTicks: 5, played: false, occurredAtUtc: 1_000 }, userId: "u", status } });
}

describe("rapports de lecture hors ligne — parité", () => {
  parityCases("offline/sync.reportBody.cases.json", INPUTS, (input) => ({
    body: reportBody(input.report),
    request: reportRequest(input.report, input.userId),
    outcome: drainOutcome(input.status),
    serverIsNewer: serverIsNewer(input.report, input.server),
  }));
});
