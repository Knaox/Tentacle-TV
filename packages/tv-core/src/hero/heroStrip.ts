import { HERO_PRIMARY_KEY } from "../focus/homeEntry";
import type { Direction } from "../remote/intents";

/**
 * La SCÈNE de l'Accueil et de « Pour vous » se commande par sa BANDE (« Mue
 * TV », décision de Damien du 30/12) : cinq vignettes au plus, chacune une
 * cible, comme les cartes d'une rangée. Elle remplace la bannière à une cible
 * qui tournait, et la rangée « Reprendre » que cette bannière doublait.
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
 * La bande change (une lecture finie remonte en tête, un titre s'en va) : la
 * scène et le focus SUIVENT leur titre, à sa nouvelle place. Le titre parti, la
 * place reste, ramenée dans la bande.
 */
export function heroStripFollow(shownId: string | null, index: number, ids: readonly string[]): number {
  const moved = shownId === null ? -1 : ids.indexOf(shownId);
  return moved >= 0 ? moved : heroStripShown(index, ids.length);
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
