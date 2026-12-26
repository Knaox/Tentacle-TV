/**
 * La photo de session hors ligne : profil et droits du compte de l'appareil, sans aucun
 * secret, dans la base du moteur (trente jours glissants, comptés par lui). Chaque passage
 * en ligne la repousse ; hors ligne, elle dit si le compte peut encore être tenu pour valide,
 * et ce qu'il a le droit de garder.
 */
import type { StorageAdapter } from "@tentacle-tv/api-client";
import type { OfflineDownloadCapabilities } from "@tentacle-tv/core/generated/OfflineDownloadCapabilities";
import { askOffline, tellOffline } from "./engine/askOffline";

/** Rien ne se garde : pas encore su, ou refusé. */
export const NO_CAPABILITIES: OfflineDownloadCapabilities = {
  downloads: false, remuxDownloads: false, lightDownloads: false, audioConversion: false, lightPresets: [],
};

/** Écrit (ou repousse) la photo ; les droits déjà connus sont gardés. */
export function photographSession(storage: Pick<StorageAdapter, "getItem">): void {
  const profileJson = storage.getItem("tentacle_user");
  if (profileJson) tellOffline({ domain: "offline", type: "sessionCacheSet", profileJson });
}

/** Le compte n'a plus été vu par son serveur depuis trente jours, ou jamais. */
export async function sessionPhotoExpired(): Promise<boolean> {
  const photo = await askOffline({ domain: "offline", type: "sessionCacheGet" });
  return photo === null || photo.expired;
}

/** Les droits de garder : relus chez le fournisseur (`refresh`), sinon ceux de la photo. */
export const keepCapabilities = (refresh: boolean): Promise<OfflineDownloadCapabilities> =>
  askOffline({ domain: "offline", type: "keepCapabilities", refresh }).then((said) => said.capabilities);
