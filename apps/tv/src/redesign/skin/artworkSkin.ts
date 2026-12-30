import { skinOfSamples } from "@tentacle-tv/theme";
import { sampleBlurHash, type ArtworkPalette } from "../color/artworkPalette";
import { BRAND_SKIN, type Skin } from "./skin";

/**
 * La peau d'un titre, depuis l'empreinte floue que Jellyfin joint à chaque
 * image (BlurHash) : aucune image à décoder, aucun aller-retour. Sans
 * empreinte lisible, celle de la marque. Gardée en mémoire : le focus revient
 * souvent sur les mêmes œuvres.
 */
const known = new Map<string, Skin>();
const KNOWN_MAX = 300;

export function skinOfArtwork(blurHash?: string | null): Skin {
  if (!blurHash) return BRAND_SKIN;
  const found = known.get(blurHash);
  if (found) return found;
  const skin = skinOfSamples(sampleBlurHash(blurHash));
  if (known.size >= KNOWN_MAX) known.delete(known.keys().next().value as string);
  known.set(blurHash, skin);
  return skin;
}

/** La même, pour une vue qui a déjà la palette d'une œuvre ; la palette neutre rend la marque. */
export function skinOfPalette(palette: ArtworkPalette | null | undefined): Skin {
  return skinOfArtwork(palette?.hash);
}
