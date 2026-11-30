/**
 * Ce qu'une lecture sait de l'extension (son identifiant, ses hôtes d'images,
 * le budget de nœuds qui reste), et les IMAGES : une image passe par la racine
 * de l'extension, ou vient d'un hôte que le manifeste déclare — sinon elle
 * n'est pas dessinée. Pendant Rust : `extensions/views/media.rs`.
 */

import type { ViewImage, ViewLogo } from "./viewContract";
import { readImageSource } from "./viewPath";
import { isRecord, readLine, readList } from "./viewText";

export interface ViewReadContext {
  pluginId: string;
  imageHosts: readonly string[];
  budget: { nodes: number };
}

/** Une image : `"<source>"` ou `{ src, alt }`. */
export function readImage(value: unknown, context: ViewReadContext): ViewImage | null {
  const source = isRecord(value) ? value.src : value;
  const resolved = readImageSource(source, context.pluginId, context.imageHosts);
  if (!resolved) return null;
  return { url: resolved.url, auth: resolved.auth, alt: isRecord(value) ? readLine(value.alt, 120) : null };
}

/** Un logo : un libellé (ses initiales si l'image manque), et son image. */
export function readLogo(value: unknown, context: ViewReadContext): ViewLogo | null {
  if (!isRecord(value)) return null;
  const label = readLine(value.label, 40);
  return label ? { label, image: readImage(value.image, context) } : null;
}

/** Les logos d'un élément (6 au plus ; au-delà, l'app dit « +N »). */
export const readLogos = (value: unknown, context: ViewReadContext): ViewLogo[] =>
  readList(value, 6, (raw) => readLogo(raw, context));
