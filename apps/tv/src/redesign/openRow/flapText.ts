import { synopsisSentenceEnds } from "@tentacle-tv/tv-core";
import type { MetaItem } from "../hero/MetaLine";
import { fitTitleLines } from "../text/fitTitle";

/**
 * Les mots du rabat de la carte ouverte (`OpenFlap`). PUR.
 */

/** Ce qui sépare deux informations. */
const DOT = " · ";
/** Ce qui sépare, dans une légende, le repère du reste (« S2 · É3 — Le Prince »). */
const DASH = " — ";

/**
 * La ligne sous le titre : la légende de la carte dès l'ouverture (« 1958 »,
 * « S2 · É3 — Le Prince »), que les détails complètent quand le focus a tenu
 * (« 1958 · 2 h 08 · Thriller ») — jamais remplacée : rien ne saute. Un seul
 * genre ; les pastilles et la note se lisent au pied, comme ce qu'il reste
 * d'une lecture en cours (`started` : la légende le dit après son tiret).
 */
export function flapLine(subtitle: string | undefined, started: boolean, meta: readonly MetaItem[]): string {
  const caption = (started ? subtitle?.split(DASH)[0] : subtitle) ?? "";
  const words = meta.filter((item): item is string => typeof item === "string").map((item) => item.split(", ")[0]);
  const known = words.length > 0 && caption.startsWith(words[0]) ? words.slice(1) : words;
  return [caption, ...known.filter((word) => word !== caption)].filter(Boolean).join(DOT);
}

/** La phrase de focus dit ce que fait OK (« OK : demander ») : elle va au pied, pas en raison. */
export function isActionHint(note: string | undefined): boolean {
  return note?.startsWith("OK") ?? false;
}

/** Ce qui ne se garde pas avant « … ». */
const LOOSE_END = /[\s,;:.!?…–—-]+$/;

/** Un titre qui ne tient pas, même au plus petit corps : coupé après un mot, suivi de « … » — jamais dedans. */
export function cutTitle(title: string, max: number, width: number, lines: number): string {
  if (!fitTitleLines(title, max, width, lines).broken) return title;
  const words = title.trim().split(/\s+/);
  while (words.length > 1) {
    words.pop();
    const cut = `${words.join(" ").replace(LOOSE_END, "")}…`;
    if (!fitTitleLines(cut, max, width, lines).broken) return cut;
  }
  return title;
}

/** Des phrases entières, si elles remplissent au moins cette part de la place. */
const WHOLE_SHARE = 0.75;

/**
 * Le résumé dans `lines` lignes, d'après les longueurs de ses lignes posées :
 * entier s'il tient ; sinon ses phrases entières, quand elles remplissent la
 * place ; sinon coupé APRÈS un mot, suivi de « … » — jamais dedans.
 */
export function cutSynopsis(synopsis: string, lineLengths: readonly number[], lines: number): string {
  if (lines <= 0) return "";
  if (lineLengths.length <= lines) return synopsis;
  const room = lineLengths.slice(0, lines).reduce((sum, length) => sum + length, 0);
  const whole = synopsisSentenceEnds(synopsis).filter((end) => end <= room).at(-1) ?? 0;
  if (whole >= room * WHOLE_SHARE) return synopsis.slice(0, whole);
  // Deux signes de marge : la place du « … ».
  const cut = synopsis.lastIndexOf(" ", room - 2);
  return cut > 0 ? `${synopsis.slice(0, cut).replace(LOOSE_END, "")}…` : "";
}
