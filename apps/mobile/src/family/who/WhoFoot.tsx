import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeOut } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, useKitSize, useSkin } from "@/kit";
import { CheckRow } from "../CheckRow";
import { whoFootHeight } from "./bands";

interface WhoFootProps {
  /** « Ne plus proposer au démarrage » ; `null` : la question ne se pose pas ici. */
  checked: boolean | null;
  onToggle: () => void;
  onManage?: () => void;
  bottom: number;
}

/**
 * Le pied des visages : gérer les profils, ne plus demander à l'ouverture. Une bande à eux, PLEINE : à sept profils, les visages défilent dessous. Jamais posée sur quelqu'un : en rond
 * pâle dans un coin, « Gérer » se perdait sur l'image et couvrait le premier nom.
 */
export const WhoFoot = memo(function WhoFoot({ checked, onToggle, onManage, bottom }: WhoFootProps) {
  const { t } = useTranslation(["familyMobile", "profilePicker"]);
  const { pad } = useKitSize();
  const { styles } = useSkin();
  const height = whoFootHeight({ asks: checked !== null, manages: !!onManage, pad });
  return (
    <Animated.View exiting={FadeOut.duration(120)} style={[st.foot, pad ? st.across : st.stacked, { height: height + bottom, paddingBottom: bottom }, styles.fill.stage]}>
      {onManage ? <Button icon="user_gear-regular" size={pad ? "normal" : "small"} onPress={onManage} testID="who-manage" style={pad ? undefined : st.manage}>{t("profilePicker:manageProfiles")}</Button> : null}
      {checked !== null ? <CheckRow testID="who-stay" label={t("familyMobile:launch.stay")} hint={t("familyMobile:launch.stayHint")} checked={checked} onToggle={onToggle} lines={1} style={st.row} /> : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, alignItems: "center", justifyContent: "center" },
  stacked: { gap: 2, paddingTop: 6 },
  across: { flexDirection: "row", gap: 22 },
  manage: { height: 42, borderRadius: 21, paddingHorizontal: 20 },
  row: { paddingHorizontal: 16 },
});
