import { memo, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { RENDER } from "../render/renderProfile";
import { pageDepth } from "./pageDepth";
import { useMotion } from "./useMotion";

/**
 * LE CORPS d'une page (`.body` de l'artefact) : tout ce qu'elle dessine, SAUF la
 * barre. Sur Apple TV, il bouge d'un bloc :
 *
 * - `pushed` : la barre s'ouvre (`nav.expanded`), elle le pousse de 84 points ;
 * - un volet se pose par-dessus (`SidePanel`) : il recule, un peu plus petit et
 *   vers la gauche, puis revient au départ du volet. Rien à lui dire.
 *
 * Une seule transformation d'une vue qui ne rogne rien : aucune surface hors
 * écran, rien au repos. Android TV : rien ne bouge.
 *
 *   <PageBody pushed={nav.expanded}>{…la page…}</PageBody>
 *   <NavRail {...nav} />
 */
const PUSH = 84;
const DEEP = { scale: 0.93, shift: -64 } as const;

export const PageBody = memo(function PageBody({ pushed = false, style, children }: { pushed?: boolean; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const push = useMotion(pushed && RENDER.travel, "travel");
  const move = useAnimatedStyle(() => ({
    transform: [
      { translateX: PUSH * push.value + DEEP.shift * pageDepth.value },
      { scale: 1 - (1 - DEEP.scale) * pageDepth.value },
    ],
  }));
  return (
    <Animated.View pointerEvents="box-none" style={[StyleSheet.absoluteFill, style, RENDER.travel ? move : null]}>
      {children}
    </Animated.View>
  );
});
