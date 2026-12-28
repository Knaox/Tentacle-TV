import type { WhatsNewRelease } from "../types";

/**
 * 1.60.1 — un correctif du bureau (les sous-titres image lus dans le fichier, sans conversion). Rien à montrer à
 * l'écran des nouveautés : les notes de version disent le reste. L'entrée reste, vide : elle dit « rien », pas
 * « oublié ».
 */
export const RELEASE_1_60_1: WhatsNewRelease = {
  version: "1.60.1",
  features: [],
};
