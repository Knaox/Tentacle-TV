/**
 * La pochette d'un titre : celle gardée sur l'appareil d'abord, comme pour le son (rien à demander, et elle est là dès que le
 * réseau part) ; sinon l'adresse que le moteur rend prête (le jeton n'y est que vers la séance).
 */
import { useSyncExternalStore } from "react";
import { subscribeKeptMusic } from "../offline/keptMusic";
import { keptCoverForUrl } from "../offline/useKeptMusic";

/** `artworkUrl` : l'adresse telle que les listes la portent, sous laquelle la pochette gardée est rangée. */
export function useCover(artwork: string | null | undefined, artworkUrl: string | null | undefined): string | null {
  const read = () => keptCoverForUrl(artworkUrl) ?? artwork ?? null;
  return useSyncExternalStore(subscribeKeptMusic, read, read);
}
