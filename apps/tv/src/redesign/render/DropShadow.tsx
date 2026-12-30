import type { StyleProp, ViewStyle } from "react-native";

/**
 * AUCUNE OMBRE dans l'interface (« Mue TV ») : le focus est blanc, les
 * surfaces se distinguent par leur clarté. Ce composant dessinait, sur
 * Android, l'ombre que `shadow*` pose sur Apple TV ; il ne rend plus rien, et
 * une vue qui l'appelle encore peut le retirer avec ses styles d'ombre.
 */
export interface DropShadowProps {
  of: StyleProp<ViewStyle>;
  coverage?: number;
}

export function DropShadow(_: DropShadowProps): null {
  return null;
}
