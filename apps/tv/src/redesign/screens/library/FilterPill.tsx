import { memo } from "react";
import { Chip } from "../../controls/Chip";
import type { IconName } from "../../icons/Icon";
import type { FilterPillModel } from "./libraryTypes";

/**
 * Une pastille de la barre de filtres (« Mue TV », `.pill`), sur UNE ligne :
 * son nom, puis sa valeur en retrait ; réglée, le voile de la couleur vive.
 *
 * `compact` — une bibliothèque a huit critères, qui doivent tenir sur une
 * rangée : un filtre ne dit que son NOM, réglé ou non — ce qu'il garde se lit
 * juste dessous, dans les filtres actifs, et rien ne bouge sous le focus quand
 * on le règle ; le tri, son pictogramme et sa valeur (« Titre A→Z ») ;
 * « Ranger par », les deux. Le lecteur d'écran entend toujours le nom et la
 * valeur.
 */

export interface FilterPillProps {
  pill: FilterPillModel;
  compact?: boolean;
  focusKey?: string;
  onPress?: () => void;
}

/** Ce qui ordonne plutôt que de filtrer porte un pictogramme. */
const ORDER_ICONS: Partial<Record<FilterPillModel["key"], IconName>> = { group: "layers", sort: "sort" };

export const FilterPill = memo(function FilterPill({ pill, compact = false, focusKey, onPress }: FilterPillProps) {
  const { label, value, active } = pill;
  const full = !compact || pill.key === "group";
  const spells = pill.key === "sort" && value ? value : pill.short ?? label;
  return (
    <Chip
      label={full ? label : spells}
      detail={full ? value : undefined}
      icon={ORDER_ICONS[pill.key] ?? (active ? pill.activeIcon ?? pill.icon : pill.icon)}
      selected={active}
      focusKey={focusKey}
      accessibilityLabel={value ? `${label}, ${value}` : label}
      onPress={onPress}
    />
  );
});
