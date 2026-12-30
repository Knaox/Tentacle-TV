import { memo } from "react";
import { Chip } from "../../controls/Chip";
import type { IconName } from "../../icons/Icon";
import type { FilterPillModel } from "./libraryTypes";

/**
 * Une pastille de la barre de filtres (« Mue TV », `.pill`), sur UNE ligne.
 * « Ranger par » et « Trier par » disent toujours leur valeur — un ordre en a
 * toujours une ; un filtre au repos ne dit que son NOM (« Genres »), et réglé,
 * sa seule VALEUR (« Action +2 », « ★ 7+ »), sur le voile de la couleur vive.
 * Huit critères tiennent ainsi sur une rangée ; de longues valeurs passent à
 * la ligne. Le lecteur d'écran entend toujours le nom et la valeur.
 */

export interface FilterPillProps {
  pill: FilterPillModel;
  focusKey?: string;
  onPress?: () => void;
}

/** Ce qui ordonne plutôt que de filtrer : son pictogramme, son nom ET sa valeur. */
const ORDER_ICONS: Partial<Record<FilterPillModel["key"], IconName>> = { group: "layers", sort: "sort" };

export const FilterPill = memo(function FilterPill({ pill, focusKey, onPress }: FilterPillProps) {
  const order = ORDER_ICONS[pill.key];
  const toggle = pill.active && pill.activeIcon ? pill.activeIcon : pill.icon;
  return (
    <Chip
      label={!order && pill.active && pill.value ? pill.value : pill.label}
      detail={order ? pill.value : undefined}
      icon={order ?? (pill.toggle ? toggle : undefined)}
      selected={pill.active}
      focusKey={focusKey}
      accessibilityLabel={pill.value ? `${pill.label}, ${pill.value}` : pill.label}
      onPress={onPress}
    />
  );
});
