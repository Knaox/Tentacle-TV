import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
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
  const round = { borderRadius: radius };
  return (
    <View>
      <View style={[styles.body, round]}>
        {/* L'arrondi posé AUSSI sur le dégradé : Android ne rogne pas un
            LinearGradient enfant d'un parent arrondi sans fond — la pilule
            sortait à angles droits (constaté à l'émulateur). */}
        <PlayGradient style={round} />
        {children}
      </View>
      <FocusFrame progress={progress} radius={radius} />
    </View>
  );
});

const styles = StyleSheet.create({
  body: { overflow: "hidden" },
});
