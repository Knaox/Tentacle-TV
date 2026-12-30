import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useSkin } from "../../skin/SkinProvider";
import { fitTitle } from "../../text/fitTitle";
import { fonts, text } from "../../theme/tokens";

/**
 * Le nom d'une page de catalogue, en très grand (artefact « Mue TV », 168) :
 * une bibliothèque, Ma liste, Mes favoris. Un nom long rapetisse pour tenir sur
 * sa ligne. À côté du nom d'une bibliothèque, deux lignes : « 19 titres »,
 * « 20 h 18 en tout » (`facts`) ; sous celui d'une liste, une phrase (`below`).
 */

const MAX = 168;
const WIDTH = 1920 - TV_STAGE.contentLeft - TV_STAGE.safe.x;
/** Ce que les nombres prennent à droite du nom. */
const FACTS_ROOM = 320;
/** La hauteur de la police, et l'interligne serré de l'artefact (`.d0`). */
const BOX = 1.2;
const LEADING = 0.86;

export interface PageHeadingProps {
  title: string;
  /** Les nombres, à droite ; une ligne vide garde sa place (la durée, pas encore lue). */
  facts?: readonly string[];
  /** La phrase, dessous. */
  below?: string;
}

export const PageHeading = memo(function PageHeading({ title, facts, below }: PageHeadingProps) {
  const { ink, ink2 } = useSkin();
  const size = fitTitle(title, MAX, facts?.length ? WIDTH - FACTS_ROOM : WIDTH);
  const box = Math.round(size * BOX);
  const margin = (size * LEADING - box) / 2;
  // Un point plus haut : iOS pose cette police un point sous la place que lui donne l'artefact.
  const name = { fontSize: size, lineHeight: box, marginTop: margin - 1, marginBottom: margin + 1, color: ink };
  const heading = <Text style={[styles.name, name]} numberOfLines={1} accessibilityRole="header">{title}</Text>;
  if (below !== undefined) {
    return (
      <View style={styles.below}>
        {heading}
        <Text style={[text.body, styles.under, { color: ink2 }]} numberOfLines={1}>{below}</Text>
      </View>
    );
  }
  return (
    <View style={styles.beside}>
      {heading}
      {facts?.length ? (
        <View style={styles.facts}>
          {facts.map((line, index) => <Text key={index} style={[text.body, { color: ink2 }]} numberOfLines={1}>{line || " "}</Text>)}
        </View>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  // À 84 du haut : la page en laisse 54 (`TV_STAGE.safe.y`).
  below: { paddingTop: 30 },
  beside: { flexDirection: "row", alignItems: "flex-end", gap: 34, paddingTop: 30 },
  name: { ...fonts.display, flexShrink: 1 },
  facts: { paddingBottom: 14 },
  under: { marginTop: 15, marginBottom: 1 },
});
