/**
 * Le module natif local du hors ligne.
 *
 * Les TRANSFERTS n'y passent plus par le JavaScript : `startOfflineHost` met le natif à l'écoute du moteur, qui
 * décide de tout. Sur iOS, `TransferPilot.swift` remet les demandes à la session d'arrière-plan du système ; sur
 * Android, le moteur tire lui-même, et `OfflineHost.kt` tient l'app en vie avec le service de premier plan.
 *
 * Restent ici : l'exclusion de la sauvegarde (Apple exige, règle 2.23, que les données re-transférables portent
 * l'attribut « ne pas sauvegarder » ; sur Android, ce sont les règles XML `res/xml/offline_*_rules.xml`), et le
 * SUIVI EN DIRECT d'un lot (`src/offline/live/`) : la notification des transferts sur Android
 * (`showLiveTransfer`), la Live Activity sur iOS (`presentLiveActivity`, ActivityKit, iOS 16.2+), dessinée par
 * l'extension `targets/TransferLiveActivity/`.
 */

import { requireOptionalNativeModule } from "expo";
import { Platform } from "react-native";

interface OfflineStorageNative {
  setExcludedFromBackup(uri: string, excluded: boolean): boolean;
  startOfflineHost(words: Record<string, string>): boolean;
  showLiveTransfer?(
    channelName: string, title: string, text: string, subText: string | null, progress: number, endsAtMs: number, deepLink: string | null,
  ): boolean;
  hideLiveTransfer?(): boolean;
  liveActivitiesEnabled?(): boolean;
  /** `shown`, `dismissed` ou `refused:<cause>` ; un build d'avant rend un booléen. */
  presentLiveActivity?(state: LiveActivityState): Promise<string | boolean>;
  endLiveActivity?(): Promise<boolean>;
  holdBackgroundTime?(): boolean;
  releaseBackgroundTime?(): boolean;
  promoteHevcTag?(path: string): Promise<boolean>;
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

/** Les mots de la notification des transferts (Android), dans la langue de l'app ; `{count}`, `{percent}`. */
export interface OfflineHostWords {
  channel: string;
  title: string;
  one: string;
  many: string;
  progress: string;
  pauseAll: string;
}

/**
 * Démarre l'écoute NATIVE du moteur : les transferts, le réseau du téléphone, l'app devant ou derrière. Rien de
 * tout cela n'a besoin du JavaScript ensuite. À appeler avant que le moteur ouvre la base, et de nouveau quand
 * la langue change.
 */
export function startOfflineHost(words: OfflineHostWords): boolean {
  try {
    return native?.startOfflineHost({ ...words }) ?? false;
  } catch {
    return false;
  }
}

/** La notification des transferts d'Android n'est visible qu'avec sa permission. */
export const transfersShowNotice = Platform.OS === "android";

/**
 * Renomme l'entrée d'échantillon HEVC `hev1` en `hvc1`, sur place.
 *
 * AVFoundation n'ouvre le HEVC que sous `hvc1` : sous `hev1` — ce que produit
 * ffmpeg en copiant la vidéo — la piste existe, le son sort et l'image reste
 * NOIRE, sans la moindre erreur. Les deux formes ne diffèrent que par la place
 * des jeux de paramètres : quand le `hvcC` porte les siens, quatre octets
 * suffisent, sans réencodage. `false` si rien n'avait à changer.
 */
/** Le build embarque-t-il la promotion ? Sans elle, rien ne sert de balayer les titres. */
export function canPromoteHevcTag(): boolean {
  return native !== null && typeof native.promoteHevcTag === "function";
}

export async function promoteHevcTag(path: string): Promise<boolean> {
  if (native === null || typeof native.promoteHevcTag !== "function") return false;
  try {
    return await native.promoteHevcTag(path);
  } catch {
    return false;
  }
}

/** Le suivi en direct d'Android : ce que la notification des transferts affiche. */
export interface LiveTransferNotice {
  channelName: string;
  title: string;
  text: string;
  subText: string | null;
  /** Pour-cent, négatif sans taille connue. */
  progress: number;
  /** Fin estimée (epoch ms) pour le chronomètre décroissant ; 0 sans compte à rebours. */
  endsAtMs: number;
  deepLink: string | null;
}

/** Le build sait-il tenir le suivi en direct ? (Android, build récent.) */
export function canShowLiveTransfer(): boolean {
  return Platform.OS === "android" && native !== null && typeof native.showLiveTransfer === "function";
}

export function showLiveTransfer(notice: LiveTransferNotice): boolean {
  if (!canShowLiveTransfer()) return false;
  try {
    return native!.showLiveTransfer!(
      notice.channelName, notice.title, notice.text, notice.subText, Math.round(notice.progress), notice.endsAtMs, notice.deepLink,
    );
  } catch {
    return false;
  }
}

export function hideLiveTransfer(): boolean {
  if (!canShowLiveTransfer()) return false;
  try {
    return native!.hideLiveTransfer!();
  } catch {
    return false;
  }
}

/** L'état de la Live Activity d'iOS — miroir de `TransferActivityAttributes.ContentState`. */
export interface LiveActivityState {
  headline: string;
  status: string;
  readyInLabel: string;
  phase: string;
  /** 0…1, négatif sans taille connue. */
  fraction: number;
  /** Fin estimée (epoch ms) ; 0 : pas de compte à rebours. */
  endsAtMs: number;
  /** Départ virtuel de la barre qui avance seule (epoch ms) ; 0 : barre fixe. */
  barStartMs: number;
  deepLink: string;
}

/** iOS 16.2+, build récent, et Live Activities permises par l'utilisateur. */
export function liveActivitiesEnabled(): boolean {
  if (Platform.OS !== "ios" || native === null || typeof native.liveActivitiesEnabled !== "function") return false;
  try {
    return native.liveActivitiesEnabled();
  } catch {
    return false;
  }
}

/** Ce qu'iOS a fait de la Live Activity : visible, balayée par la personne, ou refusée (et pourquoi). */
export type LiveActivityOutcome =
  | { kind: "shown" }
  | { kind: "dismissed" }
  | { kind: "refused"; cause: string };

/** Le verdict du natif, tel quel ; un build d'avant ne rendait qu'un booléen. */
export function parseLiveActivityOutcome(raw: string | boolean): LiveActivityOutcome {
  if (raw === true || raw === "shown") return { kind: "shown" };
  if (raw === "dismissed") return { kind: "dismissed" };
  if (typeof raw === "string" && raw.startsWith("refused:")) return { kind: "refused", cause: raw.slice("refused:".length) };
  return { kind: "refused", cause: String(raw) };
}

export async function presentLiveActivity(state: LiveActivityState): Promise<LiveActivityOutcome> {
  if (Platform.OS !== "ios" || native === null || typeof native.presentLiveActivity !== "function") {
    return { kind: "refused", cause: "unavailable" };
  }
  try {
    return parseLiveActivityOutcome(await native.presentLiveActivity(state));
  } catch (error) {
    return { kind: "refused", cause: String(error) };
  }
}

export async function endLiveActivity(): Promise<boolean> {
  if (Platform.OS !== "ios" || native === null || typeof native.endLiveActivity !== "function") return false;
  try {
    return await native.endLiveActivity();
  } catch {
    return false;
  }
}

/**
 * iOS : demande au système un délai d'exécution en arrière-plan (une
 * trentaine de secondes), le temps que le suivi en direct publie un temps
 * restant mesuré avant que le JavaScript soit suspendu. Ailleurs : `false`.
 */
export function holdBackgroundTime(): boolean {
  if (Platform.OS !== "ios" || native === null || typeof native.holdBackgroundTime !== "function") return false;
  try {
    return native.holdBackgroundTime();
  } catch {
    return false;
  }
}

export function releaseBackgroundTime(): void {
  if (Platform.OS !== "ios" || native === null || typeof native.releaseBackgroundTime !== "function") return;
  try {
    native.releaseBackgroundTime();
  } catch {
    // Rien à rendre.
  }
}
