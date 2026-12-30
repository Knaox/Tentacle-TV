import { StyleSheet, Text, View } from "react-native";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";

/** Ce que nomme un groupe de réglages d'une page de la famille (« Prénom », « Âge maximal »). */
export function Caption({ children }: { children: string }) {
  const skin = useSkin();
  return <View style={styles.box}><Text style={[styles.text, { color: skin.ink3 }]} numberOfLines={1}>{children}</Text></View>;
}

const styles = StyleSheet.create({
  box: { height: 66.66, paddingTop: 26 },
  text: raised({ ...fonts.semibold, fontSize: 23, lineHeight: 32.66 }),
});
