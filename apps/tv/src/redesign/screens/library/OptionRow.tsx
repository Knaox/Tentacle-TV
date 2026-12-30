import { memo, useCallback } from "react";
import { ListRow } from "../../list/ListRow";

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
  minHeight?: number;
  focusKey?: string;
  /** L'option que la ligne représente, rendue à `onSelect` : un gestionnaire
   *  STABLE pour toute la liste, au lieu d'une fermeture neuve par ligne à
   *  chaque rendu — une coche ne redessine que les lignes qui changent. */
  value: string;
  onSelect?: (value: string) => void;
}

export const OptionRow = memo(function OptionRow({ label, detail, selected, mode, minHeight, focusKey, value, onSelect }: OptionRowProps) {
  const select = useCallback(() => onSelect?.(value), [value, onSelect]);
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
      onPress={onSelect ? select : undefined}
    />
  );
});
