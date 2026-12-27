import { useCallback, useSyncExternalStore } from "react";
import type { FilmClock } from "../session/clock";

/** L'instant du film, à la seconde : ce qu'un texte montre. La barre, elle, suit l'horloge sans redessiner. */
export function useFilmSecond(clock: FilmClock): number {
  return useSyncExternalStore(useFollow(clock), () => Math.floor(clock.read().position));
}

export function useFilmDuration(clock: FilmClock): number {
  return useSyncExternalStore(useFollow(clock), () => clock.read().duration);
}

function useFollow(clock: FilmClock) {
  return useCallback((changed: () => void) => clock.follow(changed), [clock]);
}
