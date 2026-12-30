import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useSkin } from "../skin/SkinProvider";
import { fonts, text } from "../theme/tokens";

/**
 * L'en-tête d'une RANGÉE, partout le même : son titre condensé (42), à côté ce
 * qu'il compte ou ce qu'on en dit, puis un accessoire (la pastille d'un
 * filtre). Sa hauteur est fixe, accessoire ou non : 50, et 22 avant les cartes.
 */
export const ROW_HEADER = { height: 50, gap: 22 } as const;
/** Ce que l'en-tête prend au-dessus des cartes. */
export const ROW_HEADER_HEIGHT = ROW_HEADER.height + ROW_HEADER.gap;

export const RowHeader = memo(function RowHeader({ title, note, inset, accessory }: {
  title: string;
  note?: string | number;
  /** Le retrait gauche : celui de la première carte. */
  inset: number;
  accessory?: ReactNode;
}) {
  const { ink, ink3 } = useSkin();
  return (
    <View style={[styles.header, { paddingLeft: inset }]}>
      {/* Le titre et sa note sur la même ligne de base, en haut de l'en-tête ; l'accessoire, centré à côté. */}
      <View style={styles.words}>
        <Text style={[text.d3, { color: ink }]} numberOfLines={1}>{title}</Text>
        {note !== undefined ? <Text style={[styles.note, { color: ink3 }]} numberOfLines={1}>{note}</Text> : null}
      </View>
      {accessory ? <View style={styles.accessory}>{accessory}</View> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  header: { flexDirection: "row", alignItems: "flex-start", gap: 24, height: ROW_HEADER.height, marginBottom: ROW_HEADER.gap },
  words: { flexDirection: "row", alignItems: "baseline", gap: 20, flexShrink: 1 },
  accessory: { height: ROW_HEADER.height, justifyContent: "center" },
  note: { ...fonts.text[500], fontSize: 25 },
});
