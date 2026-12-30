import { memo, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { FocusSection } from "../../focus/FocusSection";
import { fonts, text } from "../../theme/tokens";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Une des deux listes du contrôle parental : son titre, ce qu'elle dit en une
 * phrase, puis ses lignes, qui défilent quand elles débordent. Les deux
 * colonnes ont la même tenue : elles commencent à la même hauteur.
 */
export const PARENTAL_ROW_HEIGHT = 68;

export const ParentalColumn = memo(function ParentalColumn({ focusKey, title, summary, footer, children }: {
  focusKey?: string;
  title: string;
  summary: string;
  footer?: ReactNode;
  children: ReactNode;
}) {
  const skin = useSkin();
  return (
    <View style={styles.root}>
      <Text style={[styles.title, { color: skin.ink }]}>{title}</Text>
      <Text style={styles.summary} numberOfLines={1}>{summary || " "}</Text>
      <FocusSection focusKey={focusKey} list style={styles.box}>
        <ScrollView showsVerticalScrollIndicator={false}>{children}</ScrollView>
      </FocusSection>
      {footer}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flexShrink: 1 },
  title: { ...fonts.bold, fontSize: 28, lineHeight: 38 },
  summary: { ...text.small, marginTop: 2 },
  // Haute comme ses lignes, bornée par la page ; le texte des lignes sous celui du titre.
  box: { flexShrink: 1, marginTop: 12, marginLeft: -26 },
});
