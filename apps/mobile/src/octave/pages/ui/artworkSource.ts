/**
 * Octave mobile — la SOURCE d'une pochette, règle PURE (`artworkSource.test.ts`). Le moteur rend l'image prête dans la rangée
 * (`artwork` : `octave/rows/cover.rs`) ; ici, on choisit sa taille et on y joint la signature du compte :
 * - le cache disque d'`expo-image` est rangé par l'adresse SANS signature : une session renouvelée, ou un démarrage hors ligne,
 *   retrouve les pochettes déjà vues au lieu d'une case vide ;
 * - hors ligne, la pochette GARDÉE sur l'appareil avec le titre passe avant celle du serveur : elle ne dépend d'aucun cache.
 */
import type { OctaveArtworkAccess } from "@tentacle-tv/core/generated/octave/OctaveArtworkAccess";
import type { OctaveRowArtwork } from "@tentacle-tv/core/generated/octave/OctaveRowArtwork";
import { releaseArtForPixels } from "@tentacle-tv/api-client";

export type RowArtwork = OctaveRowArtwork;

export interface ArtworkImageSource {
  uri: string;
  cacheKey?: string;
}

/**
 * TRANSITION — une adresse que le moteur n'a pas rendue prête (une copie gardée, l'historique, la réponse d'un geste) : la même
 * image, `base` venant de lui. Part avec la dernière liste lue hors du moteur.
 */
export function artworkOfUrl(url: string | null | undefined, access: Pick<OctaveArtworkAccess, "base"> | null): RowArtwork | null {
  if (!url) return null;
  if (url.startsWith("/") && !url.startsWith("//")) return access ? { uri: `${access.base}${url}`, ours: true } : null;
  return access && url.startsWith(`${access.base}/`) ? { uri: url, ours: true } : { uri: url };
}

/** L'adresse qui couvre une place de `pixels` pixels réels : la plus petite taille qui suffit, sinon l'entière. */
export function sizedUri(art: RowArtwork, pixels: number): string {
  const step = art.steps?.find((one) => one.px >= pixels);
  return step?.uri ?? (art.steps ? art.uri : releaseArtForPixels(art.uri, pixels));
}

/** L'adresse telle qu'elle part : signée si elle est au serveur de la session, telle quelle sinon. */
export function signedUri(uri: string, ours: boolean | undefined, access: Pick<OctaveArtworkAccess, "signature"> | null): string {
  return ours && access?.signature ? `${uri}${uri.includes("?") ? "&" : "?"}${access.signature}` : uri;
}

export function artworkSource(art: RowArtwork | null, local: string | null, pixels: number, access: OctaveArtworkAccess | null, offline: boolean): ArtworkImageSource | null {
  if (local && (offline || !art)) return { uri: local };
  if (!art) return null;
  const uri = sizedUri(art, pixels);
  // Un fichier de l'appareil n'a ni signature ni cache à ranger.
  if (!/^https?:/i.test(uri)) return { uri };
  return { uri: signedUri(uri, art.ours, access), cacheKey: uri };
}
