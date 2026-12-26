import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeOut } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Press, Txt, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";

/** La hauteur du pied, sans le bord bas du téléphone. */
export const WHO_FOOT = 58;

/** « Ne plus proposer au démarrage », au pied des visages : une bande à elle, jamais posée sur quelqu'un. */
export const WhoFoot = memo(function WhoFoot({ checked, onToggle, bottom }: { checked: boolean; onToggle: () => void; bottom: number }) {
  const { t } = useTranslation("familyMobile");
  const { styles } = useSkin();
  return (
    <Animated.View exiting={FadeOut.duration(120)} style={[st.foot, { height: WHO_FOOT + bottom, paddingBottom: bottom }]}>
      <Press
        testID="who-stay" role="checkbox" label={t("launch.stay")} hint={t("launch.stayHint")} state={{ checked }} scale={0.98}
        onPress={() => { haptic("select"); onToggle(); }} style={st.row}
      >
        <View style={st.box}>
          <Animated.View style={[StyleSheet.absoluteFill, st.round, checked ? styles.fill.key : styles.fill.fill2]} />
          {checked ? <Icon name="check-bold" size={14} tone="onKey" /> : null}
        </View>
        <Txt kind="button" lines={1}>{t("launch.stay")}</Txt>
      </Press>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, alignItems: "center", justifyContent: "center" },
  row: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 44, paddingHorizontal: 16 },
  box: { width: 24, height: 24, alignItems: "center", justifyContent: "center" },
  round: { borderRadius: 8 },
});
