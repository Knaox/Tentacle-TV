import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useSkin } from "../../skin/SkinProvider";
import { fitTitle } from "../../text/fitTitle";
import { fonts, text } from "../../theme/tokens";

/**
 * Le nom d'une page de catalogue, en très grand (« Mue TV », 168) : une
 * bibliothèque, Ma liste, Mes favoris. Un nom long rapetisse pour tenir sur sa
 * ligne. La note dit le compte : à côté du nom (une bibliothèque), ou dessous
 * (`below`, les listes).
 */

const MAX = 168;
const WIDTH = 1920 - TV_STAGE.contentLeft - TV_STAGE.safe.x;
/** Ce que la note prend à droite du nom. */
const NOTE_ROOM = 320;
/** La hauteur de la police, et l'interligne serré de l'artefact (`.d0`). */
const BOX = 1.2;
const LEADING = 0.86;

export const PageHeading = memo(function PageHeading({ title, note, below = false }: { title: string; note?: string; below?: boolean }) {
  const { ink, ink2 } = useSkin();
  const size = fitTitle(title, MAX, below || !note ? WIDTH : WIDTH - NOTE_ROOM);
  const box = Math.round(size * BOX);
  const name = { fontSize: size, lineHeight: box, marginVertical: Math.round((size * LEADING - box) / 2), color: ink };
  return (
    <View style={below ? undefined : styles.beside}>
      <Text style={[styles.name, name]} numberOfLines={1} accessibilityRole="header">{title}</Text>
      {note ? <Text style={[text.body, below ? styles.under : styles.side, { color: ink2 }]} numberOfLines={1}>{note}</Text> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  beside: { flexDirection: "row", alignItems: "flex-end", gap: 34 },
  name: { ...fonts.display, flexShrink: 1 },
  side: { paddingBottom: 12 },
  under: { marginTop: 16 },
});
