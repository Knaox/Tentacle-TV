import { memo } from "react";
import { useTranslation } from "react-i18next";
import { settingChoices, type ChoiceSource } from "./settingsChoices";
import { PanelBody, PanelTitle, ValueRow } from "./settingsParts";
import { ToggleRow } from "./ToggleRow";
import type { SettingKey, SwitchKey } from "./settingsTypes";

/**
 * Accueil : la source du bandeau principal et « Tendances actuelles », réglages
 * du COMPTE — absents tant que le serveur ne les a pas dits —, puis la taille
 * des cartes de ce téléviseur. Ce que fait OK sur une source, dont « Un titre
 * choisi » : tv-core `hero/heroSourceSettings.ts` ; la phrase de la ligne dit
 * alors le titre à l'affiche, ou qu'il manque un favori.
 */
export const HomePanel = memo(function HomePanel({ source, onOpen, onToggle }: {
  source: ChoiceSource;
  onOpen?: (setting: SettingKey) => void;
  onToggle?: (setting: SwitchKey, next: boolean) => void;
}) {
  const { t } = useTranslation(["settingsTv", "preferences"]);
  const { home } = source;
  const heroNote = home?.noFavorites
    ? t("home.heroNoFavorites")
    : home?.current === "fixed" && home.fixedTitle ? t("home.heroFixedNote", { title: home.fixedTitle }) : t("home.heroNote");
  return (
    <PanelBody>
      <PanelTitle title={t("tabs.home")} />
      <ValueRow setting="hero" title={t("home.hero")} note={heroNote} list={settingChoices("hero", source, t)} onOpen={onOpen} />
      {home?.trendingNow !== undefined ? (
        <ToggleRow setting="trendingNow" title={t("home.trending")} note={t("home.trendingNote")} value={home.trendingNow} onToggle={onToggle} />
      ) : null}
      <ValueRow setting="cardSize" title={t("home.cardSize")} list={settingChoices("cardSize", source, t)} onOpen={onOpen} />
    </PanelBody>
  );
});
