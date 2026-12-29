/** Octave (mobile) — à qui est l'app en ce moment : `<serveur>|<compte>` (profil de la Famille compris), ou `null` sans session. */
import { octaveOwnerOf, SERVER_URL_KEY, STORED_USER_KEY } from "../launch/octaveLaunchRules";
import { octaveStorage } from "./octaveModeStore";

export function currentOctaveOwner(): string | null {
  const storage = octaveStorage();
  return storage ? octaveOwnerOf(storage.getItem(SERVER_URL_KEY), storage.getItem(STORED_USER_KEY)) : null;
}
