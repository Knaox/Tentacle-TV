/**
 * L'écran tient le transfert quand « Continuer en arrière-plan » est coupé : l'app derrière, tout s'arrête ; écran
 * allumé, tout avance. Avec le réglage, rien à tenir : le système d'iOS et le service d'Android s'en chargent.
 */
import { activateKeepAwakeAsync, deactivateKeepAwake } from "expo-keep-awake";
import { transfersShowNotice } from "../../modules/offline-storage";
import { ensureNotificationPermission } from "@/services/pushNotifications";
import { isBackgroundTransfers } from "./settings";

const TAG = "offline-transfer";
let held = false;

export function releaseScreen(): void {
  if (!held) return;
  held = false;
  deactivateKeepAwake(TAG).catch(() => undefined);
}

/** « Au moins un transfert avance », aux seules transitions (évènement `busy` du moteur). */
export function onEngineBusy(busy: boolean): void {
  if (!busy) return releaseScreen();
  if (isBackgroundTransfers()) {
    // Android montre la notification des transferts ; sans la permission, le service tourne quand même.
    if (transfersShowNotice) void ensureNotificationPermission();
    return;
  }
  if (held) return;
  held = true;
  activateKeepAwakeAsync(TAG).catch(() => undefined);
}
