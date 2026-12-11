import { FirstRunHost } from "../firstRun/FirstRunHost";
import { ActiveProfilePhotoSync } from "./ActiveProfilePhotoSync";
import { ProfileLaunchGate } from "./ProfileLaunchGate";
import { ProfileSwitcherHost } from "./ProfileSwitcherHost";

/**
 * Les hôtes du lancement de la Famille, montés une fois à la racine : « Qui
 * regarde ? » (`ProfileLaunchGate`), puis le premier lancement du profil
 * (`FirstRunHost`) — l'ordre de la TV : profil et PIN, puis l'accueil, puis la photo —,
 * et la feuille « Changer de profil » (`openProfileSwitcher()`). Le premier
 * lancement attend le retour dans Tentacle en mode Octave (`firstRun` faux).
 * Pendant une session de profil, sa photo suit « Qui regarde ? »
 * (`ActiveProfilePhotoSync`), dans Tentacle comme dans Octave.
 */
export function FamilyLaunchHosts({ firstRun = true }: { firstRun?: boolean }) {
  return (
    <>
      <ProfileLaunchGate />
      {firstRun ? <FirstRunHost /> : null}
      <ProfileSwitcherHost />
      <ActiveProfilePhotoSync />
    </>
  );
}
