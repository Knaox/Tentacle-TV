import { memo, useCallback } from "react";
import { StyleSheet, Text } from "react-native";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { ChoiceSheetModel, FilterSheetHandlers, SheetOption } from "./libraryTypes";
import { SheetBody } from "./SheetBody";

/**
 * Un CHOIX (artefact « Mue TV », `choice`) : toujours le même volet, une seule
 * liste — « Ranger par », « Trier », et chaque critère de « Filtrer ». Ce qui
 * est retenu porte un fond léger et une coche à la couleur vive. Aucun pied :
 * choisir, c'est refermer (les genres et les plateformes se cumulent : la liste
 * reste, Retour la referme).
 *
 * Clés de focus : `sheet:option:<index>`.
 */
export const ChoiceSheet = memo(function ChoiceSheet({ sheet, onSheetOption }: { sheet: ChoiceSheetModel } & Pick<FilterSheetHandlers, "onSheetOption">) {
  const filter = sheet.filter;
  const select = useCallback((id: string) => onSheetOption?.(filter, id), [onSheetOption, filter]);
  return (
    <SheetBody title={sheet.title}>
      {sheet.options.map((option, index) => (
        <OptionRow key={option.id} option={option} index={index} onSelect={onSheetOption ? select : undefined} />
      ))}
    </SheetBody>
  );
});

/** Une ligne : son gestionnaire est STABLE pour toute la liste — une coche ne redessine que les lignes qui changent. */
const OptionRow = memo(function OptionRow({ option, index, onSelect }: { option: SheetOption; index: number; onSelect?: (id: string) => void }) {
  const { ink3 } = useSkin();
  const { id, label, selected, heading } = option;
  const press = useCallback(() => onSelect?.(id), [id, onSelect]);
  return (
    <>
      {heading ? <Text style={[styles.heading, { color: ink3 }]} numberOfLines={1}>{heading}</Text> : null}
      <ListRow
        focusKey={`sheet:option:${index}`}
        title={label}
        selected={selected}
        trailingIcon={selected ? "check" : undefined}
        accessibilityLabel={label}
        onPress={onSelect ? press : undefined}
      />
    </>
  );
}, sameOption);

type OptionRowProps = { option: SheetOption; index: number; onSelect?: (id: string) => void };

/** Le modèle se refait à chaque choix : seules les lignes dont quelque chose a changé se redessinent. */
function sameOption(a: OptionRowProps, b: OptionRowProps): boolean {
  return a.index === b.index && a.onSelect === b.onSelect && a.option.id === b.option.id && a.option.label === b.option.label
    && a.option.selected === b.option.selected && a.option.heading === b.option.heading;
}

const styles = StyleSheet.create({
  heading: { ...fonts.text[600], fontSize: 23, lineHeight: 32, paddingTop: 26, paddingBottom: 8, paddingHorizontal: 26 },
});
