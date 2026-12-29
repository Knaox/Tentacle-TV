/**
 * Le suivi en direct d'un transfert, vu des RÉGLAGES : existe-t-il ici, et sous quelle forme. Ce qu'il montre, quand et
 * avec quels mots, le moteur le décide et le natif l'affiche, sans passer par ici (`core/…/offline/runtime/follow.rs`,
 * `LiveTransfers.swift`, `TransferNotice.kt`).
 */
import { Platform } from "react-native";
import { liveActivitiesEnabled } from "../../../modules/offline-storage";

/** Sur Android, le suivi EST une notification : le montrer demande la permission. Sur iOS, le système a son propre interrupteur. */
export const LIVE_IS_NOTICE = Platform.OS === "android";

/** iOS 16.2 et plus, les Activités en direct permises dans les réglages du système ; Android, toujours. */
export const liveTransfersSupported = (): boolean => LIVE_IS_NOTICE || liveActivitiesEnabled();
