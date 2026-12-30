import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { FOCUS_INK_SOFT, type SkinColors } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { colors, fonts } from "../theme/tokens";
import type { ArrivalState } from "./arrivalTypes";
import type { RequestItemModel } from "./requestTypes";

/**
 * Où en est une demande, à droite de sa ligne : le mot de son état, ou, pour
 * un titre qui arrive, son avancement À L'INSTANT — le même que le camembert
 * de son affiche (`percent`, projeté par la ligne). Jamais la couleur seule :
 * chaque état a son signe sur l'affiche ET son mot ici.
 */

function stateColor(state: ArrivalState, skin: SkinColors): string {
  if (state === "blocked") return colors.warningFg;
  if (state === "arrived") return colors.successFg;
  return state === "pending" ? skin.ink2 : skin.key;
}

export const RequestStateLine = memo(function RequestStateLine({
  item,
  percent,
  focused,
}: {
  item: RequestItemModel;
  percent: number | null;
  focused: boolean;
}) {
  const { t } = useTranslation();
  const skin = useSkin();
  const state = item.arrival.state;
  const value = state === "arriving" && percent !== null ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : item.stateLabel;
  return (
    <Text style={[styles.value, { color: focused ? FOCUS_INK_SOFT : stateColor(state, skin) }]} numberOfLines={1}>
      {value}
    </Text>
  );
});

const styles = StyleSheet.create({
  value: { ...fonts.text[600], fontSize: 25, fontVariant: ["tabular-nums"], flexShrink: 0 },
});
