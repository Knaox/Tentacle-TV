import { memo, type ReactNode } from "react";
import type { StyleProp, ViewStyle } from "react-native";
import Animated, { Extrapolation, interpolate, useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { OPEN_CARD_PAST_OPACITY } from "@tentacle-tv/tv-core";

/** Ce qu'une cellule posée dit d'elle (`onLayout`). */
export interface PlaceEvent {
  nativeEvent: { layout: { x: number; width: number } };
}

/**
 * Le bord GAUCHE de la cellule à l'écran : entière à sa colonne, disparue une
 * fois sous les pictogrammes de la barre (de 67 à 101). Le bord droit ne disait
 * rien d'une vignette large restée à cheval — quatrième d'une rangée visée, la
 * première s'arrête à 96 —, et les pictogrammes se lisaient sur elle.
 */
const GONE_AT = 80;
const WHOLE_AT = 150;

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
