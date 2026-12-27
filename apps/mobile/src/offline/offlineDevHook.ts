import { useEffect } from "react";
import type { OfflineKeptTitles } from "@tentacle-tv/core/generated/OfflineKeptTitles";
import { askOffline } from "./engine/askOffline";
import { freeBytes } from "./engine/deviceFiles";
import { listOfflineEntries, type OfflineEntry } from "./engineApi";
import { KEEP_DEVICE } from "./keep/keepDevice";

export interface OfflineDevHook {
  /** « Garder hors ligne », comme la feuille le ferait : `original`, ou un palier de l'Allégé (`p720`). */
  keep: (itemIds: string | string[], version?: string) => Promise<OfflineKeptTitles>;
  entries: () => OfflineEntry[];
}

type DevGlobal = typeof globalThis & { __tentacleOffline?: OfflineDevHook };

/**
 * Le crochet de DÉVELOPPEMENT du hors ligne : `globalThis.__tentacleOffline`, pilotable depuis l'inspecteur Hermes pour
 * lancer une mise de côté et lire les entrées sans toucher l'écran. Sous `__DEV__` seulement : le bloc disparaît des
 * bundles de production.
 */
export function useOfflineDevHook(userId: string | null): void {
  useEffect(() => {
    if (!__DEV__ || userId === null) return;
    const scope = globalThis as DevGlobal;
    const hook: OfflineDevHook = {
      keep: (itemIds, version = "original") => askOffline({
        domain: "offline", type: "keepTitles", itemIds: [itemIds].flat(), choice: { version }, device: KEEP_DEVICE, freeBytes: freeBytes(), lang: "fr",
      }),
      entries: () => listOfflineEntries(userId),
    };
    scope.__tentacleOffline = hook;
    return () => {
      if (scope.__tentacleOffline === hook) delete scope.__tentacleOffline;
    };
  }, [userId]);
}
