import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoPlatform } from "@tentacle-tv/core/generated/DiscoveryRecoPlatform";
import { Button, Icon, Press, Title, Txt, useSkin } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useRecoFilters } from "./useRecoFilters";

interface RecoFilterSheetProps {
  visible: boolean;
  onClose: () => void;
}

/** « Filtres » : les plateformes de la région. Chaque appui s'enregistre aussitôt, la page se relit derrière la feuille. */
export function RecoFilterSheet({ visible, onClose }: RecoFilterSheetProps) {
  const { t } = useTranslation();
  const { filters, toggle } = useRecoFilters(visible);
  return (
    <Sheet visible={visible} onClose={onClose}>
      <SheetScroll>
        <Title size="section" style={st.title}>{t("reco:filtersPlatformsLabel")}</Title>
        <View style={st.grid} accessibilityRole="list">
          {filters?.platforms.map((platform) => <PlatformCell key={platform.key} platform={platform} onToggle={toggle} />)}
        </View>
        <Button wide disabled={!filters || filters.activeCount === 0} onPress={() => void toggle(null)}>{t("reco:providersAll")}</Button>
      </SheetScroll>
    </Sheet>
  );
}

const PlatformCell = memo(function PlatformCell({ platform, onToggle }: { platform: DiscoveryRecoPlatform; onToggle: (platform: DiscoveryRecoPlatform) => unknown }) {
  const { styles } = useSkin();
  const { active, label, logoUrl } = platform;
  return (
    <Press role="checkbox" state={{ checked: active }} label={label} onPress={() => void onToggle(platform)} style={st.cell}>
      <Animated.View key={String(active)} style={[st.face, active ? styles.fill.soft : styles.fill.fill]}>
        {logoUrl
          ? <Image source={logoUrl} style={st.logo} contentFit="cover" accessible={false} />
          : <Animated.View style={[st.logo, st.initial, styles.fill.fill2]}><Txt kind="strong">{label.charAt(0)}</Txt></Animated.View>}
        <Txt kind="chip" tone={active ? "ink" : "ink2"} lines={2} style={st.label}>{label}</Txt>
        {active ? <Icon name="check-bold" size={15} tone="key" /> : null}
      </Animated.View>
    </Press>
  );
});

const st = StyleSheet.create({
  title: { marginBottom: 14 },
  grid: { flexDirection: "row", flexWrap: "wrap", gap: 10, marginBottom: 18 },
  cell: { width: "48%", flexGrow: 1 },
  face: { flexDirection: "row", alignItems: "center", gap: 11, minHeight: 56, padding: 9, borderRadius: 16 },
  logo: { width: 38, height: 38, borderRadius: 10 },
  initial: { alignItems: "center", justifyContent: "center" },
  label: { flex: 1 },
});
