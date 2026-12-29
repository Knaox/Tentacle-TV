/**
 * Octave mobile — l'album qu'une CARTE montrait au moment du toucher : sa page l'affiche aussitôt (pochette, nom, artistes, année),
 * ses titres arrivent dessous avec la réponse de l'extension. Rien n'est inventé : ce que la carte affichait déjà. Borné.
 */
import type { MusicAlbum } from "@tentacle-tv/shared/music";

const MAX = 200;
const previews = new Map<string, MusicAlbum>();

/** Retient l'album d'une carte, sous l'adresse de sa page. */
export function rememberAlbumPreview(target: string, album: MusicAlbum): void {
  previews.delete(target);
  previews.set(target, album);
  while (previews.size > MAX) previews.delete(previews.keys().next().value as string);
}

/** L'album retenu pour cette page, sans ses titres ni son label : la page ne montre que ce que la carte montrait. */
export function albumPreview(target: string): MusicAlbum | undefined {
  const album = previews.get(target);
  return album && { ...album, tracks: undefined, label: undefined };
}
