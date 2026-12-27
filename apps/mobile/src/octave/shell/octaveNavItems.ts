/**
 * Octave (mobile) — les onglets du mode. La colonne (tablette) les liste tous ; la barre du téléphone met la RECHERCHE à part, dans la
 * loupe. « Hors ligne » (« Sur cet appareil ») n'est montré qu'avec le droit du compte de l'appareil (`useOfflineTab`).
 */
import type { OctaveTab } from "@tentacle-tv/shared/octave/mode";

export interface OctaveNavItem {
  tab: OctaveTab;
  /** Clé de l'espace i18n `music` (`nav.*`). */
  labelKey: string;
}

export const OCTAVE_NAV_ITEMS: readonly OctaveNavItem[] = [
  { tab: "home", labelKey: "nav.home" },
  { tab: "search", labelKey: "nav.search" },
  { tab: "library", labelKey: "nav.library" },
  { tab: "offline", labelKey: "nav.offline" },
];

/** La pilule de la barre du téléphone : tout sauf la recherche. */
export const OCTAVE_PILL_ITEMS: readonly OctaveNavItem[] = OCTAVE_NAV_ITEMS.filter((item) => item.tab !== "search");
