/**
 * Les réglages du hors ligne qui vivent DANS la base du moteur (table
 * `settings`) — et non dans le stockage de l'application : ils
 * survivent à « Vider le cache », comme les titres eux-mêmes. Le moteur les
 * tient ; ici on les lit dans leur reflet (`engine/mirror.ts`).
 *
 * Deux réglages y réagissent dans l'interface : « Wi-Fi seulement » (défaut :
 * activé) et « Continuer en arrière-plan » (défaut : activé). Les caches de
 * préférences de pistes passent par les accès génériques, synchrones, par
 * compte.
 */

import { useSyncExternalStore } from "react";
import { settingOf, writeSetting } from "./engine/mirror";
import { onOfflineSettingsLoaded } from "./engineRuntime";

const WIFI_ONLY_KEY = "wifi_only";
const BACKGROUND_TRANSFERS_KEY = "background_transfers";

const listeners = new Set<() => void>();

const notify = (): void => {
  for (const listener of listeners) listener();
};

/** Un réglage oui / non. Avant que la base ait parlé : sa valeur d'usine. */
function booleanSetting(key: string, defaultOn: boolean): { get: () => boolean; set: (on: boolean) => void } {
  const get = (): boolean => (settingOf(key) ?? (defaultOn ? "1" : "0")) === "1";
  return {
    get,
    set: (on) => {
      if (get() === on) return;
      writeSetting(key, on ? "1" : "0");
      notify();
    },
  };
}

const wifiOnly = booleanSetting(WIFI_ONLY_KEY, true);
const backgroundTransfers = booleanSetting(BACKGROUND_TRANSFERS_KEY, true);

/** Les transferts attendent-ils le Wi-Fi ? */
export const isWifiOnly = wifiOnly.get;
export const setWifiOnly = wifiOnly.set;

/** Les transferts continuent-ils l'application derrière ou l'écran éteint ? */
export const isBackgroundTransfers = backgroundTransfers.get;
export const setBackgroundTransfers = backgroundTransfers.set;

onOfflineSettingsLoaded(notify);

export function subscribeOfflineSettings(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useWifiOnly(): boolean {
  return useSyncExternalStore(subscribeOfflineSettings, isWifiOnly, isWifiOnly);
}

export function useBackgroundTransfers(): boolean {
  return useSyncExternalStore(subscribeOfflineSettings, isBackgroundTransfers, isBackgroundTransfers);
}
