/**
 * L'HABIT React Native de la porte du moteur Rust : le module Expo `TentacleCore`, écrit une fois
 * en Swift (iOS, tvOS) et une fois en Kotlin (Android, Android TV). Il relaie les trois fonctions
 * du moteur et ne change pas quand une fonction s'y ajoute.
 *
 * Hermes n'exécute pas WebAssembly : sur React Native, le moteur est une bibliothèque native.
 */
import { createCoreDoor, type CoreDoor, type CoreHabit } from "@tentacle-tv/core";
import type { DeviceInfo } from "@tentacle-tv/core/generated/DeviceInfo";
import { coreModule } from "./nativeModules";

/**
 * L'habit natif ; `null` si ce binaire ne porte pas le moteur.
 *
 * Les demandes du moteur à la plateforme sont servies en NATIF (`TentacleHost`, Swift et Kotlin) :
 * stockage, coffre, tri de texte, identité. Le JavaScript n'en rend aucune ; il donne seulement
 * l'identité, une fois, AVANT le démarrage.
 */
export function nativeCoreHabit(device: DeviceInfo): CoreHabit | null {
  const native = coreModule();
  if (!native) return null;
  return {
    start: async (configJson) => {
      native.setDevice(JSON.stringify(device));
      return native.start(configJson);
    },
    dispatch: (intentJson) => native.dispatch(intentJson),
    subscribe: (listener) => {
      native.addListener("TentacleCoreEvent", ({ json }) => listener(json));
    },
  };
}

let door: CoreDoor | null | undefined;

/** La porte du moteur de cette app — une par chargement du JavaScript ; `null` sans le module natif. */
export function nativeCoreDoor(device: DeviceInfo): CoreDoor | null {
  if (door === undefined) {
    const habit = nativeCoreHabit(device);
    door = habit ? createCoreDoor(habit) : null;
  }
  return door;
}

export { PIXELS_SIDE, readPixels } from "./pixels";
export { cutStill, knownStill, stillName, type SheetCell } from "./stills";
export { nativeStore, type NativeStore, type StoreSnapshot } from "./store";
