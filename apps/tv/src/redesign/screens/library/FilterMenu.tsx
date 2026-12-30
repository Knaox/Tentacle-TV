import { memo } from "react";
import { StyleSheet } from "react-native";
import { sheetRowKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { ListRow } from "../../list/ListRow";
import type { FilterMenuModel, FilterRowModel, FilterSheetHandlers } from "./libraryTypes";
import { SheetBody } from "./SheetBody";

/**
 * Le volet « Filtrer » (artefact « Mue TV », `films-filtres`) : une ligne par
 * critère, sa valeur à droite ; OK ouvre son choix dans un second volet, ou
 * bascule (Favoris). Au pied, « Voir 19 titres » au dégradé, qui referme, et
 * « Tout effacer ».
 *
 * Clés de focus : `sheet:row:<critère>`, `sheet:apply`, `sheet:clear` ; le
 * groupe `sheet:footer` réunit les deux boutons sur toute la largeur : BAS
 * depuis la dernière ligne y entre par « Voir N titres ».
 */
export const FilterMenu = memo(function FilterMenu({ menu, onSheetRow, onSheetApply, onSheetClear }: { menu: FilterMenuModel } & FilterSheetHandlers) {
  return (
    <SheetBody title={menu.title} note={menu.note}>
      {menu.rows.map((row) => <Row key={row.key} row={row} onSheetRow={onSheetRow} />)}
      <FocusGroup focusKey="sheet:footer" style={styles.footer}>
        <PillButton variant="brand" label={menu.applyLabel} focusKey="sheet:apply" onPress={onSheetApply} />
        <PillButton variant="glass" label={menu.clearLabel} focusKey="sheet:clear" onPress={onSheetClear} />
      </FocusGroup>
    </SheetBody>
  );
});

function Row({ row, onSheetRow }: { row: FilterRowModel; onSheetRow?: FilterSheetHandlers["onSheetRow"] }) {
  return (
    <ListRow
      focusKey={sheetRowKey(row.key)}
      icon={row.icon}
      title={row.label}
      value={row.value}
      valueActive={row.on}
      onPress={onSheetRow ? () => onSheetRow(row.key) : undefined}
    />
  );
}

const styles = StyleSheet.create({
  footer: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 34, paddingHorizontal: 20 },
});
