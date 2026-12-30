import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { BrandMark } from "../../brand/BrandMark";
import { hostOf, InfoLine, PanelBody, PanelTitle } from "./settingsParts";
import type { SettingsAbout } from "./settingsTypes";

/**
 * À propos : la mascotte, ce qu'est l'application, et ce qu'on vient lire quand
 * quelque chose ne va pas — le serveur, l'appareil, la licence, la version.
 * RIEN n'y est focalisable : la page n'agit pas, elle tient tout entière à
 * l'écran. Les textes de licence, et ce qu'exige celle de PrismCore, sont dans
 * la rubrique suivante.
 */
export const AboutPanel = memo(function AboutPanel({ about }: { about: SettingsAbout }) {
  const { t } = useTranslation("settingsTv");
  return (
    <PanelBody>
      <View style={styles.mark}><BrandMark size={MARK} /></View>
      <PanelTitle title="Tentacle TV" lead={t("about.lead")} gap={10} leadWidth={LEAD_WIDTH} />
      <View style={styles.gap} />
      <InfoLine label={t("about.server")} value={hostOf(about.serverUrl)} />
      <InfoLine label={t("about.device")} value={about.deviceLabel} />
      <InfoLine label={t("about.license")} value="AGPL 3.0" />
      <InfoLine label={t("about.version")} value={about.version} />
    </PanelBody>
  );
});

const MARK = 300;
/** 46 caractères de Figtree 28 (`max-width: 46ch`). */
export const LEAD_WIDTH = 824;

const styles = StyleSheet.create({
  mark: { width: MARK, height: MARK, marginHorizontal: 26, marginBottom: 20 },
  /** 30 après la phrase, au lieu des 26 d'une page de lignes. */
  gap: { height: 4 },
});
