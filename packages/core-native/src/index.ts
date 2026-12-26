/**
 * L'HABIT React Native de la porte du moteur Rust : le module Expo `TentacleCore`, écrit une fois
 * en Swift (iOS, tvOS) et une fois en Kotlin (Android, Android TV). Il relaie les trois fonctions
 * du moteur et ne change pas quand une fonction s'y ajoute.
 *
 * Hermes n'exécute pas WebAssembly : sur React Native, le moteur est une bibliothèque native.
 */
import { createCoreDoor, type CoreDoor, type CoreHabit, type HostServices } from "@tentacle-tv/core";
import { coreModule } from "./nativeModules";

/**
 * L'habit natif ; `null` si ce binaire ne porte pas le moteur.
 *
 * Les demandes du moteur à la plateforme sont servies en NATIF (`TentacleHost`, Swift et Kotlin) :
 * coffre, tri de texte, identité. De `services`, il ne prend que l'identité, donnée une fois AVANT le
 * démarrage ; seul le stockage revient encore jusqu'à la porte.
 */
export function nativeCoreHabit(services?: HostServices): CoreHabit | null {
  const native = coreModule();
  if (!native) return null;
  return {
    start: async (configJson) => {
      if (services) {
        const { device } = services;
        native.setDevice(JSON.stringify(typeof device === "function" ? await device() : device));
      }
      return native.start(configJson);
    },
    dispatch: (intentJson) => native.dispatch(intentJson),
    subscribe: (listener) => {
      native.addListener("TentacleCoreEvent", ({ json }) => listener(json));
    },
  };
}

let door: CoreDoor | null | undefined;

/**
 * La porte du moteur de cette app — une par chargement du JavaScript ; `null` sans le module natif.
 *
 * `services` : le stockage de l'app, le coffre et l'identité de l'appareil (`HostServices`). Ils se
 * donnent au PREMIER appel, celui qui crée la porte — ensuite ils sont ignorés.
 */
export function nativeCoreDoor(services?: HostServices): CoreDoor | null {
  if (door === undefined) {
    const habit = nativeCoreHabit(services);
    door = habit ? createCoreDoor(habit, services) : null;
  }
  return door;
}

export { PIXELS_SIDE, readPixels } from "./pixels";
export { nativeVault } from "./vault";
