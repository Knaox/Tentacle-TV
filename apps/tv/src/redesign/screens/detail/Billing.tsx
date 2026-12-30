import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { DETAIL_LEFT } from "./DetailSection";
import type { CrewGroupModel } from "./detailTypes";

/**
 * Le générique, composé comme sur une affiche : « un film de Joe Wright »,
 * « musique Dario Marianelli » — le métier en petit, les noms en très grand.
 * Du TEXTE PUR : rien n'y prend le focus, une télécommande n'a rien à y
 * faire ; les personnes s'ouvrent par la rangée des portraits (`CastRow`).
 */

/** Au-delà, une ligne d'affiche se lirait comme une liste. */
const NAMES_MAX = 3;
/** Entre deux noms : un blanc, comme sur une affiche — ni virgule, ni point. */
const BETWEEN = "\u2003";
/** Les métiers s'alignent à droite, contre les noms. */
const LABEL_WIDTH = 158;

/** Ce qui se lit au-dessus des portraits (« un film de… »), et ce qui suit. */
export function splitBilling(groups: CrewGroupModel[]): { lead: CrewGroupModel[]; rest: CrewGroupModel[] } {
  return { lead: groups.filter((group) => group.lead), rest: groups.filter((group) => !group.lead) };
}

export const Billing = memo(function Billing({ groups }: { groups: CrewGroupModel[] }) {
  const { ink, ink3 } = useSkin();
  if (groups.length === 0) return null;
  return (
    <View style={styles.bill}>
      {groups.map((group) => (
        <View key={group.key} style={styles.line}>
          <Text style={[styles.label, { color: ink3 }]} numberOfLines={1}>{group.label}</Text>
          <Text style={[styles.names, { color: ink }]} numberOfLines={1}>{group.names.slice(0, NAMES_MAX).join(BETWEEN)}</Text>
        </View>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  bill: { paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x },
  line: { flexDirection: "row", alignItems: "baseline", gap: 22, height: 70 },
  label: { ...fonts.text[500], fontSize: 28, width: LABEL_WIDTH, textAlign: "right" },
  names: { ...fonts.displayMid, fontSize: 56, lineHeight: 68, flexShrink: 1 },
});
