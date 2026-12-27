/** À PROPOS : la pieuvre, ce qu'est Tentacle, sa version, et le chemin vers le reste. */
import { Linking, StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { TentacleLogo } from "@/components/TentacleLogo";
import { GiantTitle, Icon, Panel, Row, Txt, useContentWidth, useKitSize } from "@/kit";
import { APP_BUILD, APP_VERSION } from "../appVersion";
import { MePage } from "../parts/Page";
import { PRIVACY_POLICY_URL } from "../settings/HelpSection";

export function AboutScreen() {
  const { t } = useTranslation(["mueSettings", "about", "settingsMobile", "profile"]);
  const { pad, wide } = useKitSize();
  return (
    <MePage title={t("about:title")} bare wide from={t("settingsMobile:sections.help")}>
      <View style={wide ? st.beside : null}>
        <View style={wide ? st.art : st.above} accessibilityElementsHidden importantForAccessibility="no-hide-descendants"><TentacleLogo size={pad ? 300 : 170} /></View>
        <Words wide={wide} />
      </View>
    </MePage>
  );
}

function Words({ wide }: { wide: boolean }) {
  const { t } = useTranslation(["mueSettings", "about", "settingsMobile", "profile"]);
  const router = useRouter();
  const width = Math.min(useContentWidth() * (wide ? 0.54 : 1), 560);
  return (
    <View style={{ width }}>
      <GiantTitle size="page" width={width}>Tentacle TV</GiantTitle>
      <Txt tone="ink2" style={st.lead}>{t("about.lead")}</Txt>
      <Panel>
        <Row title={t("settingsMobile:me.version")} value={APP_BUILD ? `${APP_VERSION} (${APP_BUILD})` : APP_VERSION} />
        <Row title={t("about:license")} value="AGPL 3.0" />
        <Row title={t("settingsMobile:me.news")} onPress={() => router.push("/whats-new")} />
        <Row title={t("about.credits")} onPress={() => router.push("/credits")} />
        <Row title={t("profile:privacyPolicy")} plain right={<Icon name="arrow_square_out-regular" size={16} tone="ink3" />} onPress={() => void Linking.openURL(PRIVACY_POLICY_URL)} />
      </Panel>
      <Txt kind="note" tone="ink3" style={st.contact}>{t("settingsMobile:me.contact")}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  above: { alignItems: "center", marginBottom: 14 },
  beside: { flexDirection: "row-reverse", alignItems: "center", justifyContent: "space-between", paddingTop: 30 },
  art: { flex: 1, alignItems: "center" },
  lead: { marginTop: 12, marginBottom: 18 },
  contact: { marginTop: 16, marginHorizontal: 4 },
});
