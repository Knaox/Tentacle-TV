import type { AccessibilityProps, ViewProps } from "react-native";

/**
 * Ce qu'un lecteur d'écran lit d'UN bloc sans que ce soit une cible : un titre
 * composé, une ligne d'information, un code. À étaler sur la vue, avec son
 * `accessibilityLabel`.
 *
 * Sur Android, `accessible` rend aussi la vue FOCALISABLE (`ReactViewManager`) :
 * depuis la bande de l'accueil, HAUT entrait dans le titre du film, le cadre
 * blanc disparaissait, et BAS repartait de là. Une vue lue sans être une cible
 * s'y dit « importante ». Apple TV : `readable.ios.ts`.
 *
 * Jamais `accessible` seul dans une vue de la refonte (essai `tv-core/src/render/readable.test.ts`).
 */
export const READABLE: Pick<ViewProps & AccessibilityProps, "accessible" | "importantForAccessibility"> = { importantForAccessibility: "yes" };
