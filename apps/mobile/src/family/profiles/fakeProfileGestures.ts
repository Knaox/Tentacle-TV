/** Ce que fait le moteur d'une session de profil (`session/openProfile`, `family/profileFallback`), pour les
 *  essais : les mêmes écritures, par le module partagé que le moteur a porté (parité prouvée). */
import { activeProfileOf, enterProfile, profileMarkerIn, returnToAccount, type KeyValueStore } from "@tentacle-tv/shared";
import type { ProfileGestures } from "./switchSession";

export function fakeProfileGestures(storage: KeyValueStore): ProfileGestures {
  return {
    open: async (picked) => {
      if (picked.personal) {
        if (!profileMarkerIn(storage).profile) return false;
        return returnToAccount(storage) || null;
      }
      return enterProfile(storage, { token: picked.token, user: picked.user, profile: activeProfileOf(picked.profile) }) || null;
    },
    back: async () => profileMarkerIn(storage).profile !== null && returnToAccount(storage),
  };
}
