import { useStrongContrast } from "../theme/contrast";
import { useSkin } from "../theme";
import { GLASS_DOUBT, GLASS_MENU, GLASS_RULE, GLASS_SHEET, GLASS_TALL, SOLID_COVER, type GlassWeight } from "./measures";

const WHISPER = 0.45;
/** La règle, pour le module : trois canaux de teinte, la clarté voulue, le soupçon, et ce que `glassSolid` couvre déjà. */
export const FILM_RULE = [...GLASS_RULE.tint, GLASS_RULE.least, GLASS_RULE.floor, SOLID_COVER];

/** La teinte d'un verre qui ne s'adapte pas : son rôle, et combien on en met. En sombre, un soupçon suffit au verre d'Apple. */
export function useGlassTint(weight: GlassWeight): { role: "glass" | "glassBar" | "glassSolid"; opacity: number } {
  const { mode } = useSkin();
  const strong = useStrongContrast();
  if (weight === "sheet" || weight === "menu") return { role: "glassSolid", opacity: strong ? 1 : (weight === "menu" ? GLASS_MENU : GLASS_SHEET)[mode] / SOLID_COVER };
  if (mode === "dark") return { role: weight === "control" ? "glass" : "glassBar", opacity: WHISPER };
  return { role: "glassSolid", opacity: strong ? 1 : (weight === "tall" ? GLASS_TALL : GLASS_DOUBT) / SOLID_COVER };
}
