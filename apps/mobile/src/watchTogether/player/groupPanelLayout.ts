/**
 * OÙ SE POSE LE PANNEAU DU GROUPE pendant un film. Pur ; suit la fenêtre, rotation et écran partagé compris.
 *  - `side`, tablette couchée : à droite, le film se resserre à gauche ;
 *  - `below`, téléphone ou tablette debout : le film monte en haut, la conversation prend le reste. Rien ne le recouvre ;
 *  - `over`, téléphone couché : à droite PAR-DESSUS l'image, il n'y a pas la place de la resserrer.
 */
export type GroupPanelLayout = "side" | "below" | "over";

export const SIDE_WIDTH = 380;
export const OVER_WIDTH = 330;

export function groupPanelLayout(width: number, height: number, tablet: boolean): GroupPanelLayout {
  if (height >= width) return "below";
  return tablet ? "side" : "over";
}

/** La hauteur du film quand le panneau est dessous : 16:9 sur la largeur, au plus la moitié de l'écran. */
export const filmHeight = (width: number, height: number): number => Math.round(Math.min((width * 9) / 16, height / 2));
