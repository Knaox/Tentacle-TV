import { useActiveProfile } from "@/family/profiles/profileSessionState";
import { useCanSwitchProfile } from "@/family/useCanSwitchProfile";
import { useFamilyEntry } from "@/family/useFamilyEntry";

/** Ce que les réglages lisent de la Famille : tout vient de `src/family/`, qui le tient du moteur. */

/** Le nombre d'invitations reçues qui attendent une réponse. */
export function usePendingFamilyInvitationCount(): number {
  return useFamilyEntry().invitations;
}

/** « Changer de profil » a-t-il un sens ici ? */
export function useCanSwitchProfileFlag(): boolean {
  return useCanSwitchProfile();
}

/** L'app est-elle ouverte au nom d'un autre profil de la famille ? */
export function useIsProfileSession(): boolean {
  return useActiveProfile() !== null;
}

/** L'entrée « Famille » a-t-elle quelque chose à montrer à ce compte ? */
export function useFamilyEntryShown(): boolean {
  return useFamilyEntry().shown;
}
