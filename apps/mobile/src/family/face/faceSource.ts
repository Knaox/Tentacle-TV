import type { ImageSource } from "expo-image";

/**
 * La photo d'un profil, sous une seule clé de cache. La même photo a deux adresses (par le serveur Tentacle, ou droit chez
 * Jellyfin, selon la route du moment) : sans clé à elle, le serveur éteint, l'app ne retrouvait pas celle qu'elle avait montrée.
 * Une photo sans version (`tag=`) garde son adresse pour clé : rien ne dirait qu'elle a changé.
 */
export function faceSource(url: string): ImageSource {
  const at = url.indexOf("/Users/");
  return at > 0 && url.includes("tag=") ? { uri: url, cacheKey: url.slice(at) } : { uri: url };
}
