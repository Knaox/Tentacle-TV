/** La `ScrollView` d'un écran : elle passe sous la coquille, et n'en laisse que les marges. */
import { useMemo, type ReactElement, type ReactNode } from "react";
import { StyleSheet, View, type RefreshControlProps, type StyleProp, type ViewStyle } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated from "react-native-reanimated";
import { useShellInsets } from "../shell/useShellInsets";
import { useSkin } from "../theme";
import { PullGuard } from "./PullGuard";
import { useSceneEdge } from "./useSceneEdge";
import { useScreenHandle } from "./screenContext";
import { useScreenScroll } from "./useScreenScroll";

export interface ScreenScrollProps {
  children: ReactNode;
  /** Le premier contenu commence sous l'en-tête. Non pour une page qui s'ouvre sur une image (d'office non). */
  belowHeader?: boolean;
  onScrollY?: (y: number) => void;
  refreshControl?: ReactElement<RefreshControlProps>;
  style?: StyleProp<ViewStyle>;
  contentContainerStyle?: StyleProp<ViewStyle>;
}

export function ScreenScroll({ children, belowHeader = false, onScrollY, refreshControl, style, contentContainerStyle }: ScreenScrollProps) {
  const { ref, onScroll, scrollEventThrottle } = useScreenScroll({ onScrollY });
  const insets = useShellInsets();
  const { styles } = useSkin();
  useSceneEdge();
  return (
    <PullGuard>
    <Animated.ScrollView
      ref={ref}
      onScroll={onScroll}
      scrollEventThrottle={scrollEventThrottle}
      showsVerticalScrollIndicator={false}
      keyboardShouldPersistTaps="handled"
      keyboardDismissMode="on-drag"
      refreshControl={refreshControl}
      // La page peint son fond : sans lui, un onglet montrait le gris clair de la navigation, même en sombre.
      style={[StyleSheet.absoluteFill, styles.fill.bg, style]}
      contentContainerStyle={[{ paddingBottom: insets.bottom, paddingTop: belowHeader ? insets.top : 0 }, contentContainerStyle]}
    >
      {children}
    </Animated.ScrollView>
    </PullGuard>
  );
}

/** Une zone qui garde le doigt pour elle : un curseur, une carte à lancer. L'écran ne se tire pas depuis elle. */
export function NoPull({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) {
  const held = useScreenHandle()?.entry.held ?? null;
  // Un geste qui ne s'active jamais : il dit seulement, sur le fil d'interface, que le doigt est chez lui.
  const guard = useMemo(() => Gesture.Manual()
    .onTouchesDown(() => { if (held) held.value = true; })
    .onTouchesUp(() => { if (held) held.value = false; })
    .onTouchesCancelled(() => { if (held) held.value = false; }), [held]);
  return <GestureDetector gesture={guard}><View style={style} collapsable={false}>{children}</View></GestureDetector>;
}
