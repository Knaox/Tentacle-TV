import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { BrandGradient } from "../brand/BrandGradient";
import { alpha, FOCUS_INK } from "../skin/skin";
import { white } from "../theme/tokens";

/**
 * Le pourcentage lu : fin, au dégradé violet → rose — la seule autre place du
 * dégradé avec la lecture. `value` de 0 à 1. `onWhite` : posé sur l'aplat du
 * focus (une ligne focalisée), la piste devient sombre.
 */
export interface ProgressBarProps {
  value: number;
  height?: number;
  onWhite?: boolean;
  style?: StyleProp<ViewStyle>;
}

export const ProgressBar = memo(function ProgressBar({ value, height = 6, onWhite = false, style }: ProgressBarProps) {
  const round = { height, borderRadius: height / 2 };
  const part = Math.min(1, Math.max(0, Number.isFinite(value) ? value : 0));
  return (
    <View style={[round, { backgroundColor: onWhite ? alpha(FOCUS_INK, 0.18) : white(0.26) }, style]}>
      {part > 0 ? (
        <View style={{ height, width: `${part * 100}%`, minWidth: height }}>
          <BrandGradient style={[styles.fill, round]} />
        </View>
      ) : null}
    </View>
  );
});

// Le dégradé s'arrondit LUI-MÊME : une piste et une part qui rognaient leur contenu demandaient deux surfaces au rendu par
// barre, à chaque image. Au moins aussi large que haut, un début de lecture est un point.
const styles = StyleSheet.create({ fill: { overflow: "hidden" } });
