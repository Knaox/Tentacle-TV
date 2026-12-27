/** Donner un lien à la feuille du système : iOS lit `url` (et propose « Copier »), Android ne lit que `message`. */
import { Platform, Share } from "react-native";

export async function shareLink(url: string, title: string): Promise<void> {
  // Refermée sans rien choisir : rien à dire.
  await Share.share(Platform.OS === "ios" ? { url, title } : { message: url, title }).catch(() => undefined);
}
