/**
 * LES LETTRES QUE LA POLICE DES TITRES N'A PAS (« ō », « š », « ł »). Le système les dessinait dans la sienne : une lettre
 * énorme au milieu d'un mot en condensée. Décomposée, la lettre garde la bonne police, et son accent quand la police le
 * porte ; sinon elle le perd. Un alphabet entier qu'elle n'a pas (japonais, cyrillique) reste au système. PUR.
 */
import { TITLE_WIDTHS } from "./titleMetrics.generated";

/** Ce que la police sait poser au-dessus ou au-dessous d'une lettre : point souscrit, grave, aigu, tilde, trait, tréma, crochet. */
const MARKS = new Set(["\u0323", "\u0300", "\u0301", "\u0303", "\u0304", "\u0308", "\u0309"]);
/** Celles qui ne se décomposent pas. */
const PLAIN: Readonly<Record<string, string>> = { "ł": "l", "Ł": "L", "đ": "d", "Đ": "D", "ħ": "h", "ŧ": "t" };

let known: Set<string> | null = null;
const has = (char: string): boolean => (known ??= new Set(Object.values(TITLE_WIDTHS.text).flatMap((chars) => [...chars]))).has(char);

/** Rien à remplacer : le texte tel quel, sans travail de plus. */
const REACH = /[\u0100-\u024f\u1e00-\u1eff]/;

export function titleLetters(text: string): string {
  if (!REACH.test(text)) return text;
  return [...text.normalize("NFC")].map((char) => {
    if (!REACH.test(char) || has(char)) return char;
    const [base, ...marks] = [...(PLAIN[char] ?? char).normalize("NFD")];
    // Deux accents l'un sur l'autre (« ế ») : la police n'en pose qu'un.
    return has(base) ? base + (marks.find((mark) => MARKS.has(mark)) ?? "") : char;
  }).join("");
}

/** Un accent ne prend pas de place. */
export const isMark = (char: string): boolean => MARKS.has(char);
