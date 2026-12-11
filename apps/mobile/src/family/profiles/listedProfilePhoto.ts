import type { KeyValueStore, PickerProfilesDto } from "@tentacle-tv/shared";
import { notifyStoredUserChange, parseStoredUser, STORED_USER_KEY } from "../../auth/storedUser";
import { readActiveProfile, rememberActiveProfilePhoto } from "./profileSessionCore";

/**
 * La photo du profil en cours pendant une SESSION DE PROFIL, reprise de
 * « Qui regarde ? » — module PUR (ni React ni React Native) : testé sous
 * vitest (`switchSession.test.ts`).
 *
 * En session personnelle, `/Users/Me` relit le compte (`refreshStoredUser`).
 * Un profil ne le peut pas (jeton d'appareil) : son `tentacle_user` n'était
 * écrit qu'au choix du profil, et l'étiquette figée dans l'URL de la photo
 * faisait resservir l'ancienne image, même après un redémarrage. La liste du
 * sélecteur (lue avec le jeton du compte, relue à l'ouverture, au retour au
 * premier plan et sur `family:update`) porte l'étiquette de chaque profil :
 * c'est elle qui fait foi.
 *
 * Le profil se cherche par l'identifiant de la marque locale (celui que porte
 * `tentacle_user`), pas par `currentProfileId` : la photo d'un profil est la
 * même quel que soit le profil en cours, et seule la marque dit quel
 * enregistrement on réécrit.
 *
 * Une étiquette `null` dit « sans photo » : elle est reprise (la photo retirée
 * disparaît). Un champ absent ne dit rien : on ne touche à rien.
 *
 * Vrai si l'étiquette de `tentacle_user` a changé.
 */
export function adoptListedProfilePhoto(storage: KeyValueStore, listing: Pick<PickerProfilesDto, "profiles"> | null | undefined): boolean {
  const active = readActiveProfile(storage);
  if (active === null || !listing || !Array.isArray(listing.profiles)) return false;
  const listed = listing.profiles.find((profile) => profile.userId === active.id);
  if (listed === undefined) return false;
  const tag: unknown = listed.imageTag;
  if (tag !== null && (typeof tag !== "string" || tag === "")) return false;
  const user = parseStoredUser(storage.getItem(STORED_USER_KEY));
  if (user === null || user.Id !== active.id) return false;

  const userChanged = (user.PrimaryImageTag ?? null) !== tag;
  if (userChanged) {
    const { PrimaryImageTag: _previous, ...rest } = user;
    storage.setItem(STORED_USER_KEY, JSON.stringify(tag === null ? rest : { ...rest, PrimaryImageTag: tag }));
  }
  // La marque aussi (la feuille « Changer de profil », l'invitation aux avatars) ;
  // elle prévient d'elle-même ceux qui lisent le compte stocké quand elle change.
  const markerChanged = active.imageTag !== tag;
  rememberActiveProfilePhoto(storage, tag);
  if (userChanged && !markerChanged) notifyStoredUserChange();
  return userChanged;
}
