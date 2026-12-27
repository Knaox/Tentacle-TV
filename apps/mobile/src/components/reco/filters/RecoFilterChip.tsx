import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Press, Txt, reach, useSkin } from "@/kit";
import { useRecoFilters } from "./useRecoFilters";

/** À côté du titre de la première rangée recommandée de l'accueil : les plateformes choisies, et la croix qui les retire. */
export const RecoFilterChip = memo(function RecoFilterChip() {
  const { t } = useTranslation();
  const { styles } = useSkin();
  const { filters, toggle } = useRecoFilters();
  if (!filters || filters.activeCount === 0) return null;
  const names = filters.platforms.filter(({ active }) => active).map(({ label }) => label).join(", ");
  return (
    <Press label={`${t("reco:homeFilterRemove")} : ${names}`} onPress={() => void toggle(null)} hitSlop={reach(34)}>
      <Animated.View style={[st.chip, styles.fill.fill]}>
        <Txt kind="chip" tone="ink2" lines={1} style={st.names}>{names}</Txt>
        <Icon name="x-bold" size={13} tone="ink2" />
      </Animated.View>
    </Press>
  );
});

const st = StyleSheet.create({
  chip: { flexDirection: "row", alignItems: "center", gap: 7, height: 34, paddingHorizontal: 13, borderRadius: 17 },
  names: { maxWidth: 150 },
});
