/**
 * Le module natif local du hors ligne.
 *
 * Les TRANSFERTS n'y passent plus par le JavaScript : `startOfflineHost` met le natif à l'écoute du moteur, qui
 * décide de tout. Sur iOS, `TransferPilot.swift` remet les demandes à la session d'arrière-plan du système ; sur
 * Android, le moteur tire lui-même, et `OfflineHost.kt` tient l'app en vie avec le service de premier plan.
 *
 * Leur SUIVI EN DIRECT non plus : la notification d'Android (`TransferNotice.kt`) et la Live Activity d'iOS
 * (`LiveTransfers.swift`, dessinée par l'extension `targets/TransferLiveActivity/`) affichent ce que le moteur écrit.
 *
 * Reste ici l'exclusion de la sauvegarde (Apple exige, règle 2.23, que les données re-transférables portent
 * l'attribut « ne pas sauvegarder » ; sur Android, ce sont les règles XML `res/xml/offline_*_rules.xml`).
 */

import { requireOptionalNativeModule } from "expo";
import { Platform } from "react-native";

interface OfflineStorageNative {
  setExcludedFromBackup(uri: string, excluded: boolean): boolean;
  startOfflineHost(): boolean;
  liveActivitiesEnabled?(): boolean;
}

const native = requireOptionalNativeModule<OfflineStorageNative>("OfflineStorage");

/** Pose (ou retire) l'attribut sur un fichier ou un dossier ; `false` si rien n'a été fait. */
export function setExcludedFromBackup(uri: string, excluded = true): boolean {
  if (native === null) return false;
  try {
    return native.setExcludedFromBackup(uri, excluded);
  } catch {
    return false;
  }
}

/**
 * Démarre l'écoute NATIVE du moteur : les transferts, leur suivi hors de l'app, le réseau du téléphone, l'app devant ou
 * derrière. Rien de tout cela n'a besoin du JavaScript ensuite. À appeler avant que le moteur ouvre la base.
 */
export function startOfflineHost(): boolean {
  try {
    return native?.startOfflineHost() ?? false;
  } catch {
    return false;
  }
}

/** La notification des transferts d'Android n'est visible qu'avec sa permission. */
export const transfersShowNotice = Platform.OS === "android";

/** iOS 16.2+, build récent, et Live Activities permises par l'utilisateur. */
export function liveActivitiesEnabled(): boolean {
  if (Platform.OS !== "ios" || native === null || typeof native.liveActivitiesEnabled !== "function") return false;
  try {
    return native.liveActivitiesEnabled();
  } catch {
    return false;
  }
}
