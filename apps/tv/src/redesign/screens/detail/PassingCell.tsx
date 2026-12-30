import { memo, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { OPEN_CARD_PAST_OPACITY } from "@tentacle-tv/tv-core";

/** Ce qu'une cellule posée dit d'elle (`onLayout`). */
export interface PlaceEvent {
  nativeEvent: { layout: { x: number; width: number } };
}

/** Le bord droit de la cellule à l'écran : disparue sous la barre, entière au-delà. */
const GONE_AT = 136;
const WHOLE_AT = 230;

/**
 * Une vignette (ou une pastille) d'une rangée qui défile : passée sous la barre
 * repliée, elle s'EFFACE, comme les cartes passées d'une rangée qui s'ouvre — les
 * pictogrammes de la barre n'ont pas de fond, ils ne se liraient plus sur elle.
 * L'artefact ne montre pas ce cas (ses rangées tiennent à l'écran).
 *
 * Son opacité, jamais un voile posé dessus : tvOS ne propose plus au focus ce
 * qu'une vue recouvre, et GAUCHE doit la trouver. Jamais à zéro non plus.
 *
 * `edge` : son bord droit dans la rangée ; `scrollX` : où en est la rangée.
 */
export const PassingCell = memo(function PassingCell({ scrollX, edge, style, onLayout, children }: {
  scrollX: SharedValue<number>;
  edge: number | SharedValue<number>;
  style?: StyleProp<ViewStyle>;
  onLayout?: (event: PlaceEvent) => void;
  children: ReactNode;
}) {
  const fade = useAnimatedStyle(() => {
    const right = (typeof edge === "number" ? edge : edge.value) - scrollX.value;
    return { opacity: interpolate(right, [GONE_AT, WHOLE_AT], [OPEN_CARD_PAST_OPACITY, 1], Extrapolation.CLAMP) };
  }, [edge]);
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} onLayout={onLayout} style={[style, fade]}>
      {children}
    </Animated.View>
  );
});
