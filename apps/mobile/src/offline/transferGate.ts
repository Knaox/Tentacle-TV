/**
 * Ce que la file attend, tel que le moteur le dit (`transferSettings`) : le Wi-Fi, le réseau, ou rien. La règle
 * — « Wi-Fi seulement », données mobiles acceptées, app derrière — est au moteur, qui l'applique sans écran.
 */
import { useSyncExternalStore } from "react";
import type { OfflineListEntry } from "@tentacle-tv/core/generated/OfflineListEntry";
import type { OfflineTransferWait } from "@tentacle-tv/core/generated/OfflineTransferWait";
import { tellOffline } from "./engine/askOffline";
import { transferSettings } from "./engine/mirror";
import { subscribeOfflineChanged } from "./engineRuntime";

const queueWait = (): OfflineTransferWait | null => transferSettings()?.waits ?? null;

export const useTransferWait = (): OfflineTransferWait | null => useSyncExternalStore(subscribeOfflineChanged, queueWait, queueWait);

/** Ce que CETTE ligne attend : une pause explicite n'attend rien, elle se lit « En pause ». */
export function transferWait(entry: Pick<OfflineListEntry, "status" | "pausedByUser">, wait: OfflineTransferWait | null): OfflineTransferWait | null {
  const parked = entry.status === "queued" || (entry.status === "paused" && !entry.pausedByUser);
  return parked ? wait : null;
}

/** « Continuer en données mobiles », jusqu'au prochain Wi-Fi ou au prochain lancement. */
export const continueOnMobileData = (): void => tellOffline({ domain: "offline", type: "acceptCellular", on: true });
