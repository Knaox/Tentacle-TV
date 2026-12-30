import type { MetaItem } from "../hero/MetaLine";

/**
 * Les mots du rabat de la carte ouverte (`OpenFlap`). PUR.
 */

/** Ce qui sépare deux informations. */
const DOT = " · ";
/** Ce qui sépare, dans une légende, le repère du reste (« S2 · É3 — Le Prince »). */
const DASH = " — ";

/** La légende d'une carte sans ce qu'il reste à voir : le pied du rabat le dit. */
function captionOf(subtitle: string | undefined, remaining: string | undefined): string {
  if (!subtitle) return "";
  if (!remaining || !subtitle.endsWith(remaining)) return subtitle;
  const rest = subtitle.slice(0, -remaining.length);
  return rest.endsWith(DASH) ? rest.slice(0, -DASH.length) : rest.trimEnd();
}

/**
 * La ligne sous le titre : la légende de la carte dès l'ouverture (« 1958 »,
 * « S2 · É3 — Le Prince »), que les détails complètent quand le focus a tenu
 * (« 1958 · 2 h 08 · Thriller ») — jamais remplacée : rien ne saute. Un seul
 * genre ; les pastilles et la note se lisent au pied.
 */
export function flapLine(subtitle: string | undefined, remaining: string | undefined, meta: readonly MetaItem[]): string {
  const caption = captionOf(subtitle, remaining);
  const words = meta.filter((item): item is string => typeof item === "string").map((item) => item.split(", ")[0]);
  const known = words.length > 0 && caption.startsWith(words[0]) ? words.slice(1) : words;
  return [caption, ...known.filter((word) => word !== caption)].filter(Boolean).join(DOT);
}

/** La phrase de focus dit ce que fait OK (« OK : demander ») : elle va au pied, pas en raison. */
export function isActionHint(note: string | undefined): boolean {
  return note?.startsWith("OK") ?? false;
}
