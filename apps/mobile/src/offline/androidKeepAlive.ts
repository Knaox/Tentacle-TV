/**
 * Les minuteurs du JavaScript vivants application derrière — Android seulement, pour la musique d'Octave qui
 * enchaîne ses titres (`octave/audio/musicKeepAlive.ts`). Les transferts hors ligne n'en ont plus besoin : le moteur
 * les mène sans le JavaScript.
 *
 * React Native gèle `setTimeout` dès que l'activité passe en pause, SAUF pendant une tâche « headless ». Une tâche
 * sans fin garde donc l'horloge en marche (`JsKeepAlive.kt`) tant que quelqu'un la tient ; elle ne se termine que
 * quand le DERNIER la rend.
 */

import { requireOptionalNativeModule } from "expo";
import { AppRegistry, Platform } from "react-native";

/** Le nom de la tâche, partagé avec `JsKeepAlive.TASK_KEY` (Kotlin). */
export const KEEP_ALIVE_TASK = "TentacleOfflineTransfers";

interface KeepAliveNative {
  holdJsAlive?(): boolean;
  releaseJsAlive?(): boolean;
}

const native = Platform.OS === "android" ? requireOptionalNativeModule<KeepAliveNative>("OfflineStorage") : null;

let registered = false;
let wanted = false;
let finish: (() => void) | null = null;
/** Qui tient l'horloge (« music »). */
const holders = new Set<string>();

/** La tâche elle-même : elle dure tant qu'on la tient. */
async function keepAliveTask(): Promise<void> {
  if (!wanted) return;
  await new Promise<void>((resolve) => {
    finish = resolve;
  });
}

function register(): void {
  if (registered) return;
  registered = true;
  AppRegistry.registerHeadlessTask(KEEP_ALIVE_TASK, () => keepAliveTask);
}

/** L'horloge reste en marche. Sans effet hors Android. */
export function holdJsAlive(holder: string): void {
  if (native === null || typeof native.holdJsAlive !== "function") return;
  holders.add(holder);
  if (wanted) return;
  register();
  wanted = true;
  try {
    native.holdJsAlive();
  } catch {
    wanted = false;
  }
}

/** La tâche se termine (le natif la termine aussi, par sûreté) si plus personne ne la tient. */
export function releaseJsAlive(holder: string): void {
  holders.delete(holder);
  if (!wanted || holders.size > 0) return;
  wanted = false;
  finish?.();
  finish = null;
  try {
    native?.releaseJsAlive?.();
  } catch {
    // Contexte déjà détruit : la tâche est partie avec lui.
  }
}
