import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { settingsTabKey } from "@tentacle-tv/tv-core";
import type { IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import { Rise } from "../../motion/rise";
import type { SettingsTab } from "./settingsTypes";

/**
 * Les rubriques des réglages, en colonne : la même ligne qu'à droite, son
 * pictogramme et son nom. Celle qu'on lit à côté garde un fond léger ; celle
 * qui a le focus devient blanche, et se montre.
 */

export interface SettingsTabItem {
  key: SettingsTab;
  label: string;
  icon: IconName;
}

export const TAB_WIDTH = 430;

export const SettingsTabs = memo(function SettingsTabs({ items, active, onSelect }: {
  items: SettingsTabItem[];
  active: SettingsTab;
  onSelect?: (tab: SettingsTab) => void;
}) {
  return (
    <View style={styles.column}>
      {items.map((item) => (
        <Rise key={item.key} index={0}>
          <ListRow
            focusKey={settingsTabKey(item.key)}
            title={item.label}
            icon={item.icon}
            selected={item.key === active}
            onPress={onSelect ? () => onSelect(item.key) : undefined}
          />
        </Rise>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  column: { width: TAB_WIDTH },
});
