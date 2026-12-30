import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { BrandMark } from "../../brand/BrandMark";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";

/**
 * Le démarrage, quand l'ouverture animée ne se joue pas : le temps de relire
 * le stockage, les réglages et la langue. La mascotte et le nom de l'app — le
 * SEUL texte : la langue n'est pas encore connue (i18n s'initialise après) —,
 * à la place exacte où l'ouverture les pose (`OpeningView`), et l'indicateur
 * bien plus bas, hors du bloc centré. Aucune prop, rien n'est encore chargé.
 */
export const BootView = memo(function BootView() {
  const { bg, ink, ink2 } = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <BrandMark size={430} />
      <Text style={[text.d2, styles.name, { color: ink }]}>Tentacle TV</Text>
      <View style={styles.waiting}><ActivitySpinner size="large" color={ink2} /></View>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, alignItems: "center", justifyContent: "center" },
  name: { marginTop: 30 + text.d2.marginVertical },
  waiting: { position: "absolute", bottom: 150, left: 0, right: 0, alignItems: "center" },
});
