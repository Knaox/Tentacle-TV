/**
 * Octave (mobile) — le MODE de l'application, comme sur le bureau : allumé,
 * l'app s'ouvre sur la musique au prochain lancement (selon « Au démarrage,
 * ouvrir ») ; éteint, Tentacle, intact. Préférence d'APPAREIL
 * (`tentacle_octave_mode`, même clé que le web et le bureau), que le moteur écrit.
 * Le mode de départ est la décision du lancement (`octaveLaunch.ts`) ;
 * `configureOctaveMode` branche le stockage hydraté.
 */

import { useSyncExternalStore } from "react";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { markOctaveReached, octaveLaunch } from "../launch/octaveLaunch";
import { octavePaths } from "../route/octavePaths";
import { sendOctaveSetting } from "../settings/sendOctaveSetting";

let storage: StorageAdapter | null = null;
let current = false;
const listeners = new Set<() => void>();

const persist = (on: boolean): void => sendOctaveSetting({ setting: "mode", value: on });

/** À l'hydratation du stockage (racine) : le mode de départ est celui du lancement, et il s'écrit tel quel. */
export function configureOctaveMode(adapter: StorageAdapter): void {
  storage = adapter;
  current = octaveLaunch().inOctave;
  if ((adapter.getItem("tentacle_octave_mode") === "1") !== current) persist(current);
  for (const listener of listeners) listener();
}

export function isOctaveMode(): boolean {
  return current;
}

export function setOctaveMode(on: boolean): void {
  // Quitter Octave tranche la redirection du lancement : Tentacle ne renvoie plus jamais dans la musique.
  if (!on) markOctaveReached();
  if (on === current) return;
  current = on;
  persist(on);
  for (const listener of listeners) listener();
}

export function subscribeOctaveMode(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useOctaveMode(): boolean {
  return useSyncExternalStore(subscribeOctaveMode, isOctaveMode, isOctaveMode);
}

/** Le stockage d'appareil branché (null avant l'hydratation). */
export function octaveStorage(): StorageAdapter | null {
  return storage;
}

/** Le stockage est-il relu ? Avant, un mode allumé serait effacé par celui du lancement : la page d'un lien attend (`app/octave/import.tsx`). */
export function useOctaveStorageRead(): boolean {
  const read = () => storage !== null;
  return useSyncExternalStore(subscribeOctaveMode, read, read);
}

/**
 * L'accueil du MODE en cours : celui d'Octave en mode musique, celui de Tentacle sinon. Une sortie forcée (retour
 * au compte de l'appareil hors ligne…) y mène — jamais l'accueil de Tentacle sous un mode Octave allumé.
 */
export function modeHomePath(): string {
  return current ? octavePaths.home : "/(tabs)";
}
