import type { KeyValueStore, PickerProfilesDto } from "@tentacle-tv/shared";
import { parseStoredUser, STORED_USER_KEY } from "../../auth/storedUser";
import { readActiveProfile } from "./profileSessionCore";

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
 * Rend l'étiquette à écrire (`tag`, `null` : photo retirée), que le moteur range dans les deux clés
 * (`session/setPhoto`) ; `null` tout court : rien à changer.
 */
export function listedPhotoToAdopt(storage: Pick<KeyValueStore, "getItem">, listing: Pick<PickerProfilesDto, "profiles"> | null | undefined): { tag: string | null } | null {
  const active = readActiveProfile(storage);
  if (active === null || !listing || !Array.isArray(listing.profiles)) return null;
  const listed = listing.profiles.find((profile) => profile.userId === active.id);
  if (listed === undefined) return null;
  const tag: unknown = listed.imageTag;
  if (tag !== null && (typeof tag !== "string" || tag === "")) return null;
  const user = parseStoredUser(storage.getItem(STORED_USER_KEY));
  if (user === null || user.Id !== active.id) return null;
  const known = (user.PrimaryImageTag ?? null) === tag && active.imageTag === tag;
  return known ? null : { tag };
}
