/** AIDE ET À PROPOS. */
import { Linking } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Icon, Panel, Row } from "@/kit";
import type { SectionProps } from "./SectionBody";

export const PRIVACY_POLICY_URL = "https://github.com/Knaox/Tentacle-TV/blob/main/PRIVACY.md";

export function HelpSection({ has }: SectionProps) {
  const { t } = useTranslation(["profile", "mueSettings", "settingsMobile"]);
  const router = useRouter();
  return (
    <Panel>
      {has("support") ? <Row title={t("profile:support")} note={t("settingsMobile:me.supportNote")} icon="lifebuoy-regular" onPress={() => router.push("/support")} /> : null}
      {has("about") ? <Row title={t("profile:about")} icon="info-regular" onPress={() => router.push("/about")} /> : null}
      <Row title={t("mueSettings:about.credits")} icon="file_text-regular" onPress={() => router.push("/credits")} />
      {has("privacyPolicy") ? (
        <Row title={t("profile:privacyPolicy")} icon="shield_check-regular" plain right={<Icon name="arrow_square_out-regular" size={16} tone="ink3" />} onPress={() => void Linking.openURL(PRIVACY_POLICY_URL)} />
      ) : null}
    </Panel>
  );
}
