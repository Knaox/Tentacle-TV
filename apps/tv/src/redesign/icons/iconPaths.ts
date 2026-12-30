import { GLYPHS } from "./glyphs.generated";

/**
 * Les pictogrammes de l'app TV : ceux de Phosphor (grille 256, en aplats —
 * `glyphs.generated.ts`, écrit par `scripts/generate-icons.mjs`), et les
 * quelques signes que Phosphor n'a pas, tracés ici au trait (grille 24, bouts
 * ronds, la même épaisseur apparente). Données seulement.
 */

/** Au trait, grille 24. */
export const DRAWN = {
  /** La barre d'espace du clavier. */
  space: ["M21 14.5v1.6c0 .9-.6 1.4-1.4 1.4H4.4c-.8 0-1.4-.5-1.4-1.4v-1.6"],
  /** La télécommande (« Maintenir OK », indice de saisie). */
  remote: [
    "M12 2.5h0A4.5 4.5 0 0 1 16.5 7v10A4.5 4.5 0 0 1 7.5 17V7A4.5 4.5 0 0 1 12 2.5Z",
    "M12 5.9a2.1 2.1 0 1 1 0 4.2a2.1 2.1 0 0 1 0-4.2Z",
    "M12 14v.01",
    "M12 17.2v.01",
  ],
  /** Reculer, avancer de quelques secondes : le chiffre s'écrit au centre. */
  seekBack: ["M12 5A8 8 0 1 1 4.48 10.26", "M12.2 2.4L9.4 5l2.8 2.6"],
  seekForward: ["M12 5A8 8 0 1 0 19.52 10.26", "M11.8 2.4L14.6 5l-2.8 2.6"],
} as const satisfies Record<string, readonly string[]>;

export type IconName = keyof typeof GLYPHS | keyof typeof DRAWN;

export { GLYPHS };
