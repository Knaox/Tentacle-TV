/**
 * LA CROIX RETOUR N'EXISTE PLUS (artefact « Mue TV » : aucune page n'en a) : la
 * touche Retour suffit, partout. Ce composant ne rend rien ; il ne reste que le
 * temps que chaque vue retire son appel et la place qu'elle lui gardait.
 *
 * Là où elle était la SEULE cible de la page (un chargement, une lecture qui
 * s'ouvre), `focus/FocusAnchor` tient le focus à sa place, sous la même clé.
 */

export const BACK_BUTTON_SIZE = 60;
export const BACK_TOP = 68;

export interface BackButtonProps {
  focusKey: string;
  onPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}

export function BackButton(_props: BackButtonProps): null {
  return null;
}
