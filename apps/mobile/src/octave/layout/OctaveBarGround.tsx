/**
 * Le fond d'une barre du haut d'Octave, une fois que la page passe dessous. En clair, la couleur de la page elle-même : le
 * flou y devenait un verre gris, surtout sur Android (26/12). En sombre, le verre de Tentacle.
 */
import { StyleSheet, View } from "react-native";
import { GlassBackdrop } from "@/components/ui";
import { withAlpha } from "@/theme";
import { useOctaveColors } from "../theme/octaveColors";

export function OctaveBarGround() {
  const { isDark, ink } = useOctaveColors();
  if (isDark) return <GlassBackdrop />;
  return <View style={[StyleSheet.absoluteFill, { backgroundColor: withAlpha(ink, 0.96, ink) }]} />;
}
