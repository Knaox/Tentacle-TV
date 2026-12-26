import { useCoreQuery } from "@tentacle-tv/api-client";
import type { WhoOffer } from "@tentacle-tv/core/generated/WhoOffer";
import { useAppSession } from "@/session/useAppSession";

/** « Qui regarde ? » hors de l'ouverture : peut-on changer de profil, le réglage de l'appareil, le visage du moment. */
export function useWhoOffer(): WhoOffer | null {
  const { mode } = useAppSession();
  return useCoreQuery(mode === null ? null : { domain: "family", type: "whoOffer" } as const).data ?? null;
}
