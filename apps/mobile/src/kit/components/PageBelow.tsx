import { memo, useCallback, useLayoutEffect, type ReactNode } from "react";
import { StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { NO_SCENE, useKitSize, usePageEdge, useSkin } from "../theme";
import { SkinFade } from "./SkinGradient";

/**
 * LA PAGE QUI SUIT UNE SCÈNE. En clair, c'est une NAPPE : une feuille claire aux coins ronds, posée sous l'image, qui se
 * termine là où commence la page. Un bord net et une forme, jamais un fondu : du sombre au clair, tout dégradé passe par
 * des tons sales, et un titre posé dedans ne se lit plus. Son haut garde un peu du ton du film et s'éclaircit en
 * descendant : l'œil passe du sombre au clair en deux temps.
 *
 * En sombre, la page a déjà la couleur du bas de l'image : la nappe s'y confond et rien ne se déplace. Elle reste montée
 * pour passer en fondu avec le reste quand le système change de mode : née claire à ce moment-là, elle faisait un éclair.
 *
 * À poser dans la page qui défile, juste après la scène : sa place dit à l'heure du téléphone quand changer d'encre.
 */
export const PageBelow = memo(function PageBelow({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  const { mode } = useSkin();
  const light = mode === "light";
  return (
    <View onLayout={usePageStart()} style={[light && st.room, style]}>
      <Cloth />
      {children}
    </View>
  );
});

/** Écrit où commence la page (`usePageEdge`) : à donner à `onLayout` du bloc qui suit la scène. */
export function usePageStart() {
  const edge = usePageEdge();
  // Avant la mise en page de ce qui la remplace, sinon la suivante perdrait sa place.
  useLayoutEffect(() => () => { edge.value = NO_SCENE; }, [edge]);
  return useCallback((event: LayoutChangeEvent) => { edge.value = event.nativeEvent.layout.y; }, [edge]);
}

function Cloth() {
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const round = pad ? st.roundPad : st.round;
  return (
    <View pointerEvents="none" style={st.cloth}>
      {/* Derrière les coins, le bas de la scène continue. */}
      <Animated.View style={[st.behind, { height: round.borderTopLeftRadius }, styles.fill.stage]} />
      <Animated.View style={[st.sheet, round, styles.fill.bg]}>
        <SkinFade role="lip" at={LIP_AT} alphas={LIP} style={StyleSheet.absoluteFill} />
      </Animated.View>
    </View>
  );
}

/** Le ton du film au bord de la nappe, puis la page. Il s'éteint vite d'abord, lentement ensuite : aucune fin visible. */
const LIP_AT = [0, 0.22, 0.48, 0.74, 1] as const;
const LIP = [0.72, 0.45, 0.2, 0.06, 0] as const;
/** Au-delà, la page a la couleur de l'écran : plus rien à peindre. */
const LIP_HEIGHT = 280;

const st = StyleSheet.create({
  // Ce qui suit garde ses marges ; la nappe y ajoute de quoi dégager ses coins.
  room: { paddingTop: 10 },
  cloth: { position: "absolute", left: 0, right: 0, top: 0, height: LIP_HEIGHT },
  behind: { position: "absolute", left: 0, right: 0, top: 0 },
  sheet: { flex: 1, overflow: "hidden", borderCurve: "continuous" },
  round: { borderTopLeftRadius: 32, borderTopRightRadius: 32 },
  roundPad: { borderTopLeftRadius: 44, borderTopRightRadius: 44 },
});
