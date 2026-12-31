/**
 * UN BLOC LU D'UNE TRAITE par le lecteur d'écran, jamais une cible du focus.
 *
 * Sur Android, `accessible` rend la vue FOCALISABLE : au bout d'une rangée,
 * DROITE donnait le focus au titre écrit de la carte ouverte — plus rien ne
 * disait où l'on était, et la flèche tenue s'y perdait. La vue reste dite, sans
 * pouvoir prendre le focus.
 */
export const SPOKEN = { importantForAccessibility: "yes" } as const;
