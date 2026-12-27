/** LICENCES : ce qu'embarque l'app sur ce système, sous quelle licence, et chaque texte en entier, lisible sans réseau. */
import { useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { componentsFor, componentsUnder, LICENSE_TEXT_TITLES, licenseTextsFor } from "@tentacle-tv/shared/licenses";
import { Caption, Panel, Row, Tag, Txt } from "@/kit";
import { MePage } from "../parts/Page";
import { LICENSE_PLATFORM } from "./licensePlatform";

export function LicensesScreen() {
  const { t } = useTranslation(["about", "mueSettings"]);
  const router = useRouter();
  const components = useMemo(() => componentsFor(LICENSE_PLATFORM), []);
  const texts = useMemo(() => licenseTextsFor(LICENSE_PLATFORM).map((id) => ({ id, count: componentsUnder(LICENSE_PLATFORM, id).length })), []);
  return (
    <MePage title={t("licensesTitle")} lead={t("licensesIntro")} from={t("mueSettings:credits.title")}>
      <Caption>{t("licenseTextsTitle")}</Caption>
      <Panel>
        {texts.map(({ id, count }) => (
          <Row key={id} title={LICENSE_TEXT_TITLES[id]} note={count > 0 ? t("licenseUsedBy", { count }) : t("licenseTentacle")} onPress={() => router.push({ pathname: "/license-text", params: { id } })} />
        ))}
      </Panel>
      <Caption>{t("thirdPartyTitle")}</Caption>
      <Panel>
        {components.map((one) => (
          <View key={`${one.name}-${one.version ?? ""}`} style={st.component}>
            <View style={st.head}>
              <Txt kind="row" style={st.grow}>{[one.name, one.version].filter(Boolean).join(" ")}</Txt>
              <Tag style={st.licence}>{one.license}</Tag>
            </View>
            {one.notice ? <Txt kind="note" tone="ink3">{one.notice}</Txt> : null}
            {one.note ? <Txt kind="note" tone="ink3">{one.note}</Txt> : null}
            <Txt kind="note" tone="ink3" selectable>{one.source}</Txt>
          </View>
        ))}
      </Panel>
    </MePage>
  );
}

const st = StyleSheet.create({ component: { paddingVertical: 14, gap: 4 }, head: { flexDirection: "row", alignItems: "center", gap: 10 }, grow: { flex: 1 }, licence: { maxWidth: "50%" } });
