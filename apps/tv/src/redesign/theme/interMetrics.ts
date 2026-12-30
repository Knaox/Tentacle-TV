/**
 * La largeur d'un texte en Figtree, calculée sans le rendre — pour décider AVANT
 * le dessin ce qui tient dans une place étroite (les badges de qualité d'une
 * affiche, à côté de sa note).
 *
 * Chasses d'avance relevées dans les tables `hmtx` des polices embarquées
 * (`Figtree-W650`, `Figtree-W700`), en cadratins. Sans le crénage : la somme
 * est une borne HAUTE — ce qui est dit tenir tient. Seulement les caractères
 * des pastilles (chiffres, capitales, « . », « + », « · », espace) ; un autre
 * compte pour la plus large des capitales courantes.
 */

/** Les graisses de `fonts.bold` (650) et `fonts.extrabold` (700). */
type Weight = "bold" | "extrabold";

const BOLD: Readonly<Record<string, number>> = {
  "0": 0.647, "1": 0.42, "2": 0.575, "3": 0.553, "4": 0.631, "5": 0.58, "6": 0.577, "7": 0.552, "8": 0.612, "9": 0.577,
  A: 0.707, B: 0.612, C: 0.724, D: 0.697, E: 0.589, F: 0.552, G: 0.746, H: 0.75, I: 0.285, J: 0.545, K: 0.655, L: 0.534, M: 0.855,
  N: 0.773, O: 0.785, P: 0.598, Q: 0.787, R: 0.641, S: 0.608, T: 0.578, U: 0.704, V: 0.717, W: 0.98, X: 0.666, Y: 0.638, Z: 0.634,
  " ": 0.24, "+": 0.63, "·": 0.259, ".": 0.24,
};

const EXTRABOLD: Readonly<Record<string, number>> = {
  "0": 0.648, "1": 0.422, "2": 0.579, "3": 0.556, "4": 0.633, "5": 0.581, "6": 0.58, "7": 0.556, "8": 0.612, "9": 0.58,
  A: 0.714, B: 0.612, C: 0.725, D: 0.7, E: 0.589, F: 0.554, G: 0.743, H: 0.75, I: 0.289, J: 0.552, K: 0.666, L: 0.537, M: 0.857,
  N: 0.773, O: 0.787, P: 0.603, Q: 0.789, R: 0.645, S: 0.607, T: 0.584, U: 0.704, V: 0.722, W: 0.985, X: 0.679, Y: 0.647, Z: 0.632,
  " ": 0.238, "+": 0.632, "·": 0.26, ".": 0.248,
};

/** Un caractère hors de la table : la chasse d'une capitale large (« O »). */
const FALLBACK = 0.8;

/** La largeur de `text` en points, à `size`, avec l'interlettrage `letterSpacing`
 *  (ajouté après chaque caractère, comme le fait iOS). */
export function interTextWidth(text: string, size: number, weight: Weight, letterSpacing = 0): number {
  const table = weight === "bold" ? BOLD : EXTRABOLD;
  let em = 0;
  let count = 0;
  for (const char of text) {
    em += table[char] ?? BOLD[char] ?? FALLBACK;
    count += 1;
  }
  return em * size + letterSpacing * count;
}
