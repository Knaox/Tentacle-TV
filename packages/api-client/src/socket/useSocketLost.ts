import { useSyncExternalStore } from "react";
import { getSocketStatus, onSocketStatus } from "./tentacleSocket";

const isLost = (): boolean => getSocketStatus() === "closed" || getSocketStatus() === "authError";

/**
 * Le canal du serveur est-il PERDU ? Ouvert, il annonce lui-même une notification ou un ajout : rien ne se relève. Le relevé
 * n'est que le repli d'un canal qui ne se rouvre pas ; fermé exprès (app derrière), personne ne relève non plus. Le composant
 * ne se redessine que si la réponse change.
 */
export function useSocketLost(): boolean {
  return useSyncExternalStore(onSocketStatus, isLost, isLost);
}
