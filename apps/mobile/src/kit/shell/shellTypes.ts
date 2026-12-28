import type { ReactNode } from "react";

/** Une destination de la barre ou de la colonne. */
export interface ShellTab {
  key: string;
  label: string;
  /** L'icône, pleine quand on y est. `lit` : son encre allumée — la vive dans la barre, le blanc sur le dégradé de la colonne. */
  icon: (on: boolean, size: number, lit?: "key" | "ink") => ReactNode;
  /** Un nombre à voir (demandes d'une extension). */
  count?: number;
  /** Un point : du travail en cours (des titres partent). */
  busy?: boolean;
  /** Un nom que l'app n'a pas choisi (une extension) : trop long, c'est lui qui se coupe. */
  borrowed?: boolean;
  /** Un visage : replié, il grandit dans son rond. */
  face?: boolean;
  /** L'appui ouvre un choix au lieu d'une page : en glissant sur la barre, il attend le relâché. */
  opens?: boolean;
  spokenLabel?: string;
  onPress: () => void;
  onLongPress?: () => void;
}

export interface ShellTabs {
  tabs: ShellTab[];
  /** La clé de l'onglet allumé ; vide, aucun. */
  active: string;
  /** Absent : rien à chercher (hors ligne), la loupe s'en va. */
  openSearch?: () => void;
  searchLabel: string;
  searchHint: string;
  /** On est quelque part dans la recherche de la musique : la loupe est allumée, même sous une page ouverte par-dessus. */
  searchOn?: boolean;
  /** On regarde la recherche de la musique : la loupe s'étire, son texte est `musicQuery` (les films : l'écran le dit). */
  searching?: boolean;
}
