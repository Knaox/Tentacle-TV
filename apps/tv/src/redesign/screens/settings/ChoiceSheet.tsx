import { memo } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { settingsChoiceKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { SidePanel } from "../../panel/SidePanel";
import type { ChoiceListModel } from "./settingsTypes";

/**
 * Les choix d'un réglage, dans LE volet : toujours le même, une seule liste.
 * La valeur retenue porte la coche ; celle qui a le focus devient blanche.
 *
 * Aucune décision de focus : l'intégration pose l'entrée sur la valeur
 * retenue, garde le focus dans le volet, et le ferme au Retour (elle
 * remet simplement la liste à `null`).
 */

export interface ChoiceSheetProps {
  list: ChoiceListModel;
  onChoose?: (value: string) => void;
}

export const ChoiceSheet = memo(function ChoiceSheet({ list, onChoose }: ChoiceSheetProps) {
  return (
    <SidePanel title={list.title} note={list.note}>
      <ScrollView contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
        {list.options.map((option, index) => {
          const selected = option.value === list.selected;
          return (
            <ListRow
              key={option.value || "none"}
              focusKey={settingsChoiceKey(index)}
              title={option.label}
              selected={selected}
              trailingIcon={selected ? "check" : undefined}
              onPress={onChoose ? () => onChoose(option.value) : undefined}
            />
          );
        })}
      </ScrollView>
    </SidePanel>
  );
});

const styles = StyleSheet.create({
  content: { paddingBottom: 40 },
});
