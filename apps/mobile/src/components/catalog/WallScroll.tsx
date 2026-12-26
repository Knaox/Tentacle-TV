/**
 * La page qui porte un mur : la `ScreenScroll` du kit, dont on garde la prise (`ref`, `scrollY`) — le ruban de couleurs y
 * fait défiler, et le mur la lit pour savoir quoi monter.
 */
import { type ReactElement, type ReactNode } from "react";
import { StyleSheet, type RefreshControlProps } from "react-native";
import Animated from "react-native-reanimated";
import { useSkin } from "@/kit";
import { PullGuard, useSceneEdge, type useScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";

interface WallScrollProps {
  scroll: ReturnType<typeof useScreenScroll>;
  children: ReactNode;
  belowHeader?: boolean;
  /** Ce qui flotte en bas (la sélection en cours) : la fin de la page la dépasse. */
  foot?: number;
  refreshControl?: ReactElement<RefreshControlProps>;
}

export function WallScroll({ scroll, children, belowHeader = true, foot = 0, refreshControl }: WallScrollProps) {
  const insets = useShellInsets();
  const { styles } = useSkin();
  useSceneEdge();
  return (
    <PullGuard>
      <Animated.ScrollView
        ref={scroll.ref}
        onScroll={scroll.onScroll}
        scrollEventThrottle={scroll.scrollEventThrottle}
        showsVerticalScrollIndicator={false}
        keyboardShouldPersistTaps="handled"
        keyboardDismissMode="on-drag"
        automaticallyAdjustKeyboardInsets
        refreshControl={refreshControl}
        style={[StyleSheet.absoluteFill, styles.fill.bg]}
        contentContainerStyle={{ paddingTop: belowHeader ? insets.top : 0, paddingBottom: insets.bottom + foot }}
      >
        {children}
      </Animated.ScrollView>
    </PullGuard>
  );
}
