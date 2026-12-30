import type { FilterCriterion } from "@tentacle-tv/tv-core";
import type { IconName } from "../../icons/Icon";

/**
 * Ce que la bibliothèque et ses volets reçoivent — DÉJÀ résolu par
 * l'intégration : libellés traduits, valeurs courantes mises en mots, choix
 * retenus. La vue ne connaît ni l'état des filtres ni les paramètres du
 * catalogue (`useLibraryFilters`, `catalogParams`) : elle montre, et rend la
 * main par ses callbacks.
 */

/** Les quatre pastilles (`group`, `filters`, `sort`, `random`), et les critères du volet « Filtrer ». */
export type LibraryFilterKey = "group" | "filters" | "sort" | "random" | FilterCriterion;

/** Une pastille : son pictogramme, son nom, et la valeur courante en retrait. */
export interface FilterPillModel {
  key: LibraryFilterKey;
  icon?: IconName;
  label: string;
  value?: string;
  /** La page porte des filtres (« Filtrer ») : le voile de la couleur vive. */
  active?: boolean;
}

/** Un choix d'une liste. */
export interface SheetOption {
  id: string;
  label: string;
  selected: boolean;
  /** Un intertitre au-dessus de lui (« Trier », dans « Ranger par » d'une liste). */
  heading?: string;
}

/** Une liste de choix : un titre, une ligne par choix, une coche sur ce qui est retenu. */
export interface ChoiceSheetModel {
  kind: "choice";
  /** Le critère que la liste règle — rendu tel quel aux callbacks. */
  filter: LibraryFilterKey;
  title: string;
  options: SheetOption[];
}

/** Une ligne du volet « Filtrer » : le critère et sa valeur. */
export interface FilterRowModel {
  key: FilterCriterion;
  icon: IconName;
  label: string;
  value: string;
  /** Une bascule posée (Favoris) : sa valeur passe à la couleur vive. */
  on?: boolean;
}

/** Le volet « Filtrer » : tous les critères, puis « Voir N titres » et « Tout effacer ». */
export interface FilterMenuModel {
  kind: "menu";
  title: string;
  /** « Films, 19 titres ». */
  note: string;
  rows: FilterRowModel[];
  applyLabel: string;
  clearLabel: string;
}

/** Ce que la surimpression montre : le volet « Filtrer », et la liste d'un critère par-dessus — ou une liste seule. */
export interface FilterSheetStack {
  menu: FilterMenuModel | null;
  choice: ChoiceSheetModel | null;
}

/** Les callbacks des volets. */
export interface FilterSheetHandlers {
  /** Un choix d'une liste. */
  onSheetOption?: (filter: LibraryFilterKey, optionId: string) => void;
  /** Une ligne du volet « Filtrer » : sa liste, ou sa bascule. */
  onSheetRow?: (criterion: FilterCriterion) => void;
  /** « Tout effacer ». */
  onSheetClear?: () => void;
  /** « Voir N titres » : refermer. */
  onSheetApply?: () => void;
}
