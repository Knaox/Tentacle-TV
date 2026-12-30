import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { NAV_SETTINGS_APPLY_KEY, NAV_SETTINGS_RESET_KEY, navSettingsRowKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { ListRow } from "../../list/ListRow";
import { useRemoteHints } from "../../remote/remoteHints";
import { PanelTitle } from "./settingsParts";
import type { NavigationSettingsEntry, SettingsNavigation } from "./settingsTypes";

/**
 * Navigation : ce que montre la barre de gauche, et dans quel ordre. Toutes les
 * entrées organisables sont là, masquées comprises, dans l'ordre de la barre :
 * OK montre ou masque (la coche), maintenir OK soulève — HAUT / BAS déplacent,
 * OK pose, Retour annule. Dessous, « Appliquer à d'autres profils » (le
 * propriétaire d'une famille dont d'autres profils vivent sur cette TV) et
 * « Ordre par défaut ». « Tout afficher » est au menu de la barre elle-même
 * (maintenir OK sur une entrée).
 *
 * Les lignes sont rendues par POSITION (`settings:nav:<case>`) : une entrée
 * déplacée change de case, pas de cible. Ce que fait OK : tv-core
 * `navSettingsPress`.
 */
export interface NavigationPanelProps {
  navigation: SettingsNavigation;
  /** OK : montrer, masquer, ou poser l'entrée soulevée. */
  onPressEntry?: (key: string) => void;
  /** OK maintenu : soulever. */
  onHoldEntry?: (key: string) => void;
  onResetOrder?: () => void;
  onApplyToProfiles?: () => void;
}

export const NavigationPanel = memo(function NavigationPanel({ navigation, onPressEntry, onHoldEntry, onResetOrder, onApplyToProfiles }: NavigationPanelProps) {
  const { t } = useTranslation("settingsTv");
  const { entries, movingKey } = navigation;
  return (
    <>
      <PanelTitle title={t("tabs.navigation")} lead={t("navigation.lead")} gap={14} />
      <View style={styles.list}>
        {entries.map((entry, index) => (
          <EntryRow key={`slot:${index}`} index={index} entry={entry} moving={entry.key === movingKey} onPress={onPressEntry} onHold={onHoldEntry} />
        ))}
      </View>
      <View style={styles.actions}>
        {onApplyToProfiles ? <PillButton label={t("navigation.apply")} focusKey={NAV_SETTINGS_APPLY_KEY} onPress={onApplyToProfiles} /> : null}
        <PillButton label={t("navigation.resetOrder")} focusKey={NAV_SETTINGS_RESET_KEY} onPress={onResetOrder} />
      </View>
    </>
  );
});

const EntryRow = memo(function EntryRow({ index, entry, moving, onPress, onHold }: {
  index: number;
  entry: NavigationSettingsEntry;
  moving: boolean;
  onPress?: (key: string) => void;
  onHold?: (key: string) => void;
}) {
  const { t } = useTranslation(["settingsTv", "preferences"]);
  const hints = useRemoteHints();
  return (
    <ListRow
      focusKey={navSettingsRowKey(index)}
      icon={moving ? "moveVertical" : entry.icon}
      title={entry.label}
      selected={moving}
      // Soulevée, la ligne dit quoi faire à la place de sa coche.
      value={moving ? t(hints.navigationMoving) : undefined}
      checked={moving ? undefined : !entry.hidden}
      accessibilityLabel={`${index + 1}. ${entry.label}, ${t(entry.hidden ? "navigation.hidden" : "navigation.shown")}`}
      onPress={onPress ? () => onPress(entry.key) : undefined}
      onLongPress={onHold ? () => onHold(entry.key) : undefined}
    />
  );
});

const styles = StyleSheet.create({
  list: { marginTop: 26 },
  actions: { flexDirection: "row", gap: 16, marginTop: 30, marginHorizontal: 26 },
});
