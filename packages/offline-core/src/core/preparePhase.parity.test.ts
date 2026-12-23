/**
 * Parité de la phase de préparation avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/retry/prepare_phase.rs`) : ce
 * que chaque geste fait de `files.phase`, sur une vraie base en mémoire.
 */
import { describe } from "vitest";
import { openInMemory } from "../node/nodeDatabase";
import { enqueueMusicBatch } from "./musicKeep";
import { enterPrepare, leavePrepare, onPrepareResponse, PREPARE_PHASE, preparedByServer, settlePrepare } from "./preparePhase";
import { getFile } from "./queue";
import { seed } from "./testkit";
import type { TransferEnd } from "./transfer";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  /** Un titre de musique (route d'une extension) ; null : un film. */
  sourcePath: string | null;
  phase: string | null;
  status: number;
  end: TransferEnd;
  lastStatus: number | null;
}

const SOURCES: Array<string | null> = [null, "/api/plugins/sillon/music/offline/x", "/api/plugins/sillon/music/offline/ytm%3At%3Ay"];
const PHASES: Array<string | null> = [null, PREPARE_PHASE, "finalize", "PREPARE"];
const STATUSES = [200, 206, 304, 399, 400, 404, 503];
const ENDS: Array<{ end: TransferEnd; lastStatus: number | null }> = [
  { end: { kind: "failed", code: "network", bytesDone: 0 }, lastStatus: 503 },
  { end: { kind: "failed", code: "network", bytesDone: 0, retryAfterMs: 1_800_000 }, lastStatus: 503 },
  { end: { kind: "failed", code: "network", bytesDone: 0 }, lastStatus: 502 },
  { end: { kind: "failed", code: "network", bytesDone: 0 }, lastStatus: null },
  { end: { kind: "failed", code: "io", bytesDone: 0 }, lastStatus: 503 },
  { end: { kind: "complete", finalSize: 3 }, lastStatus: 200 },
  { end: { kind: "paused", bytesDone: 1 }, lastStatus: 503 },
  { end: { kind: "canceled" }, lastStatus: null },
];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const sourcePath of SOURCES) for (const phase of PHASES) {
  STATUSES.forEach((status, s) => {
    const { end, lastStatus } = ENDS[(s + INPUTS.length) % ENDS.length]!;
    INPUTS.push({ name: `source ${JSON.stringify(sourcePath)}, phase ${phase}, réponse ${status}, fin ${JSON.stringify(end)} après ${lastStatus}`, input: { sourcePath, phase, status, end, lastStatus } });
  });
}
for (const { end, lastStatus } of ENDS) {
  INPUTS.push({ name: `en préparation, fin ${JSON.stringify(end)} après ${lastStatus}`, input: { sourcePath: SOURCES[1]!, phase: PREPARE_PHASE, status: 503, end, lastStatus } });
}

/** Une base neuve avec UN fichier dans l'état demandé. */
function fileIn(input: Input) {
  const db = openInMemory();
  const fileId = input.sourcePath === null
    ? seed(db, "item1", 1_000)
    : enqueueMusicBatch(db, "u", [{
        trackKey: "ext:sillon:ytm:t:x", origin: "external", sourcePath: input.sourcePath, variant: "original", preset: null, containerExt: "audio",
        expectedSize: null, estimatedSize: 3, title: "T", artist: null, album: null, albumKey: null, discNumber: null, trackNumber: null,
        durationMs: 1_000, artworkPath: null, trackJson: "{}",
      }], 1e12, 1_000).fileIds[0]!;
  db.prepare("UPDATE files SET phase = ? WHERE id = ?").run(input.phase, fileId);
  return { db, fileId, phase: () => getFile(db, fileId)?.phase ?? null };
}

describe("phase de préparation — parité", () => {
  parityCases("offline/retry.preparePhase.cases.json", INPUTS, (input) => {
    const entered = fileIn(input);
    const file = getFile(entered.db, entered.fileId)!;
    enterPrepare(entered.db, file, 2_000);
    const left = fileIn(input);
    const leftReturned = leavePrepare(left.db, left.fileId, 2_000);
    const answered = fileIn(input);
    const answeredReturned = onPrepareResponse(answered.db, answered.fileId, input.status, 2_000);
    const settled = fileIn(input);
    settlePrepare(settled.db, settled.fileId, input.end, input.lastStatus, 2_000);
    return {
      storedSourcePath: file.sourcePath,
      preparedByServer: preparedByServer(file),
      afterEnter: entered.phase(),
      leftReturned,
      afterLeave: left.phase(),
      answeredReturned,
      afterResponse: answered.phase(),
      afterSettle: settled.phase(),
    };
  });
});
