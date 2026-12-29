/**
 * Le lien de playlist d'un autre Tentacle s'importe-t-il ici ? `null` : on ne le sait pas ENCORE. Un lien qui lance l'app arrive
 * avant que le serveur ait dit ce qu'il sait faire et ce que ce compte peut : le prendre pour un non perdait le lien.
 */
import { useQueryClient } from "@tanstack/react-query";
import { useAccountAbilities, useMusicShareLinkImport, useServerCapabilities } from "@tentacle-tv/api-client";

/** La question du droit « Partage public » (`usePublicSharingAllowed`, api-client). */
const RIGHT = ["share", "access"] as const;

export function useTentacleLinkRight(): boolean | null {
  const allowed = useMusicShareLinkImport();
  const { settled } = useServerCapabilities();
  const session = useAccountAbilities().kind !== "pending";
  const right = useQueryClient().getQueryState(RIGHT);
  // Sans réseau, la question attend sans fin : c'est non.
  const asking = right?.status === "pending" && right.fetchStatus !== "paused";
  return allowed || (settled && session && !asking ? false : null);
}
