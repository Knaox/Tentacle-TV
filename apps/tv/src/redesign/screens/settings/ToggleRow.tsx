import { memo } from "react";
import { useTranslation } from "react-i18next";
import { settingsRowKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import type { SwitchKey } from "./settingsTypes";

/**
 * Un réglage oui/non : LA ligne, OK bascule. À droite l'état en toutes lettres
 * — « Activé », à la couleur vive : à 3 m, la position d'un pouce ne suffit pas
 * à dire où on en est.
 */
export const ToggleRow = memo(function ToggleRow({ setting, title, note, value, onToggle }: {
  setting: SwitchKey;
  title: string;
  note?: string;
  value: boolean;
  onToggle?: (setting: SwitchKey, next: boolean) => void;
}) {
  const { t } = useTranslation("settingsTv");
  const state = t(value ? "on" : "off");
  return (
    <ListRow
      focusKey={settingsRowKey(setting)}
      title={title}
      note={note}
      value={state}
      valueActive={value}
      accessibilityLabel={`${title}, ${state}`}
      onPress={onToggle ? () => onToggle(setting, !value) : undefined}
    />
  );
});
