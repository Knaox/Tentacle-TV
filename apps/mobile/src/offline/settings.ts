/**
 * Les deux réglages des transferts, tenus par le moteur dans la base du hors ligne (`offline.transferSettings`) — et non
 * dans le stockage de l'application : ils survivent à « Vider le cache », comme les titres eux-mêmes. Ici on lit leur
 * reflet (`engine/mirror.ts`), et on y montre un changement sans attendre la réponse.
 */
import { useSyncExternalStore } from "react";
import { changeTransfers, onTransfersChanged, transferSettings } from "./engine/mirror";

/** Les transferts attendent-ils le Wi-Fi ? Tant que la base n'a pas parlé : oui, le plus prudent. */
export const isWifiOnly = (): boolean => transferSettings()?.wifiOnly ?? true;
export const setWifiOnly = (on: boolean): void => changeTransfers({ wifiOnly: on });

/** Les transferts continuent-ils l'application derrière ou l'écran éteint ? */
export const isBackgroundTransfers = (): boolean => transferSettings()?.background ?? true;
export const setBackgroundTransfers = (on: boolean): void => changeTransfers({ background: on });

export const useWifiOnly = (): boolean => useSyncExternalStore(onTransfersChanged, isWifiOnly, isWifiOnly);
export const useBackgroundTransfers = (): boolean => useSyncExternalStore(onTransfersChanged, isBackgroundTransfers, isBackgroundTransfers);
