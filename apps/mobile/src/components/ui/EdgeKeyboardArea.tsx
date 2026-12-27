import type { ReactNode } from "react";
import { Platform, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedKeyboard, useAnimatedStyle } from "react-native-reanimated";
import { KeyboardAvoidingArea } from "./KeyboardAvoidingArea";

interface EdgeKeyboardAreaProps {
  children: ReactNode;
  /** Sans marge basse : la zone y pose celle du clavier. */
  style?: StyleProp<ViewStyle>;
}

/**
 * Une zone qui descend jusqu'au BORD BAS de l'écran, et se replie au-dessus du clavier.
 *
 * Android : React Native n'annonce le clavier qu'une fois, quand il paraît, et juste après une rotation il donne encore sa hauteur
 * d'avant — le champ restait à demi dessous, ou flottait au-dessus en cachant la conversation. La hauteur vraie se suit donc à
 * la source. iOS dit juste : `KeyboardAvoidingArea`.
 */
export function EdgeKeyboardArea(props: EdgeKeyboardAreaProps) {
  return Platform.OS === "android" ? <TrackedArea {...props} /> : <KeyboardAvoidingArea {...props} />;
}

/** Bord à bord : la hauteur compte depuis le bas de l'écran, barre du système comprise. */
const FROM_THE_EDGE = { isStatusBarTranslucentAndroid: true, isNavigationBarTranslucentAndroid: true };

function TrackedArea({ children, style }: EdgeKeyboardAreaProps) {
  const { height } = useAnimatedKeyboard(FROM_THE_EDGE);
  const above = useAnimatedStyle(() => ({ paddingBottom: height.value }));
  return <Animated.View style={[style, above]}>{children}</Animated.View>;
}
