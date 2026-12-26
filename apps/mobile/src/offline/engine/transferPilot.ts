/**
 * Le PILOTE des transferts : le moteur demande (`transfer`, `signal`, `finalize`), le téléchargeur natif
 * d'expo exécute, et ce qu'il en apprend revient au moteur (`driver…`, `finalized`). Aucune politique ici :
 * reprise, relances, contrôle de taille et statuts sont au moteur.
 */
import type { OfflineDriverOutcome } from "@tentacle-tv/core/generated/OfflineDriverOutcome";
import type { OfflineEvent } from "@tentacle-tv/core/generated/OfflineEvent";
import type { OfflineFinalizeVerdict } from "@tentacle-tv/core/generated/OfflineFinalizeVerdict";
import { finalizeMp4, type FinalizeOutcome } from "../../../modules/offline-storage";
import { publicLog } from "../../../modules/offline-storage/publicLog";
import { pullToPart } from "../expoTransferDriver";
import { askOfflineNow, type OfflineAsk } from "./askOffline";
import { TransferSignal } from "./transferSignal";

type EventOf<T extends OfflineEvent["type"]> = Extract<OfflineEvent, { type: T }>;

/** Au plus un relevé d'octets par fichier et par quart de seconde : la cadence du bureau. */
const REPORT_EVERY_MS = 250;

const inFlight = new Map<number, TransferSignal>();

/** Un rapport du pilote : le moteur fermé entre-temps n'a plus rien à en faire. */
function report(intent: OfflineAsk): void {
  void askOfflineNow(intent).catch(() => undefined);
}

export function startTransfer({ fileId, request }: EventOf<"transfer">): void {
  const signal = new TransferSignal();
  inFlight.set(fileId, signal);
  let lastReportAt = 0;
  let total = 0;
  const work = pullToPart({
    ...request,
    signal,
    onBytes: (bytes) => {
      const now = Date.now();
      if (now - lastReportAt < REPORT_EVERY_MS) return;
      lastReportAt = now;
      report({ domain: "offline", type: "driverBytes", fileId, bytes });
    },
    onTotal: (totalBytes) => {
      if (totalBytes === total) return;
      total = totalBytes;
      report({ domain: "offline", type: "driverTotal", fileId, totalBytes });
    },
  });
  void work
    .catch((): OfflineDriverOutcome => ({ kind: "threw" }))
    .then((outcome) => {
      if (inFlight.get(fileId) === signal) inFlight.delete(fileId);
      report({ domain: "offline", type: "driverOutcome", fileId, outcome });
    });
}

export function signalTransfer({ fileId, flags }: EventOf<"signal">): void {
  inFlight.get(fileId)?.set(flags);
}

/** Un fichier arrivé sans son index, ou muet, n'est pas un remux raté : le moteur en décide autrement. */
const VERDICTS: Record<FinalizeOutcome, OfflineFinalizeVerdict> = {
  done: "ok",
  // Sans module (ancien build), le fichier reste tel quel.
  unavailable: "ok",
  unusable: "unusable",
  noaudio: "noaudio",
  failed: "failed",
};

export function finalizeTransfer({ fileId, path }: EventOf<"finalize">): void {
  void finalizeMp4(path)
    .catch((): FinalizeOutcome => "failed")
    .then((outcome) => report({ domain: "offline", type: "finalized", fileId, verdict: VERDICTS[outcome] }));
}

/** Une défaillance qu'aucun chemin prévu n'explique : son nom de code, au journal de l'appareil. */
export const traceUnexpected = ({ context }: EventOf<"unexpected">): void => publicLog("transferts", context, "warn");
