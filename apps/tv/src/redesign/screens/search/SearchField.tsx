import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { useSkin } from "../../skin/SkinProvider";
import { fitTitle } from "../../text/fitTitle";
import { colors, fonts, scrim } from "../../theme/tokens";
import { KEYBOARD_WIDTH } from "./searchViewModel";

/**
 * La requête, en grandes lettres condensées au-dessus du clavier : elle prend
 * toute la largeur de la colonne, et rapetisse à mesure qu'on tape. La suite
 * du meilleur résultat s'écrit derrière, en retrait. Elle dit toujours où l'on
 * en est, même quand le focus est trois rangées plus bas.
 *
 * tvOS : c'est un BOUTON (OK ouvre le clavier système, et avec lui la dictée
 * de la Siri Remote — l'app n'a pas le droit au micro) ; au focus, une plaque
 * blanche. Android TV sans clavier système : un simple affichage.
 */

export const FIELD_HEIGHT = 112;
/** Le plus grand corps d'une requête courte. */
const MAX_SIZE = 116;
/** Le plus petit qui se lise à trois mètres : au-delà, la requête se coupe par le début. */
const MIN_SIZE = 44;
/** La plaque du focus déborde de la colonne : le texte ne bouge pas. */
const PLATE = 20;

export interface SearchFieldProps {
  query: string;
  completion: string | null;
  placeholder: string;
  /** Le champ vide, pour un lecteur d'écran. */
  label: string;
  /** Le champ est focalisable (tvOS, Android TV) : OK ouvre le clavier système. */
  systemInput: boolean;
  onPress?: () => void;
}

type Line = Pick<SearchFieldProps, "query" | "completion" | "placeholder">;

function QueryLine({ query, completion, placeholder, typed, rest, cursor }: Line & { typed: string; rest: string; cursor: string }) {
  const size = Math.max(MIN_SIZE, fitTitle(query.trim() || placeholder, MAX_SIZE, KEYBOARD_WIDTH - 12));
  const font = [styles.text, { fontSize: size, lineHeight: Math.round(size * 1.2) }];
  if (!query) return <Text style={[font, { color: rest }]} numberOfLines={1}>{placeholder}</Text>;
  return (
    <View style={styles.line}>
      <Text style={[font, styles.typed, { color: typed }]} numberOfLines={1} ellipsizeMode="head">{query}</Text>
      <View style={[styles.cursor, { height: Math.round(size * 0.8), marginTop: Math.round(size * 0.14), backgroundColor: cursor }]} />
      {completion ? <Text style={[font, styles.completion, { color: rest }]} numberOfLines={1}>{completion}</Text> : null}
    </View>
  );
}

function Face({ focused, ...line }: Line & { focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const whiteLayer = useAnimatedStyle(() => ({ opacity: p.value }));
  return (
    <View style={styles.field}>
      <QueryLine {...line} typed={skin.ink} rest={skin.ink3} cursor={skin.key} />
      <Animated.View style={[styles.plate, whiteLayer]}>
        <QueryLine {...line} typed={colors.ctaFg} rest={scrim(0.42)} cursor={colors.accentDeep} />
      </Animated.View>
    </View>
  );
}

export const SearchField = memo(function SearchField({ query, completion, placeholder, label, systemInput, onPress }: SearchFieldProps) {
  const line = { query, completion, placeholder };
  if (!systemInput) return <Face {...line} focused={false} />;
  return (
    <FocusTarget focusKey="search:field" form="row" onPress={onPress} accessibilityLabel={query || label}>
      {(focused) => <Face {...line} focused={focused} />}
    </FocusTarget>
  );
});

const styles = StyleSheet.create({
  field: { width: KEYBOARD_WIDTH, height: FIELD_HEIGHT, justifyContent: "center" },
  plate: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: -PLATE,
    right: -PLATE,
    paddingHorizontal: PLATE,
    justifyContent: "center",
    borderRadius: 26,
    backgroundColor: colors.ctaBg,
  },
  line: { flexDirection: "row", alignItems: "center" },
  text: { ...fonts.display },
  typed: { flexShrink: 1 },
  completion: { flexShrink: 1000 },
  cursor: { width: 4, borderRadius: 2, marginHorizontal: 3 },
});
