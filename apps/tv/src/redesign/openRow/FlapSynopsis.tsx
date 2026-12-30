import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View, type NativeSyntheticEvent, type TextLayoutEventData, type TextStyle } from "react-native";
import { fonts } from "../theme/tokens";
import { cutSynopsis } from "./flapText";

/**
 * Le RÉSUMÉ du rabat, jamais coupé dans un mot : posé une fois en entier,
 * invisible, à la même largeur, il dit où tombent ses lignes ; `cutSynopsis`
 * en garde ce qui tient. Avant la mesure (une image), rien.
 */
export const FlapSynopsis = memo(function FlapSynopsis({ synopsis, lines, width, style }: {
  synopsis: string;
  lines: number;
  width: number;
  /** Le corps, l'interligne et la couleur : les mêmes pour la mesure et le texte. */
  style: TextStyle;
}) {
  const [measured, setMeasured] = useState<{ synopsis: string; lengths: number[] } | null>(null);
  const onTextLayout = useCallback(
    (event: NativeSyntheticEvent<TextLayoutEventData>) => setMeasured({ synopsis, lengths: event.nativeEvent.lines.map((line) => line.text.length) }),
    [synopsis],
  );
  const known = measured?.synopsis === synopsis;
  return (
    <View style={{ width }}>
      {known ? (
        <Text style={[styles.text, style]} numberOfLines={lines}>{cutSynopsis(synopsis, measured.lengths, lines)}</Text>
      ) : (
        <Text style={[styles.text, style, styles.measure, { width }]} onTextLayout={onTextLayout} accessible={false}>{synopsis}</Text>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  text: { ...fonts.text[500] },
  // Hors du flux, invisible : seule sa mise en page compte.
  measure: { position: "absolute", left: 0, top: 0, opacity: 0 },
});
