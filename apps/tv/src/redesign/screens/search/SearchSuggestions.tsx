import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { FocusTarget } from "../../focus/FocusTarget";
import { Icon } from "../../icons/Icon";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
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
/** La ligne déborde un peu de la colonne, sans passer sous celle des résultats (`RESULTS_CLIP`). */
const BLEED = 12;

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
  const complete = suggestion.kind === "complete";
  const color = focused ? FOCUS_INK : complete ? skin.ink : skin.ink2;
  return (
    <View style={[styles.row, { backgroundColor: focused ? FOCUS_WHITE : complete ? skin.fill : undefined }]}>
      <Icon name="search" size={24} color={focused ? FOCUS_INK_SOFT : complete ? skin.key : skin.ink3} />
      <Label query={suggestion.query} typed={typed} color={color} strong={complete} />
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
  row: { height: HEIGHT, borderRadius: 18, flexDirection: "row", alignItems: "center", gap: 14, paddingHorizontal: BLEED },
  regular: { ...fonts.text[500], fontSize: 25, flexShrink: 1 },
  strong: { ...fonts.text[600], fontSize: 25, flexShrink: 1 },
  head: { ...fonts.text[700] },
});
