import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { fonts } from "../../theme/tokens";

/**
 * Un saut instantané (un appui ←/→, un bouton de saut — +30 s, −10 s,
 * `seekTuning.ts`), dit en un mot : une pastille blanche, au pied de l'écran,
 * au milieu — sans rallumer l'habillage. Les appuis rapprochés se cumulent
 * (+60, +90) : c'est l'intégration qui compte. Jamais pendant l'avance, dont
 * la vue dit déjà l'heure visée.
 */
export const SeekFlash = memo(function SeekFlash({ label, appear }: {
  label: string;
  /** 0 → 1 : son entrée, puis sa sortie (`Presented`). */
  appear?: SharedValue<number>;
}) {
  const fade = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  return (
    <View pointerEvents="none" style={styles.anchor}>
      <Animated.View style={[styles.toast, fade]}>
        <Text style={styles.label}>{label}</Text>
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  // Pas plus large que ses mots : il se pose sur la rangée des commandes, que tvOS n'atteindrait plus.
  anchor: { position: "absolute", bottom: 70, alignSelf: "center" },
  toast: { paddingVertical: 20, paddingHorizontal: 36, borderRadius: 37, borderCurve: "circular", backgroundColor: FOCUS_WHITE },
  label: { ...fonts.text[650], fontSize: 28, lineHeight: 34, color: FOCUS_INK, fontVariant: ["tabular-nums"] },
});
