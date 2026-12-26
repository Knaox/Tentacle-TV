import { getAppSession } from "../session/appSession";
import { refreshAccount } from "../session/engineSession";
import { confirmStoredUser } from "./storedUser";

let lastRefreshAt = Number.NEGATIVE_INFINITY;

/**
 * Relit le compte chez Jellyfin (nom, droits, photo) ; vrai si la PHOTO a changé — la copie locale
 * (`avatarCache`) est alors à refaire. Ne rejette jamais : hors ligne ou sur un refus, le compte gardé
 * reste tel quel. Le moteur lit, compare et écrit (`session/refreshUser`).
 *
 * `minIntervalMs` espace les relectures de confort (le premier plan) ; sans lui, la relecture part toujours.
 */
export async function refreshStoredUser(options: { minIntervalMs?: number } = {}): Promise<boolean> {
  const now = Date.now();
  if (options.minIntervalMs !== undefined && now - lastRefreshAt < options.minIntervalMs) return false;
  lastRefreshAt = now;
  const { userId } = getAppSession();
  const fresh = await refreshAccount();
  if (!fresh || !userId) return false;
  if (fresh.confirmed) confirmStoredUser(userId);
  return fresh.photoChanged;
}
