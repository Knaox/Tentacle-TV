import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import type { SettingsTab } from "./settingsTypes";

/**
 * Les rubriques des réglages, en colonne : la même ligne qu'à droite, son
 * pictogramme et son nom. Celle qu'on lit à côté garde un fond léger ; celle
 * qui a le focus devient blanche. Ce que règle une rubrique (`caption`) se dit
 * au lecteur d'écran : à l'écran, le panneau est juste à côté.
 */

export interface SettingsTabItem {
  key: SettingsTab;
  label: string;
  caption?: string;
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
        <ListRow
          key={item.key}
          focusKey={`settings:tab:${item.key}`}
          title={item.label}
          icon={item.icon}
          selected={item.key === active}
          accessibilityLabel={item.caption ? `${item.label}, ${item.caption}` : item.label}
          onPress={onSelect ? () => onSelect(item.key) : undefined}
        />
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  column: { width: TAB_WIDTH },
});
