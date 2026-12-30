/**
 * Le repère d'une image qui SE PENCHE quand le focus y arrive, dans le sens du
 * geste (Apple TV, `TentacleFocusTilt.m` : UIKit seul connaît ce sens). À poser
 * en `nativeID` sur la vue qui porte l'image ET son cadre blanc, DANS la cible
 * (`FocusTarget`) ; rien d'autre à faire, et rien ailleurs.
 */
export const TILT_MARK = "focus:tilt";
