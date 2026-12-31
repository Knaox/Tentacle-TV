import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { FocusTarget } from "../../focus/FocusTarget";
import { alpha, FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { querySize, queryTracking } from "./querySize";
import { useQueryText, type QuerySource } from "./querySource";
import { KEYBOARD_WIDTH } from "./searchViewModel";

/**
 * La requête, en grandes lettres condensées au-dessus du clavier (artefact
 * « Mue TV », `board`) : ce qui est tapé, et rien d'autre — ni curseur, ni
 * suite proposée. Vide, elle dit en retrait ce qu'on peut chercher.
 *
 * C'est aussi un BOUTON : OK ouvre le clavier système, et avec lui la dictée de
 * la télécommande (tvOS refuse le micro aux apps). Au focus seulement, une
 * plaque blanche le dit. Clé : `search:field`.
 */

export const FIELD_HEIGHT = 112;
/** L'interligne de l'artefact : la requête est centrée dans ces 104 points. */
const LINE = 104;
/** La plaque du focus déborde de la colonne : le texte ne bouge pas. */
const PLATE = 20;

export interface SearchFieldProps {
  /** La source que l'app fait vivre (le champ se redessine seul), ou un texte. */
  query: string | QuerySource;
  placeholder: string;
  /** Le champ vide, pour un lecteur d'écran. */
  label: string;
  onPress?: () => void;
}

const faceOf = (size: number) => (size >= 70 ? fonts.display : fonts.displayMid);

function Face({ query, placeholder, focused }: { query: string; placeholder: string; focused: boolean }) {
  const { ink } = useSkin();
  const color = focused ? FOCUS_INK : ink;
  const size = querySize(query.trim() || placeholder);
  // Toute la hauteur de la police : plus basse, iOS coupe les jambes d'un « g ».
  const box = Math.round(size * 1.2);
  return (
    <View style={styles.field}>
      {focused ? <View style={styles.plate} /> : null}
      <Text
        style={[faceOf(size), { fontSize: size, letterSpacing: queryTracking(size), lineHeight: box, height: box, marginTop: (LINE - box) / 2, color: query ? color : alpha(color, 0.35) }]}
        numberOfLines={1}
        ellipsizeMode="head"
      >
        {query || placeholder}
      </Text>
    </View>
  );
}

export const SearchField = memo(function SearchField({ query, placeholder, label, onPress }: SearchFieldProps) {
  const typed = useQueryText(query);
  return (
    <FocusTarget focusKey="search:field" form="row" onPress={onPress} accessibilityLabel={typed || label}>
      {(focused) => <Face query={typed} placeholder={placeholder} focused={focused} />}
    </FocusTarget>
  );
});

const styles = StyleSheet.create({
  field: { width: KEYBOARD_WIDTH, height: FIELD_HEIGHT },
  plate: { position: "absolute", top: 0, bottom: 0, left: -PLATE, right: -PLATE, borderRadius: 26, borderCurve: "circular", backgroundColor: FOCUS_WHITE },
});
