/**
 * Les NOMS des copies locales de la photo de profil (`avatarCache.ts`) —
 * module PUR, testé sous vitest (`avatarCacheNames.test.ts`).
 *
 * Une copie porte l'étiquette de sa photo (`<compte>-<étiquette>.jpg`) : une
 * photo changée ou retirée n'a plus de copie à son nom, et l'ancienne ne
 * revient pas hors ligne. Sous un nom fixe, l'URI `file://` restait la même
 * d'une photo à l'autre, et le cache d'expo-image resservait l'ancienne image.
 */

/** Caractères alphanumériques seulement ; null si rien ne reste. */
function safeStem(value: string): string | null {
  const stem = value.replace(/[^A-Za-z0-9]/g, "");
  return stem === "" ? null : stem;
}

/** Le nom de la copie de la photo `tag` du compte `userId` ; null sans photo ou sans nom sûr. */
export function avatarFileName(userId: string, tag: string | null | undefined): string | null {
  const user = safeStem(userId);
  const photo = tag ? safeStem(tag) : null;
  return user === null || photo === null ? null : `${user}-${photo}.jpg`;
}

/**
 * Un fichier du dossier appartient-il à ce compte ? Ses copies de toute
 * étiquette, leurs fichiers temporaires (`.part`), et la copie sans étiquette
 * des versions d'avant (`<compte>.jpg`). Les noms de compte étant
 * alphanumériques, le séparateur (`-` ou `.`) écarte un compte dont le nom
 * commence pareil.
 */
export function isAvatarFileOf(fileName: string, userId: string): boolean {
  const user = safeStem(userId);
  return user !== null && (fileName.startsWith(`${user}-`) || fileName.startsWith(`${user}.`));
}
