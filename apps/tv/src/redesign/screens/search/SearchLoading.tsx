import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { TOP_HIT_HEIGHT } from "./SearchTopHit";
import { RESULTS_CLIP, RESULTS_WIDTH, SEARCH_TOP } from "./searchViewModel";

/**
 * La première réponse n'est pas encore là : la place qu'elle prendra — la
 * grande ligne, un titre de rangée, des affiches —, en aplats immobiles. Rien
 * ne clignote (aucune boucle) ; « Recherche… » dit ce qui se passe.
 */
export const SearchLoading = memo(function SearchLoading({ label }: { label: string }) {
  const { fill, ink3 } = useSkin();
  const poster = useCardMetrics().poster;
  const block = { backgroundColor: fill };
  return (
    <View style={styles.page}>
      <View style={[styles.top, block]}>
        <Text style={[text.body, { color: ink3 }]}>{label}</Text>
      </View>
      <View style={[styles.rowTitle, block]} />
      <View style={styles.row}>
        {[0, 1, 2, 3, 4].map((i) => (
          <View key={i} style={[block, { width: poster.width, height: poster.height, borderRadius: poster.radius }]} />
        ))}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  page: { flex: 1, paddingTop: SEARCH_TOP, paddingLeft: RESULTS_CLIP },
  top: { width: RESULTS_WIDTH, height: TOP_HIT_HEIGHT, borderRadius: 26, alignItems: "center", justifyContent: "center" },
  rowTitle: { width: 220, height: 40, borderRadius: 12, marginTop: 44, marginBottom: TV_STAGE.row.titleGap },
  row: { flexDirection: "row", gap: TV_STAGE.row.gap },
});
