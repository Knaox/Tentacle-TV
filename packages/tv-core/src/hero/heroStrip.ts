import type { CardSize } from "../cards/cardSize";
import { HERO_PRIMARY_KEY } from "../focus/homeEntry";
import type { Direction } from "../remote/intents";
import { HERO_MAX_ITEMS } from "./heroShown";

/**
 * La SCÈNE de l'Accueil et de « Pour vous » se commande par sa BANDE (« Mue
 * TV », décision de Damien du 30/12) : cinq vignettes à l'écran (taille Normale), chacune une
 * cible, comme les cartes d'une rangée. Elle remplace la bannière à une cible
 * qui tournait, et la rangée « Reprendre » que cette bannière doublait.
 *
 * Les reprises vont au-delà de cinq : DROITE depuis la cinquième fait avancer la
 * bande d'une vignette, comme une rangée (`heroStripFirst`). Celles qui n'y sont
 * pas entières ne se voient pas du tout (`heroStripInView`) : au repos, la bande
 * est la même qu'avec cinq titres.
 *
 * - DROITE, GAUCHE : la vignette d'à côté ; rien au bout, et le rail depuis la
 *   première — comme depuis la première carte d'une rangée ;
 * - BAS : les rangées ; HAUT : rien, la scène est en haut de la page ;
 * - HAUT depuis les rangées : la vignette que la scène montre, jamais celle
 *   d'en face (`heroStripEntry`) ;
 * - OK : la reprise se LIT, une suggestion ouvre sa fiche (`cards/cardPress`) ;
 *   OK maintenu : le grand panneau (`cards/cardHold`).
 *
 * La scène montre la vignette visée : son image, son texte, sa couleur. Elle
 * attend `HERO_SCENE_DELAY_MS` : une flèche tenue traverse la bande sans rien
 * redessiner. Le focus parti aux rangées, elle garde son titre.
 *
 * Module pur : l'intégration tient le minuteur et pose les liaisons natives.
 */

/** Ce qu'une vignette garde le focus avant que la scène ne la montre. */
export const HERO_SCENE_DELAY_MS = 90;

const STRIP_KEY = /^hero:(primary|\d+)$/;

/** La clé d'une vignette. La première porte la clé d'entrée des deux pages (`homeEntryKey`, `forYouEntryKey`). */
export function heroStripKey(index: number): string {
  return index <= 0 ? HERO_PRIMARY_KEY : `hero:${index}`;
}

/** La vignette que désigne une clé de focus ; `null` : la clé est ailleurs dans la page. */
export function heroStripIndexOf(focusKey: string | null): number | null {
  const found = focusKey ? STRIP_KEY.exec(focusKey) : null;
  if (!found) return null;
  return focusKey === HERO_PRIMARY_KEY ? 0 : Number(found[1]);
}

/** La vignette montrée, ramenée dans la bande : une liste raccourcie ne laisse jamais une scène vide. */
export function heroStripShown(index: number, count: number): number {
  return Math.max(0, Math.min(index, count - 1));
}

/**
 * Ce que la bande montre d'un coup, à la taille réglée (« Taille des cartes ») :
 * toujours toute la largeur du contenu, donc MOINS de vignettes quand elles sont plus
 * grandes. Normale : les cinq de l'artefact.
 */
export const HERO_STRIP_VISIBLE: Readonly<Record<CardSize, number>> = { small: 6, normal: 5, large: 4 };

/** La largeur d'une vignette : `width`, le contenu, en `visible` parts égales, à `gap` l'une de l'autre. */
export function heroStripTileWidth(width: number, gap: number, visible: number): number {
  return Math.floor((width - (visible - 1) * gap) / visible);
}

/**
 * La première vignette à l'écran une fois le focus à `index` : la bande bouge le
 * MOINS possible pour le montrer. C'est la règle des rangées (`focus/burstFollow`,
 * `rowRevealOffset`), qui joue le défilement : celle-ci dit ce qu'elle montre.
 */
export function heroStripFirst(first: number, index: number, count: number, visible: number): number {
  const last = Math.max(0, count - visible);
  const wanted = Math.max(index - visible + 1, Math.min(first, index));
  return Math.max(0, Math.min(wanted, last));
}

/** La vignette `index` est-elle à l'écran, entière ? */
export function heroStripInView(first: number, index: number, visible: number): boolean {
  return index >= first && index < first + visible;
}

/**
 * Les titres dont la scène prépare l'image et la fiche : ceux autour de la
 * vignette visée, jamais toute la bande : cinq, quelle que soit leur taille. De
 * `start` compris à `end` exclu.
 */
export function heroArtWindow(index: number, count: number): { start: number; end: number } {
  const start = Math.max(0, Math.min(index - Math.floor(HERO_MAX_ITEMS / 2), count - HERO_MAX_ITEMS));
  return { start, end: Math.min(count, start + HERO_MAX_ITEMS) };
}

/** Où HAUT entre dans la bande : la vignette montrée ; `null` : aucune bande. */
export function heroStripEntry(shown: number, count: number): string | null {
  return count > 0 ? heroStripKey(heroStripShown(shown, count)) : null;
}

export type HeroStripMove = { kind: "tile"; index: number } | { kind: "rail" } | { kind: "rows" } | { kind: "stay" };

/** Où mène chaque flèche depuis la vignette `index`. */
export function heroStripMove(direction: Direction, index: number, count: number): HeroStripMove {
  if (direction === "bas") return { kind: "rows" };
  if (direction === "haut") return { kind: "stay" };
  if (direction === "droite") return index < count - 1 ? { kind: "tile", index: index + 1 } : { kind: "stay" };
  return index > 0 ? { kind: "tile", index: index - 1 } : { kind: "rail" };
}
