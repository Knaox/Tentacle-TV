/**
 * Le stockage de l'app tel que le MOTEUR le lit — les clés `tentacle_*` d'aujourd'hui, mêmes noms,
 * mêmes formats.
 *
 * `RNStorageAdapter` répond d'une mémoire qui ne précharge qu'une liste FERMÉE de clés : celles que
 * seul le moteur écrit (`tentacle_last_session_mode`, `tentacle_direct_session`…) y tiendraient le
 * temps d'un lancement, puis paraîtraient absentes. Une clé que la mémoire n'a pas se demande donc
 * au disque ; les écritures passent toutes par l'adaptateur, qui range les secrets au trousseau.
 */
import type { StorageAdapter } from "@tentacle-tv/api-client";

/** Ce qu'il faut du disque : AsyncStorage, ou une doublure. */
export interface DiskReader {
  getItem(key: string): Promise<string | null>;
}

export interface CoreStorage {
  getItem(key: string): string | Promise<string | null>;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** À n'employer qu'une fois `appStorage` rempli : avant, sa mémoire ne dit rien. */
export function coreStorage(appStorage: StorageAdapter, disk: DiskReader): CoreStorage {
  return {
    getItem: (key) => appStorage.getItem(key) ?? disk.getItem(key),
    setItem: (key, value) => appStorage.setItem(key, value),
    removeItem: (key) => appStorage.removeItem(key),
  };
}
