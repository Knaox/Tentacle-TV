import { memo, useCallback } from "react";
import { LIST_ROW, ListRow } from "../../list/ListRow";

/**
 * Une ligne d'une liste de choix : LA ligne de l'app (`ListRow`). Une CASE
 * (choix multiple) se montre, cochée ou vide ; un choix unique porte une coche
 * nue sur ce qui est retenu, et un fond léger. Le détail se lit à droite.
 */

export interface OptionRowProps {
  label: string;
  detail?: string;
  selected: boolean;
  mode: "check" | "radio";
  /** Sans effet : la ligne prend la largeur du volet. Reste accepté pour les appels d'avant. */
  width?: number;
  minHeight?: number;
  focusKey?: string;
  onPress?: () => void;
  /** L'option que la ligne représente, rendue à `onSelect` : un gestionnaire
   *  STABLE pour toute la liste, au lieu d'une fermeture neuve par ligne à
   *  chaque rendu — une coche ne redessine que les lignes qui changent. */
  value?: string;
  onSelect?: (value: string) => void;
}

export const OPTION_ROW_HEIGHT = LIST_ROW.minHeight;

export const OptionRow = memo(function OptionRow({ label, detail, selected, mode, minHeight, focusKey, value, onSelect, onPress }: OptionRowProps) {
  const select = useCallback(() => {
    if (onSelect && value !== undefined) onSelect(value);
    else onPress?.();
  }, [value, onSelect, onPress]);
  const single = mode === "radio" && selected;
  return (
    <ListRow
      focusKey={focusKey}
      title={label}
      value={detail}
      selected={single}
      trailingIcon={single ? "check" : undefined}
      checked={mode === "check" ? selected : undefined}
      minHeight={minHeight}
      accessibilityLabel={label}
      onPress={onSelect || onPress ? select : undefined}
    />
  );
});
