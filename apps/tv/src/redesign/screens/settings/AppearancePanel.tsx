import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { Skin } from "@tentacle-tv/theme";
import { useLiquidGlassEnabled } from "../../glass/liquidGlassMode";
import { settingChoices, type ChoiceSource } from "./settingsChoices";
import { GroupTitle, LINES_WIDTH, PanelTitle, ValueRow } from "./settingsParts";
import { ThemePicker } from "./ThemePicker";
import { ToggleRow } from "./ToggleRow";
import type { SettingKey, SwitchKey } from "./settingsTypes";

/**
 * Apparence : le thème du profil (huit vignettes : OK l'applique, tout l'écran
 * change aussitôt), ce qui se passe quand un film est à l'écran, puis ce que
 * sait faire l'appareil — Liquid Glass sur Apple TV, le mode Lite sur Android
 * TV —, et le son au démarrage là où l'ouverture existe.
 */
const FILM_NOTES = { keep: "appearance.filmKeep", blend: "appearance.filmBlend", take: "appearance.filmTake" } as const;

export const AppearancePanel = memo(function AppearancePanel({ source, liquidGlass = true, bootSound, onOpen, onToggle, onSelectTheme }: {
  source: ChoiceSource;
  /** Faux : pas de réglage Liquid Glass (Android TV). */
  liquidGlass?: boolean;
  /** « Son au démarrage » ; absent : cette TV n'a pas d'ouverture. */
  bootSound?: boolean;
  onOpen?: (setting: SettingKey) => void;
  onToggle?: (setting: SwitchKey, next: boolean) => void;
  onSelectTheme?: (theme: Skin) => void;
}) {
  const { t } = useTranslation(["settingsTv", "preferences", "mue"]);
  const liquid = useLiquidGlassEnabled();
  return (
    <>
      <PanelTitle title={t("tabs.appearance")} gap={20} />
      <GroupTitle title={t("appearance.theme")} />
      <ThemePicker onSelect={onSelectTheme} />
      <View style={styles.lines}>
        <ValueRow setting="filmMode" title={t("appearance.film")} note={t(FILM_NOTES[source.filmMode])} list={settingChoices("filmMode", source, t)} onOpen={onOpen} />
        {liquidGlass ? (
          <ToggleRow setting="liquidGlass" title={t("appearance.liquidGlass")} note={t("appearance.liquidGlassNote")} value={liquid} onToggle={onToggle} />
        ) : null}
        <ValueRow setting="lite" title={t("appearance.lite")} note={t("appearance.liteNote")} list={settingChoices("lite", source, t)} onOpen={onOpen} />
        {bootSound !== undefined ? <ToggleRow setting="bootSound" title={t("appearance.bootSound")} value={bootSound} onToggle={onToggle} /> : null}
      </View>
    </>
  );
});

const styles = StyleSheet.create({
  lines: { width: LINES_WIDTH, marginTop: 18 },
});
