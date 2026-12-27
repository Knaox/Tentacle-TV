/** La `ScrollView` d'un écran : elle passe sous la coquille, et n'en laisse que les marges. */
import { useMemo, type ReactElement, type ReactNode } from "react";
import { StyleSheet, View, type RefreshControlProps, type StyleProp, type ViewStyle } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useShellInsets } from "../shell/useShellInsets";
import { NO_SCENE, usePageEdge, useSkin } from "../theme";
import { PullGuard } from "./PullGuard";
import { useSceneEdge } from "./useSceneEdge";
import { useScreenHandle } from "./screenContext";
import { useScreenScroll } from "./useScreenScroll";

export interface ScreenScrollProps {
  children: ReactNode;
  /** Le premier contenu commence sous l'en-tête. Non pour une page qui s'ouvre sur une image (d'office non). */
  belowHeader?: boolean;
  onScrollY?: (y: number) => void;
  /** Votre propre prise (`useScreenScroll()`), pour mener la page quelque part ; `onScrollY` se donne alors à elle. */
  scroll?: ScrollHold;
  refreshControl?: ReactElement<RefreshControlProps>;
  /** iOS : la page se relève pour montrer le champ où l'on écrit, quand il est plus bas que le clavier. */
  liftWithKeyboard?: boolean;
  style?: StyleProp<ViewStyle>;
  contentContainerStyle?: StyleProp<ViewStyle>;
}

type ScrollHold = ReturnType<typeof useScreenScroll>;

export function ScreenScroll({ onScrollY, scroll, ...page }: ScreenScrollProps) {
  return scroll ? <Page scroll={scroll} {...page} /> : <OwnScroll onScrollY={onScrollY} {...page} />;
}

function OwnScroll({ onScrollY, ...page }: Omit<ScreenScrollProps, "scroll">) {
  return <Page scroll={useScreenScroll({ onScrollY })} {...page} />;
}

function Page({ scroll, children, belowHeader = false, refreshControl, liftWithKeyboard, style, contentContainerStyle }: Omit<ScreenScrollProps, "onScrollY" | "scroll"> & { scroll: ScrollHold }) {
  const { ref, onScroll, scrollEventThrottle, scrollY } = scroll;
  const insets = useShellInsets();
  useSceneEdge();
  return (
    <>
    <Ground scrollY={scrollY} />
    <PullGuard>
    <Animated.ScrollView
      ref={ref}
      onScroll={onScroll}
      scrollEventThrottle={scrollEventThrottle}
      showsVerticalScrollIndicator={false}
      keyboardShouldPersistTaps="handled"
      keyboardDismissMode="on-drag"
      refreshControl={refreshControl}
      automaticallyAdjustKeyboardInsets={liftWithKeyboard}
      style={[StyleSheet.absoluteFill, style]}
      contentContainerStyle={[{ paddingBottom: insets.bottom, paddingTop: belowHeader ? insets.top : 0 }, contentContainerStyle]}
    >
      {children}
    </Animated.ScrollView>
    </PullGuard>
    </>
  );
}

/**
 * Le fond, DERRIÈRE le défilement (le rond du rafraîchissement est entre les deux) : la page le peint, sinon un onglet
 * montrait le gris clair de la navigation. Sous une scène, sa couleur continue en haut : tirée vers le bas, la page claire
 * paraissait en bande au-dessus de l'image sombre.
 */
function Ground({ scrollY }: { scrollY: SharedValue<number> }) {
  const { styles } = useSkin();
  const edge = usePageEdge();
  const sky = useAnimatedStyle(() => ({ opacity: edge.value === NO_SCENE || scrollY.value >= 0 ? 0 : 1 }));
  // Seulement tant qu'on tire : plus bas, la page laisse voir son fond entre ses pièces.
  return (
    <>
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.fill.bg]} />
      <Animated.View pointerEvents="none" style={[st.sky, styles.fill.stage, sky]} />
    </>
  );
}

const st = StyleSheet.create({ sky: { position: "absolute", left: 0, right: 0, top: 0, height: "50%" } });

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
