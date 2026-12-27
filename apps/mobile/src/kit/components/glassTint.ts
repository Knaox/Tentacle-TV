import { useStrongContrast } from "../theme/contrast";
import { useSkin, type SkinMode, type TextRole } from "../theme";
import { GLASS_TINT, SOLID_COVER, type GlassWeight } from "./measures";

const WHISPER = 0.45;

/** La teinte posée sur le verre : son rôle, et combien on en met (`GLASS_TINT`). En sombre, un soupçon suffit au verre d'Apple. */
export function useGlassTint(weight: GlassWeight): { role: "glass" | "glassBar" | "glassSolid"; opacity: number } {
  const { mode } = useSkin();
  const strong = useStrongContrast();
  if (mode === "dark") return { role: weight === "control" ? "glass" : "glassBar", opacity: WHISPER };
  return { role: "glassSolid", opacity: strong ? 1 : GLASS_TINT[weight] / SOLID_COVER };
}

/**
 * Les encres d'un verre. En clair, ni l'encre pâle ni la couleur d'accent n'y portent un MOT : il leur faudrait une plaque.
 * `quiet` : une indication, une croix. `lit` : le mot de ce qui est allumé (son icône garde la couleur).
 */
const INKS: Record<SkinMode, { quiet: TextRole; lit: TextRole }> = {
  dark: { quiet: "ink3", lit: "key" },
  light: { quiet: "ink2", lit: "ink" },
};
export const glassInks = (mode: SkinMode) => INKS[mode];
