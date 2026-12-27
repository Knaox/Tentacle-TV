/**
 * La photo de session hors ligne : profil et droits du compte de l'appareil, sans aucun
 * secret, dans la base du moteur (trente jours glissants, comptés par lui). Chaque passage
 * en ligne la repousse ; hors ligne, elle dit si le compte peut encore être tenu pour valide.
 */
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { askOffline, tellOffline } from "./engine/askOffline";

/** Écrit (ou repousse) la photo ; les droits déjà connus sont gardés. */
export function photographSession(storage: Pick<StorageAdapter, "getItem">): void {
  const profileJson = storage.getItem("tentacle_user");
  if (profileJson) tellOffline({ domain: "offline", type: "sessionCacheSet", profileJson });
}

/**
 * Le compte n'a plus été vu par son serveur depuis trente jours. Sans photo, rien ne le prouve : le moteur en prend une
 * dès qu'un compte se connecte (`offline/intents/keep.rs`, `first_photo`).
 */
export async function sessionPhotoExpired(): Promise<boolean> {
  const photo = await askOffline({ domain: "offline", type: "sessionCacheGet" });
  return photo?.expired === true;
}
