import { useStrongContrast } from "../theme/contrast";
import { useSkin, type SkinMode, type TextRole } from "../theme";
import { GLASS_DOUBT, GLASS_RULE, GLASS_TALL, SOLID_COVER, type GlassWeight } from "./measures";

const WHISPER = 0.45;
/** La règle, pour le module : trois canaux de teinte, la clarté voulue, le soupçon, et ce que `glassSolid` couvre déjà. */
export const FILM_RULE = [...GLASS_RULE.tint, GLASS_RULE.least, GLASS_RULE.floor, SOLID_COVER];

/** La teinte d'un verre qui ne s'adapte pas : son rôle, et combien on en met. En sombre, un soupçon suffit au verre d'Apple. */
export function useGlassTint(weight: GlassWeight): { role: "glass" | "glassBar" | "glassSolid"; opacity: number } {
  const { mode } = useSkin();
  const strong = useStrongContrast();
  if (mode === "dark") return { role: weight === "control" ? "glass" : "glassBar", opacity: WHISPER };
  return { role: "glassSolid", opacity: strong ? 1 : (weight === "tall" ? GLASS_TALL : GLASS_DOUBT) / SOLID_COVER };
}

/**
 * Les encres d'un verre. En clair, tout MOT y est à l'encre pleine : l'encre seconde ou la couleur d'accent demanderaient
 * une teinte bien plus épaisse. `word` : un mot au repos. `quiet` : une indication, une croix. `lit` : ce qui est allumé,
 * mot et icône ; sa pastille et son icône pleine le disent.
 */
const INKS: Record<SkinMode, { word: TextRole; quiet: TextRole; lit: "key" | "ink" }> = {
  dark: { word: "ink2", quiet: "ink3", lit: "key" },
  light: { word: "ink", quiet: "ink", lit: "ink" },
};
export const glassInks = (mode: SkinMode) => INKS[mode];
