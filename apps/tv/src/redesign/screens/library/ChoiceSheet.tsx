import { memo, useCallback } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { FilterSheet } from "./FilterSheet";
import type { ChoiceSheetModel, FilterSheetHandlers } from "./libraryTypes";
import { OptionRow } from "./OptionRow";

/**
 * La liste d'un critère à options : une ligne par option, sur une colonne —
 * des CASES pour Genres et Plateformes (plusieurs à la fois), un choix unique
 * pour Visionnage et « Ranger par ». Trop longue pour le volet, elle défile ;
 * le pied reste en vue.
 *
 * Clés de focus : `sheet:option:<index>`.
 */

/** Ce que le volet montre sans défiler, son titre et son pied compris. */
const FITS = 8;

export const ChoiceSheet = memo(function ChoiceSheet({
  sheet,
  onSheetOption,
  onSheetClear,
  onSheetApply,
}: { sheet: ChoiceSheetModel } & FilterSheetHandlers) {
  const filter = sheet.filter;
  const select = useCallback((id: string) => onSheetOption?.(filter, id), [onSheetOption, filter]);
  const rows = sheet.options.map((option, index) => (
    <OptionRow
      key={option.id}
      label={option.label}
      detail={option.detail}
      selected={option.selected}
      mode={sheet.multiple ? "check" : "radio"}
      focusKey={`sheet:option:${index}`}
      value={option.id}
      onSelect={onSheetOption ? select : undefined}
    />
  ));
  return (
    <FilterSheet
      title={sheet.title}
      subtitle={sheet.subtitle}
      applyLabel={sheet.applyLabel}
      clearLabel={sheet.clearLabel}
      onApply={onSheetApply}
      onClear={onSheetClear ? () => onSheetClear(sheet.filter) : undefined}
    >
      {rows.length > FITS ? <ScrollView style={styles.scroll} showsVerticalScrollIndicator={false}>{rows}</ScrollView> : rows}
    </FilterSheet>
  );
});

const styles = StyleSheet.create({
  scroll: { flexGrow: 0, flexShrink: 1 },
});
