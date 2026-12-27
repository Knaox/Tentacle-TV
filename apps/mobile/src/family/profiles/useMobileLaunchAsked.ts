import { useWhoOffer } from "../who/useWhoOffer";

/** « Qui regarde ? » est-il proposé d'office au démarrage ? Sinon, ni case ni réglage. */
export function useMobileLaunchAsked(): boolean {
  return useWhoOffer()?.asked ?? false;
}
