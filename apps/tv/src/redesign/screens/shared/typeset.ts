import type { TextStyle } from "react-native";

/**
 * Une ligne de Figtree à la hauteur où la maquette la pose. iOS centre le texte
 * dans son interligne en arrondissant vers le bas : il tombait un point trop
 * bas. La boîte garde sa place, le texte remonte.
 */
export function raised<T extends TextStyle>(style: T, by = 1): T {
  const top = typeof style.marginTop === "number" ? style.marginTop : 0;
  const bottom = typeof style.marginBottom === "number" ? style.marginBottom : 0;
  return { ...style, marginTop: top - by, marginBottom: bottom + by };
}
