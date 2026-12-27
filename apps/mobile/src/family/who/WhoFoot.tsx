import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeOut } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { CheckRow } from "../CheckRow";

/** La hauteur du pied, sans le bord bas du téléphone. */
export const WHO_FOOT = 58;

/** « Ne plus proposer au démarrage », au pied des visages : une bande à elle, jamais posée sur quelqu'un. */
export const WhoFoot = memo(function WhoFoot({ checked, onToggle, bottom }: { checked: boolean; onToggle: () => void; bottom: number }) {
  const { t } = useTranslation("familyMobile");
  return (
    <Animated.View exiting={FadeOut.duration(120)} style={[st.foot, { height: WHO_FOOT + bottom, paddingBottom: bottom }]}>
      <CheckRow testID="who-stay" label={t("launch.stay")} hint={t("launch.stayHint")} checked={checked} onToggle={onToggle} lines={1} style={st.row} />
    </Animated.View>
  );
});

const st = StyleSheet.create({
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, alignItems: "center", justifyContent: "center" },
  row: { paddingHorizontal: 16 },
});
