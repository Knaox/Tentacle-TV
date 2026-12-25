/**
 * Le COFFRE de la plateforme (trousseau d'iOS et de tvOS, Keystore d'Android), offert au moteur
 * comme service de l'hôte : `HostServices.vault` (`@tentacle-tv/core`). Le moteur y range les
 * jetons des sessions directes (`tentacle_account_token:<serveur>:<compte>`, `accounts::direct`).
 *
 * ⚠️ Les valeurs sont des JETONS : rien ici ne les journalise. Un échec du système est une
 * promesse rejetée, que la porte rend au moteur en `failed`.
 */
import type { HostStorage } from "@tentacle-tv/core";
import { vaultModule } from "./nativeModules";

/** Le coffre natif ; `null` si ce binaire ne le porte pas. */
export function nativeVault(): HostStorage | null {
  const native = vaultModule();
  if (!native) return null;
  return {
    getItem: (key) => native.vaultGet(key),
    setItem: async (key, value) => {
      await native.vaultSet(key, value);
    },
    removeItem: async (key) => {
      await native.vaultRemove(key);
    },
  };
}
