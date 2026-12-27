/**
 * UN TITRE CHOISI, SEUL DANS SON GROUPE : il attend dans la salle au lieu de partir, et l'on invite avant de lancer. Seul ou
 * pas, c'est le moteur qui le dit (`choiceWaits`). À deux, choisir un titre le lance pour tous. Ce que la salle lance elle-même
 * et ce qui s'enchaîne depuis le lecteur passe toujours.
 */
import type { PlayTarget } from "@/player/openPlayer";
import { isOfflineMode } from "@/offline/connectivityStore";
import { askRoom, doInRoom } from "./roomDoor";
import { openHall, watchTogether } from "./roomPaths";
import { readRoom, showRoom } from "./roomStore";

/** Ce qu'on a choisi, tel qu'on l'a choisi : sa version, son instant. */
let chosen: PlayTarget | null = null;

/** Met ce titre au programme ; la salle le montre tout de suite, le moteur le redira. */
export function putOn(target: PlayTarget): void {
  chosen = target;
  const { session } = readRoom();
  if (session) showRoom({ session: { ...session, waitingItemId: target.itemId, shownItemId: target.itemId, live: false } });
  void doInRoom({ type: "sessionProgram", itemId: target.itemId });
}

/** La garde du lecteur (`openPlayer`) : vrai, le titre reste dans la salle. */
export function holdForTheRoom(target: PlayTarget): boolean {
  if (!readRoom().session?.choiceWaits || isOfflineMode()) return false;
  putOn(target);
  openHall();
  return true;
}

/** « Lancer pour tous » : le titre que montre la salle. */
export async function launchForAll(): Promise<void> {
  const { session } = readRoom();
  const itemId = session?.shownItemId;
  if (!itemId) return;
  // La salle l'a déjà et plus personne ne le regarde : le moteur remet d'abord son heure en place.
  if (session.room?.itemId === itemId && !session.live) await askRoom({ type: "sessionLaunch", itemId });
  watchTogether(chosen !== null && chosen.itemId === itemId ? chosen : { itemId });
}
