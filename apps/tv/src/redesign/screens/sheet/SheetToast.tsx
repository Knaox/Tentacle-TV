import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { fonts } from "../../theme/tokens";

/**
 * Ce qu'un geste vient de faire (« Ajouté à ma liste »), en bas de l'écran
 * (artefact « Mue TV », `.tst`) : un mot blanc, qui paraît et s'en va d'un
 * coup. Il ne prend jamais le focus. Dessiné DANS le volet : l'avis commun de
 * l'app (`NoticeToast`) vit sous la `Modal`, il ne s'y verrait pas. Comme lui, pas
 * plus large que ses mots : il passe sur les lignes du volet.
 */
export const SheetToast = memo(function SheetToast({ text }: { text: string | null }) {
  if (!text) return null;
  return (
    <View pointerEvents="none" style={styles.place}>
      <View style={styles.pill} accessibilityLiveRegion="polite">
        <Text style={styles.text}>{text}</Text>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  place: { position: "absolute", bottom: 70, alignSelf: "center" },
  pill: { paddingVertical: 20, paddingHorizontal: 36, borderRadius: 40, borderCurve: "circular", backgroundColor: FOCUS_WHITE },
  text: { ...fonts.text[650], fontSize: 28, lineHeight: 34, color: FOCUS_INK },
});
