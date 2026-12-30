import { setFamilyGuestPhoto } from "@tentacle-tv/api-client";
import { FAMILY_GUEST_PHOTO_TYPES, type FamilyGuestPhotoType } from "@tentacle-tv/shared";
import { avatarImageUrl, avatarPhotoFromDataUrl, type AvatarPhotoPayload } from "@tentacle-tv/tv-core";

/** Le plus long qu'on attende l'image et son envoi : au-delà, c'est un échec. */
const SEND_TIMEOUT_MS = 20_000;

/** L'image entière d'un personnage, lue chez le serveur Tentacle (`/avatars/<id>.webp`). */
export async function fetchAvatarPhoto(serverUrl: string | null, id: string): Promise<AvatarPhotoPayload> {
  const url = avatarImageUrl(serverUrl, id, "full");
  if (!url) throw new Error("avatar : pas de serveur");
  const response = await fetch(url);
  if (!response.ok) throw new Error(`avatar ${response.status}`);
  // Le type vient de l'en-tête : le blob d'Android n'en porte aucun (tv-core `avatarPhotoFromDataUrl`).
  const declaredType = response.headers.get("content-type");
  const photo = avatarPhotoFromDataUrl(await readAsDataUrl(await response.blob()), declaredType);
  if (!photo) throw new Error("avatar : pas une image");
  return photo;
}

/**
 * Un personnage devient la photo d'un INVITÉ : le serveur l'habille
 * (`setGuestPhoto`, `family.guestPhotos`) — depuis sa fiche comme à sa création.
 * Lève si l'image manque, si son type n'est pas accepté, ou sur un refus.
 */
export async function sendGuestPhoto(serverUrl: string | null, userId: string, id: string): Promise<void> {
  const photo = await withTimeout(fetchAvatarPhoto(serverUrl, id));
  const type = FAMILY_GUEST_PHOTO_TYPES.find((accepted): accepted is FamilyGuestPhotoType => accepted === photo.mime);
  if (!type) throw new Error("avatar : type refusé");
  await withTimeout(setFamilyGuestPhoto({ userId, photo: { image: photo.base64, type } }));
}

/** Le `FileReader` de React Native : le seul chemin vers le base64 d'un corps binaire (ni `Buffer`, ni `btoa` fiable). */
function readAsDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => (typeof reader.result === "string" ? resolve(reader.result) : reject(new Error("avatar : lecture")));
    reader.onerror = () => reject(new Error("avatar : lecture"));
    reader.readAsDataURL(blob);
  });
}

export function withTimeout<T>(promise: Promise<T>, ms = SEND_TIMEOUT_MS): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("avatar : délai")), ms);
    promise.then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error: unknown) => {
        clearTimeout(timer);
        reject(error);
      },
    );
  });
}
