/**
 * La pochette d'un titre : l'adresse que le moteur rend prête (le jeton n'y est que vers la séance), ou, sans réseau, celle
 * gardée sur l'appareil.
 */
import { useSyncExternalStore } from "react";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { subscribeKeptMusic } from "../offline/keptMusic";
import { keptCoverForUrl } from "../offline/useKeptMusic";

/** `artworkUrl` : l'adresse telle que les listes la portent, sous laquelle la pochette gardée est rangée. */
export function useCover(artwork: string | null | undefined, artworkUrl: string | null | undefined): string | null {
  const offline = useOfflineMode();
  const read = () => (offline ? keptCoverForUrl(artworkUrl) : null) ?? artwork ?? null;
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}
