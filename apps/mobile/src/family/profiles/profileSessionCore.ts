import { subscribeStoredUser } from "../../auth/storedUser";

/**
 * LA SESSION DE PROFIL, lue avant que le moteur ait démarré (le premier rendu en a besoin) : l'app est-elle ouverte au nom d'un
 * autre profil de la famille, et quel compte s'y est connecté ? Le moteur écrit ces clés, et lui seul
 * (`core/…/family/profile_session_write.rs`) ; ici, on ne fait que les lire. PUR.
 */

/** Abonnement à la session : le moteur dit chaque bascule par la relecture du compte (`engineSession.ts`). */
export const subscribeProfileSession = subscribeStoredUser;

/** Le profil actif : ce qu'il faut pour savoir qu'il y en a un. */
export interface ActiveProfile {
  id: string;
  name: string;
}

type Stored = { getItem(key: string): string | null };

function parsed(raw: string | null | undefined): Record<string, unknown> {
  try {
    const value: unknown = raw ? JSON.parse(raw) : null;
    return typeof value === "object" && value !== null ? value as Record<string, unknown> : {};
  } catch {
    return {};
  }
}

const text = (value: unknown): string | null => (typeof value === "string" && value ? value : null);

let lastKey: string | null = null;
let lastProfile: ActiveProfile | null = null;

/** Le profil actif, ou null (session personnelle). Une marque qui n'est pas celle du compte ouvert ne vaut rien. Stable tant que rien ne change. */
export function readActiveProfile(storage: Stored): ActiveProfile | null {
  const [mark, user] = [storage.getItem("tentacle_profile_session"), storage.getItem("tentacle_user")];
  const key = `${mark ?? ""}\u0000${user ?? ""}`;
  if (key === lastKey) return lastProfile;
  lastKey = key;
  const { id, name } = parsed(mark);
  const profile = text(id) && typeof name === "string" && parsed(user).Id === id ? { id: id as string, name } : null;
  lastProfile = profile;
  return profile;
}

/** Le compte qui s'est connecté à l'app, même pendant un profil : sa session est alors mise de côté. */
export function readAccountUserId(storage: Stored): string | null {
  const user = readActiveProfile(storage) ? text(parsed(storage.getItem("tentacle_account_session")).user) : storage.getItem("tentacle_user");
  return text(parsed(user).Id);
}
