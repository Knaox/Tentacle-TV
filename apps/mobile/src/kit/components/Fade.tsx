import { useEffect, type ReactNode } from "react";
import { type StyleProp, type ViewStyle } from "react-native";
import Animated, { Easing, ReduceMotion, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";

import { OFF } from "./measures";

/** Allumé ↔ éteint : un fondu ne déplace rien, il reste en mouvement réduit. */
const TURN = { duration: 220, easing: Easing.bezier(0.23, 1, 0.32, 1), reduceMotion: ReduceMotion.Never };

interface FadeProps {
  /** Absent : la pièce ne s'éteint jamais ici, rien n'est ajouté autour d'elle. */
  disabled?: boolean;
  /** Son opacité, allumée puis éteinte. */
  lit?: number;
  off?: number;
  style?: StyleProp<ViewStyle>;
  children: ReactNode;
}

/**
 * ÉTEINT, morceau par morceau. Pâlir une pièce entière pâlit son texte AVEC son fond : en clair, un libellé blanc sur un
 * dégradé pâle ne se lit plus (1,8:1). C'est donc le fond qui s'efface, et le texte qui garde de quoi se lire (`OFF`).
 */
export function Fade({ disabled, ...rest }: FadeProps) {
  return disabled === undefined ? <>{rest.children}</> : <Fading disabled={disabled} {...rest} />;
}

function Fading({ disabled, lit = 1, off = OFF.text, style, children }: FadeProps) {
  const to = disabled ? off : lit;
  const opacity = useSharedValue(to);
  useEffect(() => { opacity.value = withTiming(to, TURN); }, [opacity, to]);
  const fading = useAnimatedStyle(() => ({ opacity: opacity.value }));
  return <Animated.View style={[style, fading]}>{children}</Animated.View>;
}
