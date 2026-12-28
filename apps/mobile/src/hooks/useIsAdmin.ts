import { useStoredUser } from "@/auth/useStoredUser";

/**
 * L'utilisateur connecté est-il administrateur Jellyfin ? Lu dans le miroir
 * `tentacle_user` de la réponse d'authentification ; `false` s'il est absent
 * ou illisible. Une seule lecture pour tous les écrans (réglages, tickets…).
 */
export function useIsAdmin(): boolean {
  return useStoredUser()?.Policy?.IsAdministrator === true;
}
