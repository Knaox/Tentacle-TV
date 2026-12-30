import type { FamilyProfileColor } from "@tentacle-tv/shared";
import type { IconName } from "../../icons/Icon";
import type { NavRailProps } from "../../nav/navTypes";

/**
 * Le contrat de la préconfiguration de la barre : ce que l'intégration résout
 * avant de monter la vue. Les libellés FIXES sont traduits par la vue ; les
 * noms (bibliothèques, profils) arrivent résolus.
 */

/** Une bibliothèque de la liste, dans l'ordre de la barre. */
export interface RailSetupLibrary {
  key: string;
  label: string;
  icon: IconName;
  /** « 19 titres », « 1 série » ; absent tant qu'on ne le sait pas. */
  note?: string;
  /** Épinglée : elle paraît dans la barre. */
  pinned: boolean;
}

/** Un autre profil de la famille sur cette TV, que le propriétaire peut cocher. */
export interface RailSetupTarget {
  userId: string;
  name: string;
  color: FamilyProfileColor | null;
  avatarUri?: string;
  /** Il a déjà sa barre sur cette TV : appliquer la remplace. */
  setupDone: boolean;
  selected: boolean;
}

export type RailSetupModel =
  /** Le socle ne sait pas encore : rien ne paraît (ni la page, ni l'accueil). */
  | { kind: "waiting" }
  | {
      kind: "libraries";
      libraries: RailSetupLibrary[];
      /** La barre telle qu'elle sera : la vraie, dessinée ouverte à côté. */
      preview: NavRailProps;
    }
  | {
      kind: "apply";
      /** `setup` : après « Continuer » (« Non merci ») ; `settings` : depuis Réglages › Navigation (« Annuler »). */
      origin: "setup" | "settings";
      targets: RailSetupTarget[];
      /** Le geste part (les dispositions s'écrivent) : les cibles se taisent. */
      busy: boolean;
    };

export interface RailSetupViewProps {
  model: RailSetupModel;
  onTogglePin?: (key: string) => void;
  onContinue?: () => void;
  onSkip?: () => void;
  onToggleTarget?: (userId: string) => void;
  onApply?: () => void;
  onDecline?: () => void;
}
