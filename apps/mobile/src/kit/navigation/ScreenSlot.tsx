/**
 * Où se pose l'écran natif (`react-native-screens` : l'orientation par écran, la barre d'état). iOS : un conteneur pour
 * toute la pile. Android : un par écran. Là, l'enveloppe native d'un écran prend le doigt même quand son contenu le
 * laisse passer : la page de dessous restait sourde tant que celle du dessus n'était pas partie. La vue autour de son
 * conteneur, elle, sait s'effacer pour le doigt.
 */
import type { ReactElement, ReactNode } from "react";
import { Platform, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { ScreenContainer } from "react-native-screens";

/**
 * Un conteneur par écran : chacun y est « devant » (`activityState` 2). Sans écran devant, un conteneur se croit en
 * transition et met le sien en calque matériel : de la mémoire pour des pages que rien ne montre.
 */
export const ONE_EACH = Platform.OS === "android";

export function ScreenPile({ children }: { children: ReactNode }): ReactElement {
  if (ONE_EACH) return <View style={st.fill}>{children}</View>;
  return <ScreenContainer enabled hasTwoStates={false} style={st.fill}>{children}</ScreenContainer>;
}

interface SlotProps {
  leaving: SharedValue<boolean>;
  active: boolean;
  children: ReactElement;
}

export function ScreenSlot({ leaving, active, children }: SlotProps): ReactElement {
  return ONE_EACH ? <OwnContainer leaving={leaving} active={active}>{children}</OwnContainer> : children;
}

function OwnContainer({ leaving, active, children }: SlotProps) {
  const touch = useAnimatedStyle(() => ({ pointerEvents: leaving.value ? "none" as const : "box-none" as const }));
  return (
    <Animated.View
      style={[StyleSheet.absoluteFill, touch]} collapsable={false}
      importantForAccessibility={active ? "auto" : "no-hide-descendants"}
    >
      <ScreenContainer enabled hasTwoStates={false} style={st.fill}>{children}</ScreenContainer>
    </Animated.View>
  );
}

const st = StyleSheet.create({ fill: { flex: 1 } });
