import { useOfflineMode } from "@/offline/useOfflineMode";
import { useWhoOffer } from "./who/useWhoOffer";

/** « Changer de profil » a-t-il un sens ici ? Deux profils au moins, et de quoi les joindre. Avec un serveur ou en direct. */
export function useCanSwitchProfile(): boolean {
  const offer = useWhoOffer();
  const offline = useOfflineMode();
  return offer?.canSwitch === true && !offline;
}
