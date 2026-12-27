import type { CoreDoor } from "@tentacle-tv/core";
import { getCoreSession, restoreCoreSession, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { whenCoreLaunched } from "../../core/coreLaunch";

/**
 * La porte du moteur, une fois qu'il tient la session de l'app. Un lien qui lance l'app sur un film monte le lecteur AVANT que le
 * moteur soit lancé, puis avant qu'il ait relu la session : l'écran disait « La lecture n'a pas pu démarrer », à chaque fois.
 */
export async function playerDoor(): Promise<CoreDoor | null> {
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  if (door && getCoreSession() === null) await restoreCoreSession();
  return door;
}
