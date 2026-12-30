import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { RESULTS_CLIP, RESULTS_WIDTH, SEARCH_TOP } from "./searchViewModel";

/** Rien ne répond (artefact « Mue TV », `found`) : la requête dite en toutes lettres, et quoi essayer. Rien à focaliser. */
export const SearchEmpty = memo(function SearchEmpty({ title, hint }: { title: string; hint: string }) {
  const { ink2 } = useSkin();
  return (
    <View style={styles.page}>
      <DisplayTitle width={RESULTS_WIDTH} max={62} lines={2}>{title}</DisplayTitle>
      <Text style={[styles.hint, { color: ink2 }]}>{hint}</Text>
    </View>
  );
});

const styles = StyleSheet.create({
  page: { paddingTop: SEARCH_TOP, paddingLeft: RESULTS_CLIP },
  hint: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 14, maxWidth: RESULTS_WIDTH },
});
