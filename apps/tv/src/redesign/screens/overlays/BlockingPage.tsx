import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { FocusGroup } from "../../focus/FocusGroup";
import { NEUTRAL_SKIN, skinColors } from "../../skin/skin";
import { SkinProvider } from "../../skin/SkinProvider";

/**
 * Ce qui couvre TOUT l'écran tant que la panne dure (serveur injoignable,
 * compte bloqué, base qui change) : un fond plein, la marque à demi-voix.
 * `focusKey` : le groupe où l'intégration retient le focus ; sans lui, rien
 * n'est focalisable.
 */
export function BlockingPage({ focusKey, children }: { focusKey?: string; children: ReactNode }) {
  return (
    <SkinProvider skin={NEUTRAL_SKIN}>
      <Animated.View entering={FadeIn.duration(300)} style={styles.page}>
        {focusKey ? <FocusGroup focusKey={focusKey} style={StyleSheet.absoluteFill}>{children}</FocusGroup> : <View style={StyleSheet.absoluteFill}>{children}</View>}
      </Animated.View>
    </SkinProvider>
  );
}

const styles = StyleSheet.create({
  page: { ...StyleSheet.absoluteFillObject, zIndex: 1000, backgroundColor: skinColors(NEUTRAL_SKIN).bg },
});
