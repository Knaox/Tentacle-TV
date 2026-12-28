/**
 * Octave (mobile) — la musique GARDÉE sur ce téléphone, pour le compte de
 * l'appareil : la liste que tient le moteur, relue à chaque changement
 * (`engineMusic.ts`, qui porte aussi les gestes). Lu par l'interface
 * (`useKeptMusic.ts`) ; la copie gardée qu'un titre fait entendre, c'est le
 * lecteur du moteur qui la trouve.
 *
 * Le hors ligne appartient au COMPTE DE L'APPAREIL (`offlineOwnerOf`) : la liste
 * est toujours la sienne, jamais celle d'un profil ouvert. Amorcé par
 * `configureMusicOffline(storage)` (`OfflineRuntimeSync`), sans effet au chargement.
 */

import type { StorageAdapter } from "@tentacle-tv/api-client";
import { offlineOwnerOf } from "@tentacle-tv/offline-core";
import { createKeptMusicStore } from "@tentacle-tv/offline-core/music";
import { updateProgress } from "@tentacle-tv/offline-core/react";
import { subscribeOfflineChanged, subscribeOfflineProgress } from "../../offline/engineRuntime";
import { listKeptMusic } from "./engineMusic";

let storage: Pick<StorageAdapter, "getItem"> | null = null;
/** Une vue s'est abonnée avant que le stockage soit prêt : le magasin démarre dès qu'il l'est. */
let wantedEarly = false;

/**
 * Le stockage de session est prêt : le magasin sait qui est le compte de l'appareil. Rien n'est lu ici — la base
 * ne s'ouvre qu'au premier abonnement (Octave, l'entrée de la musique gardée), jamais pour qui n'en a pas l'usage.
 */
export function configureMusicOffline(adapter: Pick<StorageAdapter, "getItem">): void {
  storage = adapter;
  if (wantedEarly) {
    wantedEarly = false;
    keptMusicStore.start();
  }
}

/** L'abonnement des vues (`useKeptMusic`) : il démarre le magasin, ou le fait attendre le stockage. */
export function subscribeKeptMusic(listener: () => void): () => void {
  if (storage === null) wantedEarly = true;
  return keptMusicStore.subscribe(listener);
}

const owner = () => (storage ? offlineOwnerOf(storage) : null);

export const keptMusicStore = createKeptMusicStore({
  enabled: () => storage !== null,
  ownerUserId: () => owner()?.userId ?? null,
  list: () => listKeptMusic(),
  listen: (onChanged, onProgress) => {
    subscribeOfflineChanged(onChanged);
    subscribeOfflineProgress((p) => {
      onProgress(p.fileId, p.bytesDone, p.expectedSize);
      // Le débit lissé et le temps restant de la file d'Octave (`useKeptTransfers`).
      updateProgress(p.fileId, { bytesDone: p.bytesDone, expectedSize: p.expectedSize });
    });
  },
});
