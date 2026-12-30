import { memo, type ReactNode } from "react";
import { View } from "react-native";
import type { SharedValue } from "react-native-reanimated";
import { FocusFrame } from "../focus/FocusFrame";
import { PlayGradient } from "./PlayGradient";

/**
 * La matière de la pilule de LECTURE : le dégradé, texte blanc
 * (`colors.onPlay`). Au focus elle GARDE sa couleur et prend le cadre blanc
 * des images — le blanc dit où l'on est, le dégradé dit « lire ». Une seule
 * recette pour `PillButton` et `CountdownPill` (variante `brand`).
 *
 * `progress` : l'avancement du focus (0 → 1).
 */
export const BrandPill = memo(function BrandPill({ progress, radius, children }: {
  progress: SharedValue<number>;
  radius: number;
  children: ReactNode;
}) {
  return (
    <View>
      {/* L'arrondi est celui du dégradé, jamais une découpe autour de lui : elle coûtait une surface par bouton de
          lecture (et Android ne l'appliquait pas). */}
      <PlayGradient style={{ borderRadius: radius, borderCurve: "circular" }} />
      {children}
      <FocusFrame progress={progress} radius={radius} />
    </View>
  );
});
