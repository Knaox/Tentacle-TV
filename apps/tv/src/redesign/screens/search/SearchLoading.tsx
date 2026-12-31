import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { TOP_HIT_HEIGHT } from "./SearchTopHit";
import { RESULTS_CLIP, RESULTS_WIDTH, SEARCH_TOP, TILE } from "./searchViewModel";
import { READABLE } from "../../text/readable";

/**
 * La première réponse tarde (l'intégration ne le dit qu'après un temps) : la
 * place qu'elle prendra, la grande ligne et des affiches, en aplats immobiles.
 */
export const SearchLoading = memo(function SearchLoading({ label }: { label: string }) {
  const { fill } = useSkin();
  const block = { backgroundColor: fill };
  return (
    <View style={styles.page} {...READABLE} accessibilityLabel={label}>
      <View style={[styles.top, block]} />
      <View style={styles.row}>
        {[0, 1, 2, 3, 4].map((i) => (
          <View key={i} style={[styles.tile, block]} />
        ))}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  page: { paddingTop: SEARCH_TOP, paddingLeft: RESULTS_CLIP },
  top: { width: RESULTS_WIDTH, height: TOP_HIT_HEIGHT, borderRadius: 26, borderCurve: "circular" },
  row: { flexDirection: "row", gap: TILE.gap, marginTop: 106 },
  tile: { width: TILE.width, height: TILE.height, borderRadius: TILE.radius, borderCurve: "circular" },
});
