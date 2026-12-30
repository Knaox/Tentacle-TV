import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import { KEYBOARD_WIDTH, type SearchSuggestionModel } from "./searchViewModel";

/**
 * Les suggestions, sous le clavier : quatre lettres tapées, et le titre
 * s'obtient d'un appui au lieu de huit. D'abord la complétion du meilleur
 * résultat (mise en avant, la partie tapée en gras), puis ce que le moteur
 * propose (`suggestionsFrom`). Cinq au plus : au D-pad, chaque ligne coûte un
 * appui. Clés : `suggestion:0`…
 */

const HEIGHT = 50;
const MAX = 5;
/** La ligne déborde de la colonne : son texte s'aligne sur les touches. */
const BLEED = 16;

function Label({ query, typed, color, strong }: { query: string; typed: string; color: string; strong: boolean }) {
  const head = typed && query.toLocaleLowerCase().startsWith(typed.toLocaleLowerCase()) ? query.slice(0, typed.length) : "";
  return (
    <Text style={[strong ? styles.strong : styles.regular, { color }]} numberOfLines={1}>
      {head ? <Text style={styles.head}>{head}</Text> : null}
      {query.slice(head.length)}
    </Text>
  );
}

function Face({ suggestion, typed, focused }: { suggestion: SearchSuggestionModel; typed: string; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused, 160);
  const whiteLayer = useAnimatedStyle(() => ({ opacity: p.value }));
  const complete = suggestion.kind === "complete";
  const row = (color: string, icon: string) => (
    <View style={styles.row}>
      <Icon name="search" size={24} color={icon} />
      <Label query={suggestion.query} typed={typed} color={color} strong={complete} />
    </View>
  );
  return (
    <View style={styles.face}>
      {complete ? <View style={[StyleSheet.absoluteFill, styles.shape, { backgroundColor: skin.fill }]} /> : null}
      {row(complete ? skin.ink : skin.ink2, complete ? skin.key : skin.ink3)}
      <Animated.View style={[StyleSheet.absoluteFill, styles.shape, styles.white, whiteLayer]}>{row(colors.ctaFg, colors.ctaFg)}</Animated.View>
    </View>
  );
}

export const SearchSuggestions = memo(function SearchSuggestions({ typed, suggestions, onPick }: {
  /** La saisie : sa part, dans chaque suggestion, s'écrit en gras. */
  typed: string;
  suggestions: SearchSuggestionModel[];
  onPick?: (query: string) => void;
}) {
  if (suggestions.length === 0) return null;
  return (
    <View style={styles.column}>
      {suggestions.slice(0, MAX).map((suggestion, index) => (
        <FocusTarget
          key={`${suggestion.kind}:${suggestion.query}`}
          focusKey={`suggestion:${index}`}
          form="row"
          onPress={onPick ? () => onPick(suggestion.query) : undefined}
          accessibilityLabel={suggestion.query}
        >
          {(focused) => <Face suggestion={suggestion} typed={typed.trim()} focused={focused} />}
        </FocusTarget>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  column: { width: KEYBOARD_WIDTH + BLEED * 2, marginHorizontal: -BLEED, gap: 4 },
  face: { height: HEIGHT },
  shape: { borderRadius: 18 },
  white: { backgroundColor: colors.ctaBg },
  row: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14, paddingHorizontal: BLEED },
  regular: { ...fonts.text[500], fontSize: 25, flexShrink: 1 },
  strong: { ...fonts.text[600], fontSize: 25, flexShrink: 1 },
  head: { ...fonts.text[700] },
});
