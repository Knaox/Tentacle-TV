import { useTranslation } from "react-i18next";

import { PairTvSection } from "@/components/pair/PairTvSection";
import { QuickConnectEntry } from "@/quickConnect/QuickConnectEntry";
import { PairedDevicesSection } from "@/components/profile";
import { SettingsScaffold } from "./SettingsScaffold";

/**
 * « TV et appareils » : la connexion rapide (viser le QR d'un appareil, S1205), puis le jumelage d'une TV — les cases du code
 * tout de suite, sans écran de plus —, puis la liste des appareils jumelés
 * et leur révocation. Plein écran sur téléphone, colonne de détail sur
 * tablette (`DevicesPane`).
 */
export function DevicesScreen() {
  const { t } = useTranslation("settingsMobile");
  return (
    <SettingsScaffold title={t("sections.tv")}>
      <DevicesPane />
    </SettingsScaffold>
  );
}

export function DevicesPane() {
  return (
    <>
      <QuickConnectEntry />
      <PairTvSection />
      <PairedDevicesSection />
    </>
  );
}
