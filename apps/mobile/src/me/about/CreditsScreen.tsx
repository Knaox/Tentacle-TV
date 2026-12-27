/** GÉNÉRIQUE : avec quoi Tentacle est fait, comme à la fin d'un film ; puis qui fait quoi, sa licence, et la source de cette version. */
import { Linking, StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { tentacleSourceUrl } from "@tentacle-tv/shared/licenses";
import { Caption, Panel, Row, Txt } from "@/kit";
import { APP_VERSION } from "../appVersion";
import { MePage } from "../parts/Page";
import { Bill } from "./Bill";
import { LICENSE_PLATFORM } from "./licensePlatform";

/** Les noms du générique, par rôle. */
const BILL = [
  { role: "interface", names: ["React Native", "Expo"] },
  { role: "player", names: ["mpv", "FFmpeg"] },
  { role: "language", names: ["Rust", "TypeScript"] },
  { role: "media", names: ["Jellyfin"] },
  { role: "icons", names: ["Phosphor"] },
  { role: "letters", names: ["Bricolage Grotesque", "Figtree"] },
  { role: "thanks", names: ["Fastify", "SQLite", "Streamyfin"] },
] as const;

/** Qui fait quoi : ce qu'embarque ou emploie l'app du téléphone. */
const STACK = [
  ["React Native", "techReactNative"], ["Expo", "techExpo"], ["TypeScript", "techTypeScript"], ["TanStack Query", "techTanStackQuery"], ["Fastify", "techFastify"],
  ["Chromium Embedded Framework", "techCef"], ["mpv / libmpv", "techMpvMobile"], ["MPVKit", "techMpvkit"], ["FFmpeg", "techFFmpeg"], ["libass", "techLibass"], ["libplacebo", "techLibplacebo"],
  ["dav1d", "techDav1d"], ["Streamyfin", "techStreamyfin"], ["libmpv-android", "techLibmpvAndroid"], ["Jellyfin Media3 FFmpeg", "techMedia3Ffmpeg"],
] as const;

export function CreditsScreen() {
  const { t } = useTranslation(["about", "mueSettings", "settingsMobile"]);
  const router = useRouter();
  const source = tentacleSourceUrl(LICENSE_PLATFORM, APP_VERSION);
  return (
    <MePage title={t("mueSettings:credits.title")} from={t("settingsMobile:sections.help")}>
      <Bill rows={BILL.map(({ role, names }) => ({ role: t(`mueSettings:credits.${role}`), names }))} />
      <Panel>
        <Row title={t("licensesTitle")} note={t("settingsMobile:me.licensesNote")} onPress={() => router.push("/licenses")} />
        <Row title={t("sourceCode")} note={source.replace("https://", "")} plain onPress={() => void Linking.openURL(source)} />
      </Panel>
      <Txt kind="note" tone="ink3" style={st.legal}>{t("tentacleLicense", { version: APP_VERSION })}</Txt>
      <Caption>{t("mueSettings:credits.details")}</Caption>
      <Panel>{STACK.map(([name, key]) => <Row key={name} title={name} note={t(key)} />)}</Panel>
      <Caption>{t("compatibleServices")}</Caption>
      <Panel><Row title="Jellyfin" note={t("serviceJellyfin")} /></Panel>
      <Txt kind="note" tone="ink3" style={st.legal}>{t("licenseTextMobile")}</Txt>
      <Txt kind="note" tone="ink3" style={st.legal}>{t("creditsDisclaimer")}</Txt>
    </MePage>
  );
}

const st = StyleSheet.create({ legal: { marginTop: 14, marginHorizontal: 4 } });
