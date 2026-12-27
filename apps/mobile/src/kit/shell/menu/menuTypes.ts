import type { ReactNode } from "react";
import type { IconName } from "../../icons/Icon";

export interface MenuItem {
  key: string;
  title: string;
  /** Une précision sous le nom, en une ligne. */
  note?: string;
  icon?: IconName;
  /** À la place de l'icône : un visage, l'icône d'une extension. */
  left?: ReactNode;
  /** Un choix : la ligne porte une coche quand il est fait. Absent : un geste. */
  on?: boolean;
  /** Un trait la sépare de ce qui précède : ce n'est plus la même chose. */
  apart?: boolean;
  danger?: boolean;
  disabled?: boolean;
  /** Le menu reste ouvert : plusieurs choix se font d'affilée. */
  stays?: boolean;
  onPress: () => void;
}
