import type { HeroMode } from "@tentacle-tv/shared";

/**
 * Réglages › Accueil des téléviseurs — « Bandeau principal » : une ligne, dont
 * OK ouvre le volet des sources proposées (shared `heroModesOffered`), la
 * retenue cochée. Ce module décide de ce que fait OK sur une source ; la vue et
 * l'intégration ne font qu'appliquer.
 *
 * - une autre source que « Un titre choisi » : elle s'écrit aussitôt (le
 *   compte, donc tous ses appareils) ;
 * - « Un titre choisi » : la liste des favoris s'ouvre (la liste de choix des
 *   réglages, sur le titre retenu) — la source ne s'écrit qu'avec son titre,
 *   jamais un bandeau fixe sans titre ; sans favori, la ligne le DIT. Déjà
 *   retenu, OK rouvre la liste : c'est ainsi qu'on change de titre ;
 * - toute autre source déjà retenue : rien.
 * Module pur.
 */

export type HeroSourcePress =
  | { kind: "save"; mode: HeroMode }
  | { kind: "pickFixed" }
  | { kind: "noFavorites" }
  | { kind: "none" };

export function heroSourcePress(mode: HeroMode, context: { current: HeroMode; favorites: number | null }): HeroSourcePress {
  if (mode !== "fixed") return mode === context.current ? { kind: "none" } : { kind: "save", mode };
  // Les favoris ne sont pas encore lus : la liste s'ouvre quand même, elle se remplit.
  return context.favorites === 0 ? { kind: "noFavorites" } : { kind: "pickFixed" };
}

// ── Les noms d'avant, le temps que les vues changent (retirés avec elles) ──
export const settingsHeroKey = (mode: string): string => `settings:hero:${mode}`;
export const SETTINGS_HERO_CHANGE_FIXED = "settings:hero:changeFixed";
