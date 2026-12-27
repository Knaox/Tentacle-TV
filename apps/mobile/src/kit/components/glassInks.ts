import type { SkinMode, TextRole } from "../theme";

/**
 * Les encres d'un verre. En clair, tout MOT y est à l'encre pleine : l'encre seconde ou la couleur d'accent demanderaient
 * une teinte bien plus épaisse. `word` : un mot au repos. `quiet` : une indication, une croix. `lit` : le mot de ce qui
 * est allumé ; son icône garde la couleur, sur la pastille (`LIT_PILL`).
 */
const INKS: Record<SkinMode, { word: TextRole; quiet: TextRole; lit: "key" | "ink" }> = {
  dark: { word: "ink2", quiet: "ink3", lit: "key" },
  light: { word: "ink", quiet: "ink", lit: "ink" },
};
export const glassInks = (mode: SkinMode) => INKS[mode];
