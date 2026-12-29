/**
 * Octave mobile — les pochettes que la recherche attend avant de se montrer (`octave.searchArtwork`) : mises d'avance dans le cache
 * d'`expo-image`, puis le moteur le sait. Passé leur budget, il montre les résultats sans les attendre.
 */
import { Image } from "expo-image";
import { askCore, onCoreDoorReady } from "@tentacle-tv/api-client";
import { artworkOfUrl, signedUri } from "../ui/artworkSource";
import { artworkAccess } from "../env/artworkAccess";

/** L'adresse telle que `Artwork` l'affichera. */
function addressOf(url: string): string | null {
  const access = artworkAccess();
  const art = artworkOfUrl(url, access);
  return art && signedUri(art.uri, art.ours, access);
}

onCoreDoorReady((door) => {
  door.subscribe((event) => {
    if (event.domain !== "octave" || event.type !== "searchArtwork") return;
    const { run, section, urls } = event;
    const addresses = urls.map(addressOf).filter((one): one is string => one !== null);
    void Image.prefetch(addresses, "memory-disk")
      .catch(() => false)
      .then(() => askCore(door, { domain: "octave", type: "searchArtReady", run, section }));
  });
});
