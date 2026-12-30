import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { DETAIL_LEFT } from "./DetailSection";

/**
 * La fiche pendant son chargement : la même mise en page, en formes vides —
 * le titre, la ligne des faits, le résumé, les actions, puis le titre de la
 * section suivante, au pied. IMMOBILE : aucune pulsation (une boucle infinie
 * ne se dessine jamais pour rien).
 */

const bar = (width: number, height = 26, radius = height / 2) => ({ width, height, borderRadius: radius });

export const DetailSkeleton = memo(function DetailSkeleton() {
  const { fill } = useSkin();
  const block = { backgroundColor: fill };
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="none">
      <View style={styles.header}>
        <View style={[block, bar(780, 170, 28)]} />
        <View style={styles.row}>
          <View style={[block, bar(90)]} />
          <View style={[block, bar(120)]} />
          <View style={[block, bar(240)]} />
          <View style={[block, bar(80)]} />
        </View>
        <View style={styles.lines}>
          <View style={[block, bar(980, 24)]} />
          <View style={[block, bar(940, 24)]} />
          <View style={[block, bar(520, 24)]} />
        </View>
        <View style={styles.actions}>
          <View style={[block, bar(310, 76)]} />
          {[0, 1, 2, 3].map((index) => (
            <View key={index} style={[block, bar(76, 76)]} />
          ))}
        </View>
      </View>
      <View style={[styles.peek, block, bar(360, 40, 12)]} />
    </View>
  );
});

const styles = StyleSheet.create({
  header: { position: "absolute", left: DETAIL_LEFT, bottom: 154, gap: 28 },
  row: { flexDirection: "row", alignItems: "center", gap: 24 },
  lines: { gap: 16 },
  actions: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 8 },
  peek: { position: "absolute", left: DETAIL_LEFT, top: 1018 },
});
