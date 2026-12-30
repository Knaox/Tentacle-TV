/**
 * L'échange d'un contenu unique, qui sort avant que le suivant n'entre (`useSwap`, app TV) : ce qu'un changement demande.
 *
 * - le même contenu, mis à jour : il change sur place ;
 * - un autre : celui qui est affiché sort ; ceux qui arrivent pendant sa sortie la rejoignent ;
 * - le même, REVENU pendant sa propre sortie (une carte quittée puis reprise aussitôt, un second échec) : la sortie
 *   n'a plus lieu d'être, il rentre. Laissée finir, elle ne ramenait rien et le contenu restait invisible.
 *
 * Module pur : la plateforme joue le mouvement.
 */
export interface SwapState {
  /** Le contenu demandé porte la clé de celui qui est affiché. */
  sameKey: boolean;
  /** C'est aussi le même objet. */
  sameItem: boolean;
  /** Une sortie est en cours. */
  leaving: boolean;
  /** Sans mouvement (mouvement réduit, durées nulles) : posé d'un coup. */
  instant: boolean;
}

export interface SwapStep {
  /** Poser le contenu demandé tout de suite. */
  show: boolean;
  motion: "none" | "leave" | "enter";
}

export function swapStep({ sameKey, sameItem, leaving, instant }: SwapState): SwapStep {
  if (sameKey) return { show: !sameItem, motion: leaving ? "enter" : "none" };
  if (leaving) return { show: false, motion: "none" };
  return instant ? { show: true, motion: "none" } : { show: false, motion: "leave" };
}
