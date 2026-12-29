/**
 * La copie locale de la photo de profil, PAR compte, relue hors ligne : l'image pointe vers Jellyfin et échoue, et une
 * photo est un repère d'identité — la perdre au premier tunnel donne l'impression d'être déconnecté.
 *
 * `Documents/offline-avatars/<compte>-<étiquette>.jpg`. Le moteur la prend, la remplace et l'efface
 * (`offline/account_photo.rs`) ; ici, on la montre. Le nom porte l'étiquette de la photo : une photo changée ou retirée
 * ne revient pas hors ligne, et l'URI change avec elle (sous un nom fixe, expo-image resservait l'ancienne).
 */
import { Directory, File, Paths } from "expo-file-system";
import { avatarFileName } from "./avatarCacheNames";

const DIR_NAME = "offline-avatars";

/** La copie de la photo `tag` : URI `file://` réutilisable directement en `source`, ou `null`. */
export function cachedAvatarUri(userId: string, tag: string | null | undefined): string | null {
  const name = avatarFileName(userId, tag);
  if (name === null) return null;
  try {
    const file = new File(new Directory(Paths.document, DIR_NAME), name);
    return file.exists && file.size > 0 ? file.uri : null;
  } catch {
    return null;
  }
}
