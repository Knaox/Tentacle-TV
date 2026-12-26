import type { ReactNode } from "react";

/** Une destination de la barre ou de la colonne. */
export interface ShellTab {
  key: string;
  label: string;
  /** L'icône, pleine quand on y est. */
  icon: (on: boolean, size: number) => ReactNode;
  /** Un nombre à voir (demandes d'une extension). */
  count?: number;
  /** Un point : du travail en cours (des titres partent). */
  busy?: boolean;
  spokenLabel?: string;
  onPress: () => void;
  onLongPress?: () => void;
}

export interface ShellTabs {
  tabs: ShellTab[];
  /** La clé de l'onglet allumé ; vide, aucun. */
  active: string;
  openSearch: () => void;
  searchLabel: string;
  searchHint: string;
  /** La page de recherche a son propre champ (Octave, aujourd'hui) : la loupe s'allume sans s'étirer. */
  searchOn?: boolean;
}
