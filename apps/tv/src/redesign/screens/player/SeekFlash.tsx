import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Icon } from "../../icons/Icon";
import { text } from "../../theme/tokens";
import { FLOATING, PLAYER } from "./surfaces";

/**
 * Le badge d'un saut instantané (un appui ←/→, un bouton de saut — +30 s,
 * −10 s, `seekTuning.ts`) : « +30 s » du côté où l'on va, « −10 s » de
 * l'autre — sans rallumer l'habillage. Les appuis rapprochés se cumulent
 * (+60, +90) : c'est l'intégration qui compte. Jamais sous le défilement,
 * dont la vue dit déjà l'écart.
 */
export const SeekFlash = memo(function SeekFlash({ forward, label, appear }: {
  forward: boolean;
  label: string;
  /** 0 → 1 : son entrée, puis sa sortie (`Presented`) — un fondu et un léger agrandissement. */
  appear?: SharedValue<number>;
}) {
  const pop = useAnimatedStyle(() => {
    const p = appear ? appear.value : 1;
    return { opacity: p, transform: [{ scale: 0.92 + 0.08 * p }] };
  });
  const icon = <Icon name={forward ? "seekForward" : "seekBack"} size={44} color={PLAYER.ink} />;
  return (
    <Animated.View pointerEvents="none" style={[styles.anchor, forward ? styles.right : styles.left, pop]}>
      <View style={styles.badge}>
        {forward ? null : icon}
        <Text style={[text.d2, styles.label]}>{label}</Text>
        {forward ? icon : null}
      </View>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  anchor: { position: "absolute", top: 484 },
  left: { left: 160 },
  right: { right: 160 },
  badge: { flexDirection: "row", alignItems: "center", gap: 20, height: 112, borderRadius: 56, paddingHorizontal: 42, backgroundColor: FLOATING },
  label: { fontVariant: ["tabular-nums"] },
});
