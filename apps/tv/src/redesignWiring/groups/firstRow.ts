import type { FocusSectionReveal } from "../../redesign/focus/FocusSection";

/**
 * La PREMIÈRE rangée d'une bibliothèque ou de Mes favoris laisse la page tout en
 * haut : le nom de la page reste au-dessus de sa carte ouverte (artefact « Mue
 * TV », `scroll` : une rangée qui commence à moins de 420 points du haut).
 */
export const FIRST_ROW_REVEAL: FocusSectionReveal = { mode: "start" };
