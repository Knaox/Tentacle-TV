import { memo } from "react";
import { StyleSheet, Text, View, type StyleProp, type ViewStyle } from "react-native";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";

/**
 * Le conseil de touche : « [Maintenir OK] plus d'options ». Du texte, jamais
 * une cible. Plusieurs conseils se suivent sur la même ligne.
 */
export interface KeyHintProps {
  hints: readonly { key: string; label: string }[];
  style?: StyleProp<ViewStyle>;
}

export const KeyHint = memo(function KeyHint({ hints, style }: KeyHintProps) {
  const skin = useSkin();
  return (
    <View style={[styles.line, style]}>
      {hints.map((hint) => (
        <View key={`${hint.key} ${hint.label}`} style={styles.hint}>
          <View style={[styles.cap, { backgroundColor: skin.fill2 }]}>
            <Text style={[styles.key, { color: skin.ink }]} numberOfLines={1}>{hint.key}</Text>
          </View>
          <Text style={[styles.label, { color: skin.ink2 }]} numberOfLines={1}>{hint.label}</Text>
        </View>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 30 },
  hint: { flexDirection: "row", alignItems: "center", gap: 12 },
  cap: { paddingVertical: 7, paddingHorizontal: 14, borderRadius: 12, borderCurve: "circular" },
  key: { ...fonts.bold, fontSize: 20, lineHeight: 24 },
  label: { ...fonts.semibold, fontSize: 24, lineHeight: 32 },
});
