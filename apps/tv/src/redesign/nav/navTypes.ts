import type { ReactNode } from "react";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import type { IconName } from "../icons/Icon";
import type { NavRailGeometry } from "./navGeometry";

/** Ce que la barre reçoit (`NavRail`) : tout est résolu, elle dessine. */

export interface NavEntry {
  key: string;
  label: string;
  icon: IconName;
}

/** Le compte et ses réglages : son portrait, son nom, et dessous ce qu'on y trouve. */
export interface NavAccount {
  key: string;
  label: string;
  caption?: string;
  icon: IconName;
  /** Le portrait de qui regarde (sans image : son initiale sur sa couleur) ; absent, l'engrenage. */
  portrait?: { uri?: string; color: FamilyProfileColor | null } | null;
}

/** « Changer de profil » (Famille) : juste au-dessus du compte. */
export interface NavSwitcher {
  key: string;
  label: string;
}

/**
 * Ce qui se pose au-dessus du profil : « Mes demandes » (Vigie), une entrée
 * comme les autres (`requests/RequestsDock`). Sa hauteur est réservée par la
 * géométrie (64 ; bornée à `ACCESSORY_MAX`) ; elle lit la barre par `useNavFrame`.
 */
export interface NavAccessory {
  height: number;
  node: ReactNode;
}

export interface NavRailProps {
  /** Rechercher : à part, en tête, fixe. */
  search: NavEntry;
  /** Ce qui défile : Accueil… les bibliothèques. */
  entries: NavEntry[];
  /** Le compte, tout en bas. */
  account: NavAccount;
  /** Au-dessus du profil. */
  accessory?: NavAccessory | null;
  /** L'entrée de la page où l'on est ; vide sur une page qui n'en est pas une (une fiche). */
  activeKey: string;
  expanded: boolean;
  /** Un dessin de la barre, ouvert et sans voile : rien ne s'y vise (« Votre barre »). */
  still?: boolean;
  /** « Changer de profil », au-dessus du compte ; absent hors Famille. */
  switcher?: NavSwitcher | null;
  /** L'entrée dont le menu d'appui long est ouvert : la liste la garde en vue. */
  heldKey?: string | null;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
  /** Rappelé à chaque changement de géométrie (bibliothèques, élément du profil). */
  onGeometry?: (geometry: NavRailGeometry) => void;
}
