import type { TextStyle } from "react-native";

import type { TitleCut } from "./titleFit";

/** Les familles, nommées comme leur fichier (`assets/fonts/`, embarqués : `theme/fonts.ts`). La graisse est dans la famille. */
export const FAMILY = {
  regular: "Figtree-W400",
  medium: "Figtree-W500",
  semibold: "Figtree-W600",
  strong: "Figtree-W650",
  bold: "Figtree-W700",
} as const;

export const TITLE_FAMILY: Record<TitleCut, string> = {
  text: "BricolageCondensedText-W700",
  mid: "BricolageCondensedMid-W800",
  large: "BricolageCondensed-W800",
};

/**
 * L'échelle du texte : `[corps, interligne, famille]`. Rien sous 12,5 points. Le nom dit l'usage, pas la taille.
 */
const SCALE = {
  /** Un texte qu'on lit : synopsis, explication. */
  body: [16, 23, FAMILY.regular],
  /** Le même, un peu plus grand : le synopsis d'une fiche. */
  lead: [16.5, 24, FAMILY.regular],
  /** Le titre d'une ligne, d'un panneau. */
  row: [16, 21, FAMILY.semibold],
  /** Un nom, une valeur appuyée. */
  strong: [16, 21, FAMILY.strong],
  /** Les précisions d'une fiche : année, durée, genre. */
  meta: [15, 21, FAMILY.regular],
  metaStrong: [15, 21, FAMILY.strong],
  /** Un bouton, et ses deux petites tailles. */
  button: [16, 20, FAMILY.strong],
  buttonBig: [17, 21, FAMILY.strong],
  buttonSmall: [14, 18, FAMILY.strong],
  /** Une puce, un segment, le libellé d'un champ. */
  chip: [14, 18, FAMILY.semibold],
  /** Le nom sous une carte, et la ligne qui le suit. */
  card: [14.5, 18, FAMILY.semibold],
  cardNote: [13, 17, FAMILY.regular],
  /** Une précision. */
  note: [14, 19, FAMILY.regular],
  /** Le titre discret d'un groupe de lignes. */
  caption: [14, 18, FAMILY.strong],
  /** Une étiquette, une note sur une affiche. */
  tag: [12.5, 16, FAMILY.strong],
  /** Ce qu'on tape dans un champ. */
  field: [17, 22, FAMILY.regular],
} as const satisfies Record<string, readonly [number, number, string]>;

export type TextKind = keyof typeof SCALE;

const style = ([fontSize, lineHeight, fontFamily]: readonly [number, number, string]): TextStyle => ({
  fontSize, lineHeight, fontFamily,
  // Android : sans lui, l'interligne garde l'espace de la police et décale tout d'un cheveu.
  includeFontPadding: false,
});

export const TYPE = Object.fromEntries(Object.entries(SCALE).map(([kind, spec]) => [kind, style(spec)])) as Record<TextKind, TextStyle>;
