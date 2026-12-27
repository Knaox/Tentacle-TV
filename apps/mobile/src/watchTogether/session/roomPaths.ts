/** Où mène la soirée : sa salle, l'affinité, le lecteur. L'adresse de l'instant est posée par le fournisseur. */
import { router } from "expo-router";
import { isPlayerPath } from "@tentacle-tv/shared";
import { aimPlayer, openPlayer, type PlayTarget } from "@/player/openPlayer";
import { playerHref } from "@/player/session/playerAddress";

export const HALL = "/watch-together";
export const AFFINITY = "/watch-together/affinity";

let here = "/";
export const setPath = (path: string): void => { here = path; };
export const pathNow = (): string => here;
export const isWatching = (): boolean => isPlayerPath(here);

export function openHall(): void {
  if (here === HALL) return;
  here = HALL;
  router.push(HALL);
}

export function openAffinityPage(): void {
  if (here === AFFINITY) return;
  here = AFFINITY;
  router.push(AFFINITY);
}

/** Le lecteur, pour toute la salle. Depuis l'affinité, il prend sa place : elle est finie. */
export function watchTogether(target: PlayTarget): void {
  if (here === AFFINITY) {
    aimPlayer(target);
    router.replace(playerHref(target) as never);
  } else openPlayer(target, { asked: "room" });
  here = `/watch/${target.itemId}`;
}
