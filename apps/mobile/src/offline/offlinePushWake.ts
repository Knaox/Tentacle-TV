/**
 * L'iPhone réveillé derrière — par la session d'arrière-plan (des transferts
 * remis au système viennent de finir, `ios/SessionWake.swift` : on remet la
 * SUITE de la file) ou par le serveur : une préparation tenue par le serveur
 * (`offline.serverPrepare`) s'est achevée sans que le téléphone la lise — son
 * transfert avait été coupé pendant que l'application dormait. iOS rend la
 * main une trentaine de secondes (`PushWake.swift`) : on relance tout de suite
 * ce qui attendait — pauses système, relances échues —, et les tâches remises à
 * la session d'arrière-plan vont au bout sans nous, par plage d'octets, sur un
 * fichier désormais complet.
 *
 * Lancement à froid (application tuée par le système) : le moteur attend que sa
 * base soit ouverte, et son démarrage remet de lui-même la file en route.
 */

import { useEffect } from "react";
import { AppState } from "react-native";
import { publicLog } from "../../modules/offline-storage/publicLog";
import { onOfflinePrepared } from "../../modules/offline-storage/pushWake";
import { setTransfersSuspended } from "./backgroundParallel";
import { tellOffline } from "./engine/askOffline";
import { pushEngineLimits } from "./engineRuntime";

/** Un réveil de la session d'arrière-plan (`SessionWake.itemPrefix`, Swift) plutôt qu'un titre prêt. */
const SESSION_WAKE_PREFIX = "session:";

export function wakeForPrepared(): void {
  // Réveillée derrière, l'application l'est encore : plusieurs transferts
  // partent ensemble, et une coupure repart sans délai.
  setTransfersSuspended(AppState.currentState !== "active");
  pushEngineLimits();
  tellOffline({ domain: "offline", type: "resumeSystemPauses" });
  tellOffline({ domain: "offline", type: "sweepRetries" });
}

/** Monté une fois, avec le moteur (`OfflineRuntimeSync`). */
export function useOfflinePushWake(): void {
  useEffect(
    () =>
      onOfflinePrepared((itemId) => {
        const cause = itemId.startsWith(SESSION_WAKE_PREFIX) ? "fin de transferts remis au système" : `préparation prête (${itemId})`;
        publicLog("hors-ligne-fond", `réveil : ${cause}, relance des transferts`);
        wakeForPrepared();
      }),
    [],
  );
}
