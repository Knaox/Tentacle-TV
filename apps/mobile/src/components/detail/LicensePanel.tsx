import { memo } from "react";
import { Linking, StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import type { MediaResolvedLicense } from "@tentacle-tv/core/generated/MediaResolvedLicense";
import { Panel, Row, Section, Txt } from "@/kit";

const ROLES: Record<string, string> = {
  Director: "licenseDirector", Producer: "licenseProducer", "Executive Producer": "licenseExecutiveProducer", "Concept Art": "licenseConceptArt", Studio: "licenseStudio",
};
const visit = (url: string) => () => { void Linking.openURL(url).catch(() => undefined); };

/** Un film ouvert : sa licence, ceux qu'elle demande de citer, sa source. Obligatoire partout où on le montre. */
export const LicensePanel = memo(function LicensePanel({ license: { license, attribution, modifications } }: { license: MediaResolvedLicense }) {
  const { t } = useTranslation(["titleMobile", "media"]);
  const roleOf = (role: string) => (ROLES[role] ? (t as (key: string) => string)(`media:${ROLES[role]}`) : role);
  return (
    <Section title={t("license")}>
      <Panel>
        <Row title={license.fullName} onPress={visit(license.url)} />
        {attribution.creators.map(({ role, name, url }) => <Row key={`${role}${name}`} title={roleOf(role)} value={name} onPress={url ? visit(url) : undefined} />)}
        {attribution.sourceUrl ? <Row title={t("licenseSource")} value={attribution.sourceName || undefined} onPress={visit(attribution.sourceUrl)} /> : null}
        {modifications ? <Row title={t("media:licenseModifications")} note={modifications} /> : null}
      </Panel>
      {attribution.copyrightNotice ? <Txt kind="note" tone="ink3" style={st.notice}>{attribution.copyrightNotice}</Txt> : null}
    </Section>
  );
});

const st = StyleSheet.create({ notice: { marginTop: 10 } });
