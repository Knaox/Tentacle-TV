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
 * `covered` : une liste s'ouvre par-dessus. Ses lignes sont déjà interdites de
 * focus (`useFilterSheetFocus`), mais tvOS laisse le focus à une vue qu'on
 * vient d'interdire ; il ne le reprend qu'à une vue qui DISPARAÎT. La ligne se
 * remonte donc, à dessin égal, et le focus va à la seule cible permise :
 * l'entrée de la liste.
 *
 * Clés de focus : `sheet:row:<critère>`, `sheet:apply`, `sheet:clear` ; le
 * groupe `sheet:footer` réunit les deux boutons sur toute la largeur : BAS
 * depuis la dernière ligne y entre par « Voir N titres ».
 */
export const FilterMenu = memo(function FilterMenu({ menu, covered = false, onSheetRow, onSheetApply, onSheetClear }: { menu: FilterMenuModel; covered?: boolean } & FilterSheetHandlers) {
  return (
    <SheetBody title={menu.title} note={menu.note}>
      {menu.rows.map((row) => <Row key={row.key} row={row} covered={covered} onSheetRow={onSheetRow} />)}
      <FocusGroup focusKey="sheet:footer" style={styles.footer}>
        <PillButton variant="brand" label={menu.applyLabel} focusKey="sheet:apply" onPress={onSheetApply} />
        <PillButton variant="glass" label={menu.clearLabel} focusKey="sheet:clear" onPress={onSheetClear} />
      </FocusGroup>
    </SheetBody>
  );
});

function Row({ row, covered, onSheetRow }: { row: FilterRowModel; covered: boolean; onSheetRow?: FilterSheetHandlers["onSheetRow"] }) {
  return (
    <ListRow
      key={covered ? "covered" : "open"}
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
