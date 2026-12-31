import { memo, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { OPEN_CARD_PAST_OPACITY } from "@tentacle-tv/tv-core";
import { GONE_AT, WHOLE_AT } from "./underRail";

/** Ce qu'une cellule posée dit d'elle (`onLayout`). */
export interface PlaceEvent {
  nativeEvent: { layout: { x: number; width: number } };
}

/**
 * Une vignette (une affiche, une pastille) d'une rangée qui défile : passée sous
 * la barre repliée, elle s'EFFACE, comme les cartes passées d'une rangée qui
 * s'ouvre — les pictogrammes de la barre n'ont pas de fond, ils ne se liraient
 * plus sur elle. L'artefact ne montre pas ce cas (ses rangées tiennent à
 * l'écran).
 *
 * Son opacité, jamais un voile posé dessus : tvOS ne propose plus au focus ce
 * qu'une vue recouvre, et GAUCHE doit la trouver. Jamais à zéro non plus. Et
 * aucune surface à part : rien ne s'y recouvre.
 *
 * `left` : son bord gauche dans la rangée ; `scrollX` : où en est la rangée.
 */
export const PassingCell = memo(function PassingCell({ scrollX, left, style, onLayout, children }: {
  scrollX: SharedValue<number>;
  left: number | SharedValue<number>;
  style?: StyleProp<ViewStyle>;
  onLayout?: (event: PlaceEvent) => void;
  children: ReactNode;
}) {
  const fade = useAnimatedStyle(() => {
    const at = (typeof left === "number" ? left : left.value) - scrollX.value;
    return { opacity: interpolate(at, [GONE_AT, WHOLE_AT], [OPEN_CARD_PAST_OPACITY, 1], Extrapolation.CLAMP) };
  }, [left]);
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} onLayout={onLayout} style={[style, fade]}>
      {children}
    </Animated.View>
  );
});
