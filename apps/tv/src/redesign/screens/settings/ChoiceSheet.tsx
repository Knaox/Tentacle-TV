import { memo } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { ListRow } from "../../list/ListRow";
import { SidePanel } from "../../panel/SidePanel";
import type { ChoiceListModel } from "./settingsTypes";

/**
 * La liste de choix d'un réglage (langue audio, mode et langue des
 * sous-titres, titre du bandeau), dans LE volet. La valeur retenue porte la
 * coche ; celle qui a le focus devient blanche.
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
    <SidePanel title={list.title} note={list.context}>
      <ScrollView contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
        {list.options.map((option, index) => {
          const selected = option.value === list.selected;
          return (
            <ListRow
              key={option.value || "none"}
              focusKey={`settings:choice:${index}`}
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
