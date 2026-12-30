import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { FocusTarget } from "../../focus/FocusTarget";
import { CornerCover } from "../../render/CornerCover";
import { BRAND_SKIN, FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { RESULTS_WIDTH, TOP_POSTER, type SearchTopModel } from "./searchViewModel";

/**
 * Le meilleur résultat (artefact « Mue TV », `.ln.top`) : une grande ligne dans
 * la couleur du film, son affiche, son titre, « 1959 · 2 h 16 · Thriller » et
 * trois lignes de son résumé. OK ouvre sa fiche, maintenir OK son volet.
 *
 * Au focus, la ligne devient blanche, l'encre sombre ; l'image ne bouge pas.
 * Clé : `top`.
 */

const PAD = 26;
const GAP = 34;
/** La hauteur de la ligne : le chargement en garde la place. */
export const TOP_HIT_HEIGHT = TOP_POSTER.height + PAD * 2;
const TEXT_WIDTH = RESULTS_WIDTH - 2 * PAD - TOP_POSTER.width - GAP;
/** Le gris de l'artefact sur le blanc du focus, pour cette ligne seulement. */
const SOFT_ON_WHITE = "#3b3542";

function Body({ top, focused }: { top: SearchTopModel; focused: boolean }) {
  const skin = useSkin();
  const soft = focused ? SOFT_ON_WHITE : skin.ink2;
  const ground = focused ? FOCUS_WHITE : skin.bg2;
  return (
    <View style={[styles.line, { backgroundColor: ground }]}>
      <View style={[styles.poster, { backgroundColor: skin.bg3 }]}>
        {top.posterUri ? <Image key={top.posterUri} source={{ uri: top.posterUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
        <CornerCover radius={TOP_POSTER.radius} color={ground} />
      </View>
      <View style={styles.words}>
        <DisplayTitle width={TEXT_WIDTH} max={62} lines={2} color={focused ? FOCUS_INK : skin.ink}>{top.title}</DisplayTitle>
        <Text style={[styles.meta, { color: soft }]} numberOfLines={1}>{top.meta}</Text>
        {top.overview ? <Text style={[styles.overview, { color: soft }]} numberOfLines={3}>{top.overview}</Text> : null}
      </View>
    </View>
  );
}

export const SearchTopHit = memo(function SearchTopHit({ top, onPress, onLongPress }: {
  top: SearchTopModel;
  onPress?: () => void;
  onLongPress?: () => void;
}) {
  // Toujours le même arbre : le focus ne tombe pas quand la couleur du film arrive après lui.
  return (
    <SkinProvider skin={top.skin ?? BRAND_SKIN}>
      <FocusTarget focusKey="top" form="row" onPress={onPress} onLongPress={onLongPress} accessibilityLabel={top.title}>
        {(focused) => <Body top={top} focused={focused} />}
      </FocusTarget>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  line: { width: RESULTS_WIDTH, minHeight: TOP_HIT_HEIGHT, flexDirection: "row", alignItems: "center", gap: GAP, padding: PAD, borderRadius: 26, borderCurve: "circular" },
  poster: { width: TOP_POSTER.width, height: TOP_POSTER.height },
  // iOS pose un texte un point plus bas que l'artefact, à position égale.
  words: { flex: 1, top: -1 },
  // 28 × 1,42 et 26 × 1,42 : interligne entier, le reste à la marge (un texte s'arrondit au point du dessus).
  meta: { ...fonts.text[600], fontSize: 28, lineHeight: 39, marginTop: 14, marginBottom: 14.8 },
  overview: { ...fonts.text[500], fontSize: 26, lineHeight: 37 },
});
