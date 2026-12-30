/**
 * Le repère d'une image qui SE PENCHE quand le focus y arrive, dans le sens du
 * geste (Apple TV, `TentacleFocusTilt.m` : UIKit seul connaît ce sens). À poser
 * en `nativeID` sur la vue qui porte l'image ET son cadre blanc, DANS la cible
 * (`FocusTarget`) ; rien d'autre à faire, et rien ailleurs.
 */
export const TILT_MARK = "focus:tilt";

/**
 * Ce qui se penche AVEC cette image sans être dans la cible : le cadre d'une carte
 * qui s'ouvre, dessiné à côté d'elle (`openRow/OpenCard`). Même taille et même
 * place que l'image, sinon les deux ne tournent pas autour du même centre ; posé
 * d'avance, vide au repos : le natif le cherche au moment même où le focus arrive.
 */
export const TILT_ALONG_MARK = "focus:tilt:along";
