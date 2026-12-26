/**
 * Cache local de la photo de profil, PAR compte.
 *
 * Hors ligne, l'image de l'avatar pointe vers Jellyfin et échoue : l'utilisateur
 * retombe sur son initiale dans une application pourtant utilisable. Une photo
 * de profil est un repère d'identité ; la perdre au premier tunnel donne
 * l'impression d'être déconnecté.
 *
 * Emplacement : `Documents/offline-avatars/<compte>-<étiquette>.jpg`, HORS de
 * la racine des titres — « tout retirer » ne doit pas effacer un visage. Aucun
 * secret. Le nom porte l'étiquette de la photo (`avatarCacheNames.ts`) : une
 * photo changée ou retirée ne revient pas hors ligne, et une copie déjà faite
 * pour l'étiquette du moment ne se refait pas.
 */

import { Directory, File, Paths } from "expo-file-system";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { parseStoredUser, profilePhotoUrl, STORED_USER_KEY } from "@/auth/storedUser";
import { imageBytesComplete } from "@/avatars/imageCompleteness";
import { avatarFileName, isAvatarFileOf } from "./avatarCacheNames";

const DIR_NAME = "offline-avatars";
/**
 * Au-delà, ce n'est pas la photo qu'on croit. Un personnage de la galerie part en PNG 512 × 512 (~550 Kio,
 * relevé du banc mo2) : l'ancien plafond de 512 Kio refusait toute copie, et le hors ligne retombait sur l'initiale.
 */
const MAX_BYTES = 2 * 1024 * 1024;

function avatarDir(): Directory {
  const dir = new Directory(Paths.document, DIR_NAME);
  dir.create({ intermediates: true, idempotent: true });
  return dir;
}

function avatarFile(userId: string, tag: string | null | undefined): File | null {
  const name = avatarFileName(userId, tag);
  return name === null ? null : new File(avatarDir(), name);
}

/** La copie de la photo `tag` : URI `file://` réutilisable directement en `source`, ou `null`. */
export function cachedAvatarUri(userId: string, tag: string | null | undefined): string | null {
  try {
    const file = avatarFile(userId, tag);
    return file !== null && file.exists && file.size > 0 ? file.uri : null;
  } catch {
    return null;
  }
}

/** Retire les fichiers de ce compte, sauf `keep` (la copie de l'étiquette du moment). */
function pruneAvatars(userId: string, keep: string | null): void {
  for (const entry of avatarDir().list()) {
    if (entry instanceof File && entry.name !== keep && isAvatarFileOf(entry.name, userId)) entry.delete();
  }
}

/** Récupère la photo servie par Jellyfin, la dépose sous son étiquette et retire les autres (best-effort). */
async function cacheAvatarFrom(userId: string, tag: string, url: string, token: string): Promise<void> {
  try {
    const target = avatarFile(userId, tag);
    if (target === null) return;
    const res = await fetch(url, { headers: { "X-Emby-Token": token } });
    if (!res.ok) return;
    const bytes = new Uint8Array(await res.arrayBuffer());
    // Une réponse tronquée ne remplace jamais une copie entière.
    if (bytes.byteLength === 0 || bytes.byteLength > MAX_BYTES || !imageBytesComplete(bytes)) return;
    // Écriture par fichier temporaire puis renommage : une coupure en cours
    // d'écriture laisserait sinon un JPEG tronqué.
    const tmp = new File(target.parentDirectory, `${target.name}.part`);
    if (!tmp.exists) tmp.create({ overwrite: true });
    tmp.write(bytes);
    if (target.exists) target.delete();
    tmp.move(target);
    pruneAvatars(userId, target.name);
  } catch {
    // Hors ligne, l'appel échoue et la copie précédente reste.
  }
}

/** Retire les photos d'un compte (déconnexion définitive, changement de serveur, photo retirée). */
export function forgetAvatar(userId: string): void {
  try {
    pruneAvatars(userId, null);
  } catch {
    // Rien à retirer.
  }
}

/**
 * Aligne la copie locale sur le profil stocké (`tentacle_user`) : une photo
 * présente est recopiée sous son étiquette du moment (rien ne repart si cette
 * copie existe déjà), une photo retirée est oubliée. Appelé à chaque passage
 * en ligne APRÈS la relecture du profil, et dès qu'une relecture change
 * l'étiquette ; best-effort. Un profil illisible ou d'un autre compte ne prouve
 * aucun retrait : la copie reste.
 */
export function syncAvatarCache(userId: string, serverUrl: string, token: string, storage: StorageAdapter): void {
  const user = parseStoredUser(storage.getItem(STORED_USER_KEY));
  if (user === null || user.Id !== userId) return;
  const tag = user.PrimaryImageTag ?? null;
  if (tag === null) {
    forgetAvatar(userId);
    return;
  }
  // Déjà gardée sous cette étiquette : seuls les restes (anciennes étiquettes, copie d'avant) partent.
  if (cachedAvatarUri(userId, tag) !== null) {
    try {
      pruneAvatars(userId, avatarFileName(userId, tag));
    } catch {
      // Le ménage attendra le prochain passage.
    }
    return;
  }
  // La même URL que l'écran : l'image affichée et la copie ne divergent pas.
  const url = profilePhotoUrl(`${serverUrl}/api/jellyfin`, userId, tag);
  if (url !== null) void cacheAvatarFrom(userId, tag, url, token);
}
