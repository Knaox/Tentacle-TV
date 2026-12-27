import { memo, useCallback, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { Glass, RoundButton, Segmented, useGutters, useKitSize } from "@/kit";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";
import { useRecoFilters } from "../filters/useRecoFilters";
import { setForYou, useForYou, type ForYouSection } from "./forYouStore";

/** En haut de l'onglet : « Pour vous | Affiner », et les plateformes en face. Fixe : la page défile dessous. */
export const ForYouHeader = memo(function ForYouHeader() {
  const { t } = useTranslation();
  const safe = useSafeAreaInsets();
  const { pad } = useKitSize();
  const gutters = useGutters();
  const { section, filterable } = useForYou();
  const refines = useCoreFeature("discovery.refine");
  const { filters } = useRecoFilters(filterable);
  const height = headerFootprint(safe.top, pad) + (pad ? HEADER.height : 0);
  const change = useCallback((next: ForYouSection) => setForYou({ section: next }), []);
  const openFilters = useCallback(() => setForYou({ filtersOpen: true }), []);
  const options = useMemo(() => [
    { key: "forYou" as const, label: t("swipe:sectionForYou") }, { key: "refine" as const, label: t("swipe:sectionRefine") },
  ], [t]);
  const active = filters?.activeCount ?? 0;
  return (
    <View pointerEvents="box-none" style={[st.wrap, { height, paddingLeft: pad ? gutters.left : 16, paddingRight: pad ? gutters.right : 16 }]}>
      <View pointerEvents="box-none" style={st.row}>
        {refines ? (
          <View style={st.sections}>
            <Glass radius={HEADER.height / 2} />
            <Segmented options={options} value={section} onChange={change} label={t("swipe:sectionsLabel")} style={st.bare} />
          </View>
        ) : null}
        <View style={st.grow} pointerEvents="none" />
        {section === "forYou" && filterable ? (
          <RoundButton
            kind="glass" size={HEADER.height} icon="sliders_horizontal-regular" dot={active > 0} onPress={openFilters}
            label={active > 0 ? `${t("reco:providersFilterAria")}, ${active}` : t("reco:providersFilterAria")}
          />
        ) : null}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  wrap: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20, justifyContent: "flex-end", paddingBottom: HEADER.foot },
  row: { flexDirection: "row", alignItems: "center" },
  sections: { width: 218, height: HEADER.height, borderRadius: HEADER.height / 2, justifyContent: "center" },
  // Le verre est derrière : le rail du sélecteur n'a pas de fond à lui.
  bare: { height: HEADER.height },
  grow: { flex: 1 },
});
