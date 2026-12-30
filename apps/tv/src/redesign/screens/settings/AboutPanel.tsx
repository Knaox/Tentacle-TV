import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { BrandMark } from "../../brand/BrandMark";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { InfoLine } from "./settingsParts";
import type { SettingsAbout } from "./settingsTypes";

/**
 * À propos — ce qu'on vient lire quand quelque chose ne va pas : la version,
 * le serveur, le compte, l'appareil ; puis ce que fait l'application, la
 * licence (la mention qu'exige l'exception App Store de PrismCore) et le
 * copyright. RIEN n'y est focalisable : la page n'agit pas, l'onglet la
 * porte — elle tient donc tout entière à l'écran, sans défiler.
 */

const FEATURE_KEYS = ["featurePlayer", "featureResume", "featureRequests", "featureAdaptive", "featureNotifications"] as const;

export const AboutPanel = memo(function AboutPanel({ about }: { about: SettingsAbout }) {
  const { t } = useTranslation(["about", "pairing"]);
  const skin = useSkin();
  const label = [styles.label, { color: skin.ink3 }];
  const body = [styles.body, { color: skin.ink2 }];
  return (
    <View>
      <View style={styles.identity}>
        <BrandMark size={160} />
        <View style={styles.names}>
          <Text style={[text.d1, { color: skin.ink }]} numberOfLines={1}>Tentacle TV</Text>
          <Text style={[styles.version, { color: skin.ink2 }]}>{t("about:version", { version: about.version })}</Text>
        </View>
      </View>
      <InfoLine compact label={t("pairing:tvServeur")} value={about.serverUrl} />
      <InfoLine compact label={t("pairing:tvCompteJumele")} value={about.userName} />
      <InfoLine compact label={t("pairing:tvPlateforme")} value={about.deviceLabel} />
      <View style={styles.texts}>
        <Text style={body}>{t("about:description")}</Text>
        <Text style={label}>{t("about:features")}</Text>
        <Text style={body}>{FEATURE_KEYS.map((key) => t(`about:${key}`)).join("  ·  ")}</Text>
        <Text style={label}>{t("about:license")}</Text>
        <Text style={[styles.small, { color: skin.ink3 }]}>{t("about:licenseTextTv")}</Text>
        <Text style={[styles.small, { color: skin.ink3 }]}>{t("about:copyright", { version: about.version, year: about.year })}</Text>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  identity: { flexDirection: "row", alignItems: "center", gap: 34, marginHorizontal: 26, marginBottom: 14 },
  names: { flex: 1, gap: 10 },
  version: { ...fonts.medium, fontSize: 28, lineHeight: 38 },
  texts: { marginHorizontal: 26, marginTop: 14, gap: 8 },
  label: { ...fonts.semibold, fontSize: 23, lineHeight: 30, marginTop: 10 },
  body: { ...fonts.medium, fontSize: 24, lineHeight: 32 },
  small: { ...fonts.medium, fontSize: 22, lineHeight: 28 },
});
