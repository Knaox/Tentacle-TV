/**
 * Le stockage de l'app tel que le MOTEUR le voit — les clés `tentacle_*` d'aujourd'hui, mêmes noms,
 * mêmes formats.
 *
 * EN LECTURE SEULE tant que l'app TypeScript tient la session et les réglages. Le moteur sait fermer
 * une session morte (`session/validate.rs`) : deux 401 sur ses requêtes à lui, et il efface
 * `tentacle_token` et `tentacle_user` — vu sur simulateur (23/12), l'app se portait bien. Deux
 * maîtres pour les mêmes clés, c'est un compte déconnecté sans raison. Une écriture refusée est un
 * échec dit au moteur (`host_failed`) ; brancher un domaine, c'est ajouter SES clés à `ENGINE_KEYS`.
 *
 * `RNStorageAdapter` répond d'une mémoire qui ne précharge qu'une liste FERMÉE de clés : une clé
 * qu'elle n'a pas se demande au disque, sinon elle paraîtrait absente.
 */
import type { HostStorage } from "@tentacle-tv/core";
import type { StorageAdapter } from "@tentacle-tv/api-client";

/** Ce qu'il faut du disque : AsyncStorage, ou une doublure. */
export interface DiskReader {
  getItem(key: string): Promise<string | null>;
}

/** Ce que le moteur peut écrire chez l'app. Aujourd'hui : la clé d'essai du banc (`coreBench.ts`). */
const ENGINE_KEYS: ReadonlySet<string> = new Set(["tentacle_core_bench"]);

/**
 * Ce que le moteur ne lit pas : les identifiants gardés. Il s'en sert pour se reconnecter seul
 * (`reauthenticate`), et sa connexion révoquerait le jeton que l'app vient d'obtenir de son côté.
 */
const HIDDEN_KEYS: ReadonlySet<string> = new Set(["tentacle_credentials"]);

function engineOnly(key: string): void {
  if (!ENGINE_KEYS.has(key)) throw new Error("clé de l'app : lecture seule");
}

/** À n'employer qu'une fois `appStorage` rempli : avant, sa mémoire ne dit rien. */
export function coreStorage(appStorage: StorageAdapter, disk: DiskReader): HostStorage {
  return {
    getItem: (key) => (HIDDEN_KEYS.has(key) ? null : (appStorage.getItem(key) ?? disk.getItem(key))),
    setItem: (key, value) => {
      engineOnly(key);
      appStorage.setItem(key, value);
    },
    removeItem: (key) => {
      engineOnly(key);
      appStorage.removeItem(key);
    },
  };
}
