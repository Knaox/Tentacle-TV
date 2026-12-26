/**
 * Le compte de la session, gardé dans `tentacle_user` — le DTO Jellyfin rendu à la connexion, puis
 * relu (`refreshStoredUser.ts`) : une photo changée depuis le web, ajoutée ou retirée doit se voir ici.
 * Ceux qui l'affichent s'y abonnent. Le MOTEUR est seul à l'écrire (`session/account_card.rs`).
 *
 * Module PUR (ni React Native ni Expo) : testé sous vitest.
 */

export const STORED_USER_KEY = "tentacle_user";

export interface StoredUser {
  Id: string;
  Name?: string;
  PrimaryImageTag?: string | null;
  Policy?: { IsAdministrator?: boolean; [field: string]: unknown };
  [field: string]: unknown;
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const isUser = (value: unknown): value is StoredUser =>
  isRecord(value) && typeof value.Id === "string" && value.Id !== "";

/** Le profil d'une valeur stockée, ou `null` (absente, illisible, sans `Id`). */
export function parseStoredUser(raw: string | null): StoredUser | null {
  if (raw === null) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return isUser(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

const listeners = new Set<() => void>();

/** Abonnement aux réécritures du profil (pour `useSyncExternalStore`). */
export function subscribeStoredUser(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Le moteur a réécrit le compte (connexion, relecture, bascule de profil) : ceux qui l'affichent — la
 *  puce de l'en-tête, déjà montée — le relisent. Dit par `session/engineSession.ts`. */
export function notifyStoredUserChange(): void {
  for (const listener of listeners) listener();
}

/**
 * Les comptes dont JELLYFIN a confirmé le profil depuis le lancement : une
 * relecture COMPLÈTE (`/Users/Me`) adoptée. Avant, le profil stocké peut dater
 * d'une autre session — l'absence de photo qu'il dit n'est pas un constat
 * (l'invitation aux avatars attend ce constat).
 */
const confirmedUsers = new Set<string>();
const confirmationListeners = new Set<() => void>();

/** Le profil de ce compte a-t-il été relu chez Jellyfin depuis le lancement ? */
export function isStoredUserConfirmed(userId: string | null | undefined): boolean {
  return !!userId && confirmedUsers.has(userId);
}

/** Abonnement aux confirmations (pour `useSyncExternalStore`). */
export function subscribeUserConfirmation(listener: () => void): () => void {
  confirmationListeners.add(listener);
  return () => {
    confirmationListeners.delete(listener);
  };
}

/** Jellyfin a rendu ce compte ENTIER (`refreshStoredUser.ts`) : son profil est confirmé. */
export function confirmStoredUser(userId: string): void {
  if (confirmedUsers.has(userId)) return;
  confirmedUsers.add(userId);
  for (const listener of confirmationListeners) listener();
}

/**
 * L'URL de la photo, adressée par son étiquette : une photo changée change
 * d'URL, et le cache disque d'expo-image ne peut plus resservir l'ancienne.
 * `jellyfinBase` : le relais du serveur, ou Jellyfin lui-même en direct (`useJellyfinBase`).
 * `null` sans photo ou sans adresse.
 */
export function profilePhotoUrl(jellyfinBase: string, userId: string, tag: string | null | undefined): string | null {
  if (!jellyfinBase || !tag) return null;
  return `${jellyfinBase}/Users/${encodeURIComponent(userId)}/Images/Primary?tag=${encodeURIComponent(tag)}&quality=90&maxWidth=200`;
}
