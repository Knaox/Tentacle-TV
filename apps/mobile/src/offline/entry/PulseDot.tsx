import { processColor, StyleSheet, View } from "react-native";
import { useAppInFront } from "@/core/appInFront";
import { usePowerSaver } from "@/core/powerSaver";
import { useTheme } from "@/theme";
import { isReducedMotion } from "@/theme/motion";
import { LoopDot } from "../../../modules/calm-loops";

interface Props {
  size?: number;
  color?: string;
  /** Position absolue dans le coin du parent (l'anneau ou l'icône). */
  corner?: boolean;
}

/**
 * Le point lumineux qui pulse pendant un transfert (fixe en mouvement réduit, en économie d'énergie, et app derrière : personne ne le voit). Le système
 * l'anime (`calm-loops`) : il est sur toutes les pages, aussi longtemps qu'un film arrive.
 */
export function PulseDot({ size = 8, color, corner = true }: Props) {
  const { colors } = useTheme();
  const front = useAppInFront();
  const saving = usePowerSaver();
  const tint = color ?? colors.brand.accent;
  const place = [{ width: size, height: size }, corner && styles.corner];
  return LoopDot
    ? <LoopDot tint={processColor(tint)} beating={front && !saving && !isReducedMotion()} style={place} />
    : <View pointerEvents="none" style={[place, { borderRadius: size / 2, backgroundColor: tint }]} />;
}

const styles = StyleSheet.create({
  corner: { position: "absolute", top: -1, right: -1 },
});
