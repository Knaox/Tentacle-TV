import { memo, useCallback } from "react";
import { FilterSheet } from "./FilterSheet";
import type { FilterSheetHandlers, SheetOption, SortSheetModel } from "./libraryTypes";
import { OptionRow } from "./OptionRow";
import { SheetSection } from "./SheetSection";

/**
 * Le tri : le critère (Derniers ajouts, Titre, Année, Meilleures notes), puis
 * l'ordre (décroissant, croissant) — deux choix uniques l'un sous l'autre,
 * chacun sous son intitulé. Choisir un critère pose son ordre naturel ;
 * l'intégration le fait (`SORT_OPTIONS`), la vue le montre.
 *
 * Clés de focus : `sheet:option:<index>` (critères), `sheet:order:<index>`.
 */

/** Un peu moins hautes que la ligne courante : les deux listes et leurs intitulés tiennent sans défiler. */
const ROW_HEIGHT = 76;

export const SortSheet = memo(function SortSheet({
  sheet,
  onSheetOption,
  onSheetClear,
  onSheetApply,
}: { sheet: SortSheetModel } & FilterSheetHandlers) {
  const filter = sheet.filter;
  const select = useCallback((id: string) => onSheetOption?.(filter, id), [onSheetOption, filter]);
  const pick = onSheetOption ? select : undefined;
  const rows = (prefix: string, options: SheetOption[]) =>
    options.map((option, index) => (
      <OptionRow
        key={option.id}
        label={option.label}
        selected={option.selected}
        mode="radio"
        minHeight={ROW_HEIGHT}
        focusKey={`${prefix}:${index}`}
        value={option.id}
        onSelect={pick}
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
      <SheetSection first title={sheet.criteriaTitle}>{rows("sheet:option", sheet.criteria)}</SheetSection>
      <SheetSection title={sheet.orderTitle}>{rows("sheet:order", sheet.orders)}</SheetSection>
    </FilterSheet>
  );
});
