import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/** Une partie d'un volet : son intitulé, en retrait, puis ses lignes (« Mue TV », `.cap2`). */
export const SheetSection = memo(function SheetSection({ title, first = false, children }: { title: string; first?: boolean; children: ReactNode }) {
  const { ink3 } = useSkin();
  return (
    <View>
      <Text style={[styles.title, first && styles.first, { color: ink3 }]} numberOfLines={1}>{title}</Text>
      {children}
    </View>
  );
});

const styles = StyleSheet.create({
  title: { ...fonts.text[600], fontSize: 23, lineHeight: 30, paddingTop: 22, paddingBottom: 8, paddingHorizontal: 26 },
  first: { paddingTop: 0 },
});
