/** Les images gardées avec un titre, sur le disque : la première qui est là, dans l'ordre de l'usage. */
import { localExists, metaUri } from "../engine/deviceFiles";

/** Une affiche debout : la sienne pour un film, celle de la série pour un épisode (la sienne est couchée). */
const POSTER = ["series-primary.jpg", "primary.jpg"] as const;
/** Une image couchée, d'un titre à reprendre : un épisode a la sienne. */
const STILL = ["backdrop.jpg", "primary.jpg"] as const;
const EPISODE_STILL = ["primary.jpg", "backdrop.jpg"] as const;

function first(itemId: string, names: readonly string[]): string | null {
  for (const name of names) {
    const uri = metaUri(itemId, name);
    if (localExists(uri)) return uri;
  }
  return null;
}

export const posterOf = (itemId: string): string | null => first(itemId, POSTER);
export const stillOf = (itemId: string, episode: boolean): string | null => first(itemId, episode ? EPISODE_STILL : STILL);
/** Le décor d'une scène : un épisode a gardé celui de sa série. */
export const backdropOf = (itemId: string): string | null => first(itemId, STILL);
export const logoOf = (itemId: string): string | null => first(itemId, ["logo.png"]);
