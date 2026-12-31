import { DEVICE_ACCOUNTS_KEY, DIRECT_FAMILY_CACHE_KEY, DIRECT_SESSION_KEY, parseDirectSession } from "../session/directConnect";

/**
 * Les clés de l'app que le MOTEUR Rust peut écrire sur la TV. Donnée au natif (`TentacleKeys`, Swift et Kotlin), qui refuse
 * toute autre écriture. Lire, il le peut toujours.
 *
 * Deux maîtres pour une clé, c'est un compte déconnecté sans raison (vécu sur mobile le 23/12). Brancher un écran sur un
 * domaine qui ÉCRIT, c'est donc ouvrir ses clés ici ET retirer l'écriture TypeScript, dans le même commit. La liste du
 * mobile, où tout est déjà au moteur : `apps/mobile/src/core/engineKeys.ts`.
 *
 * Une clé finie par « : » ouvre une FAMILLE (une par compte, une par profil).
 */
export const ENGINE_OWN_KEYS: readonly string[] = [
  // Le dernier mode de connexion, les comptes directs de la TV et leur famille : rien en TypeScript ne les écrit.
  "tentacle_last_session_mode",
  DEVICE_ACCOUNTS_KEY,
  DIRECT_FAMILY_CACHE_KEY,
];

/** La session elle-même (`core/…/session/store.rs`). */
export const ENGINE_SESSION_KEYS: readonly string[] = [
  "tentacle_token",
  "tentacle_user",
  "tentacle_server_url",
  "tentacle_device_id",
  "tentacle_device_id_jf",
  DIRECT_SESSION_KEY,
];

/**
 * Ce que le moteur peut écrire MAINTENANT. La session est au TypeScript tant que la TV est jumelée à un serveur Tentacle
 * (jumelage, profils, déjumelage). Sans serveur, il n'y a qu'une session DIRECTE, et c'est le moteur qui l'ouvre, la tient
 * et la ferme.
 */
export function engineKeysFor(storage: { getItem(key: string): string | null }): readonly string[] {
  const paired = storage.getItem("tentacle_token") !== null && storage.getItem("tentacle_server_url") !== null;
  const direct = parseDirectSession(storage.getItem(DIRECT_SESSION_KEY)) !== null;
  return paired && !direct ? ENGINE_OWN_KEYS : [...ENGINE_OWN_KEYS, ...ENGINE_SESSION_KEYS];
}
