/** La lecture continue agit-elle ici ? Le réglage de l'appareil, la capacité du serveur et le réseau, tous les trois. */
import { useCoreFeature } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useContinuous } from "./musicSettings";

export function useContinuousOn(): boolean {
  const possible = useCoreFeature("octave.continuous");
  const on = useContinuous();
  const offline = useOfflineMode();
  return possible && on && !offline;
}
