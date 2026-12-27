/** La lecture continue agit-elle ici ? Le réglage de l'appareil, la capacité du serveur et le réseau, tous les trois. */
import { useServerCapability } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useContinuous } from "./musicSettings";

export function useContinuousOn(): boolean {
  const capable = useServerCapability("music.suggestions");
  const on = useContinuous();
  const offline = useOfflineMode();
  return capable && on && !offline;
}
