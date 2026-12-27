/**
 * TRANSITION — les écrans d'aujourd'hui qui lisent encore Jellyfin par React Query (l'accueil, une bibliothèque) ne savent pas
 * qu'un titre vient d'être regardé ; ceux du moteur, si. Le dernier passé au moteur, ce fichier s'en va.
 */
import type { QueryClient } from "@tanstack/react-query";

/** L'accueil n'est pas encore revenu à l'écran quand on quitte le lecteur : ces rangées se relisent tout de suite. */
const NOW = ["resume-items", "next-up", "watched-items", "watchlist", "latest-items"] as const;
/** Celles-ci, la prochaine fois qu'on les regarde. */
const LATER = ["item", "episodes", "seasons", "series-episodes", "all-episodes", "series-watch-state", "watchlist-series-ids", "library", "favorites"] as const;

/** `told` : Jellyfin a pris l'arrêt ; avant, il rendrait l'état d'avant. */
export function refreshAfterWatching(client: QueryClient, told: Promise<unknown>): void {
  void told.catch(() => undefined).then(() => {
    for (const key of NOW) void client.invalidateQueries({ queryKey: [key], refetchType: "all" });
    for (const key of LATER) void client.invalidateQueries({ queryKey: [key] });
  });
}
