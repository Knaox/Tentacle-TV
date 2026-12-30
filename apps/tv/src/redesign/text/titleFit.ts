import { frenchSpaces } from "./frenchSpaces";
import { isMark, titleLetters } from "./titleLetters";
import { TITLE_WIDTHS } from "./titleMetrics.generated";

/**
 * LE TITRE AJUSTÉ : le plus grand corps qui tient dans la largeur sans couper un mot, et ses lignes équilibrées. Tout se
 * calcule de la largeur des lettres de la police (`titleMetrics.generated.ts`) : ni mesure à l'écran, ni second rendu.
 */

/** Le dessin de la condensée change avec le corps (l'axe optique de la police). */
export type TitleCut = "text" | "mid" | "large";

export function cutOf(size: number): TitleCut {
  if (size < 38) return "text";
  return size < 70 ? "mid" : "large";
}

const tables = new Map<TitleCut, Map<string, number>>();

function table(cut: TitleCut): Map<string, number> {
  let found = tables.get(cut);
  if (!found) {
    found = new Map();
    for (const [width, chars] of Object.entries(TITLE_WIDTHS[cut])) {
      for (const char of chars) found.set(char, Number(width) / 1000);
    }
    tables.set(cut, found);
  }
  return found;
}

/** Un emoji : celui d'Apple avance d'un corps et quart. Compté plus étroit, il faisait couper la première ligne du titre. */
const EMOJI = /[\u2600-\u27bf\u2b00-\u2bff]|[\ud83c-\ud83e]/;
/** Pleine largeur en Asie (et un cheveu, selon la police du système). */
const FULL = /[\u1100-\u11ff\u2e80-\ua4cf\uac00-\ud7ff\uf900-\ufaff\uff00-\uff60]/;

/** Une lettre que la police n'a pas : le système la dessine, plus large que la condensée. */
const missing = (char: string) => (EMOJI.test(char) ? 1.3 : FULL.test(char) || char.length > 1 ? 1.04 : 0.66);

/** Ce qui colle un emoji au suivant ou le teinte : rien à l'écran. Compté comme une lettre, il creusait un vide dans la ligne. */
const INVISIBLE = /\u200b|\u200c|\u200d|\u2060|\ufe0e|\ufe0f|\ud83c[\udffb-\udfff]/g;

/** La largeur d'un texte, en corps (1 = la taille des lettres). */
export function textWidth(text: string, cut: TitleCut): number {
  const widths = table(cut);
  let total = 0;
  for (const char of text.replace(INVISIBLE, "")) total += widths.get(char) ?? (isMark(char) ? 0 : missing(char));
  return total;
}

/** Les mots en `count` lignes au plus, la plus longue la plus courte possible. `null` : moins de mots que de lignes. */
function balance(words: string[], count: number, cut: TitleCut): { lines: string[]; widest: number } | null {
  if (count > words.length) return null;
  const join = (from: number, to: number) => words.slice(from, to).join(" ");
  // `best[k][i]` : les `i` premiers mots en `k` lignes.
  let best = words.map((_, i) => ({ widest: textWidth(join(0, i + 1), cut), cuts: [] as number[] }));
  for (let k = 2; k <= count; k++) {
    best = words.map((_, end) => {
      let pick = { widest: Infinity, cuts: [] as number[] };
      for (let start = k - 1; start <= end; start++) {
        const widest = Math.max(best[start - 1].widest, textWidth(join(start, end + 1), cut));
        if (widest < pick.widest) pick = { widest, cuts: [...best[start - 1].cuts, start] };
      }
      return pick;
    });
  }
  const { widest, cuts } = best[words.length - 1];
  const edges = [0, ...cuts, words.length];
  return { lines: edges.slice(1).map((to, i) => join(edges[i], to)), widest };
}

export interface TitleFitOptions {
  /** La largeur offerte, en points. */
  width: number;
  /** Le plus grand corps permis. */
  max: number;
  /** Le plus petit : en dessous, le titre prend une ligne de plus plutôt que de rapetisser. */
  min: number;
  /** Le nombre de lignes voulu. */
  lines: number;
  /** Le nombre de lignes à ne jamais dépasser : au-delà, la dernière se coupe. */
  hardLines?: number;
  /** Le plus petit corps qui se lit : un mot sans fin s'y coupe, plutôt que de devenir un trait. */
  floor?: number;
  /** Le corps d'abord : une ligne de plus dès qu'il faudrait rapetisser (le titre d'une page, à corps fixe dans l'artefact). */
  steady?: boolean;
}

export interface FittedTitle {
  size: number;
  cut: TitleCut;
  lines: string[];
  /** Un mot ne tient pas, même au plus petit corps : le texte se replie comme il peut. */
  broken?: boolean;
}

/** L'arrondi des largeurs et le crénage : un cheveu de marge, pour qu'une ligne calculée ne se replie jamais. */
const SAFE = 0.985;
/** Au-delà, un titre n'est plus un titre : la recherche des coupures reste courte. */
const MAX_WORDS = 24;

export function fitTitle(raw: string, { width, max, min, lines, hardLines = Math.max(lines, 4), floor = min * 0.45, steady = false }: TitleFitOptions): FittedTitle {
  const text = frenchSpaces(titleLetters(raw).trim().replace(/[ \t\n]+/g, " "));
  const words = text.split(" ").slice(0, MAX_WORDS);
  const room = width * SAFE;
  // Le dessin dépend du corps, et le corps du dessin : un second tour suffit à les accorder.
  const at = (count: number, cut: TitleCut): FittedTitle | null => {
    const laid = balance(words, count, cut);
    if (!laid) return null;
    const size = Math.min(max, laid.widest > 0 ? room / laid.widest : max);
    const own = cutOf(size);
    if (own === cut) return { size: Math.floor(size), cut, lines: laid.lines };
    const again = balance(words, count, own)!;
    const settled = Math.min(max, again.widest > 0 ? room / again.widest : max);
    return { size: Math.floor(settled), cut: own, lines: again.lines };
  };
  let best: FittedTitle | null = null;
  // À taille égale, le moins de lignes ; une ligne de plus doit gagner au moins un vingtième, sauf pour un corps à tenir.
  const gain = steady ? 1 : 1.05;
  for (let count = 1; count <= hardLines; count++) {
    // Une ligne de plus que voulu : seulement si le titre serait trop petit sans elle.
    if (count > lines && best && best.size >= min) break;
    const next = at(count, cutOf(max));
    if (next && (!best || next.size > best.size * gain)) best = next;
  }
  if (!best || best.size < floor) return { size: Math.ceil(floor), cut: cutOf(floor), lines: [text], broken: true };
  return best;
}
