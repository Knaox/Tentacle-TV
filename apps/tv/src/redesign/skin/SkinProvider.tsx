import { createContext, useContext, useMemo, type ReactNode } from "react";
import { DEFAULT_THEME_CHOICE, skinColors, wornSkin, type ThemeChoice } from "@tentacle-tv/theme";
import { BRAND_SKIN, GRAPHITE_SKIN, NEUTRAL_SKIN, type Skin, type SkinColors } from "./skin";

/**
 * La peau d'une page, d'un volet, d'une carte. Les briques la lisent par
 * `useSkin()` ; sans fournisseur, c'est celle du thème. Imbriqués, le plus
 * proche l'emporte : la barre reste au thème au-dessus d'une page aux couleurs
 * du film.
 *
 * Le THÈME du profil et ce qu'il laisse faire aux films (`ThemeChoice`) viennent
 * d'un seul fournisseur, tout en haut (`ThemeChoiceProvider`, posé par
 * `App.tsx` sur `lib/themeSetting.ts`). `BRAND_SKIN` et `NEUTRAL_SKIN` sont des
 * REPÈRES (« le thème », « le thème à demi-voix ») : ils se résolvent ici, et
 * une peau de film s'y habille (`wornSkin`). Un changement se voit donc
 * partout, aussitôt — à une condition : aucune couleur de peau dans une feuille
 * de style écrite une fois, ni `skinColors()` appelé dans une vue.
 */
const ThemeChoiceContext = createContext<ThemeChoice>(DEFAULT_THEME_CHOICE);

interface Worn {
  colors: SkinColors;
  /** Le film de la page autour ; nul quand elle n'en a pas. */
  film: Skin | null;
}
const WornContext = createContext<Worn | null>(null);

const isFilm = (skin: Skin): boolean => skin !== BRAND_SKIN && skin !== NEUTRAL_SKIN && skin !== GRAPHITE_SKIN;

const dress = (asked: Skin, choice: ThemeChoice, film: Skin | null): SkinColors => {
  const { skin, lead } = wornSkin(asked, choice, film);
  return skinColors(skin, lead);
};

export function ThemeChoiceProvider({ choice, children }: { choice: ThemeChoice; children: ReactNode }) {
  return <ThemeChoiceContext.Provider value={choice}>{children}</ThemeChoiceContext.Provider>;
}

/** Le thème du profil, et ce qui se passe quand un film est à l'écran. */
export function useThemeChoice(): ThemeChoice {
  return useContext(ThemeChoiceContext);
}

export function SkinProvider({ skin, children }: { skin: Skin; children: ReactNode }) {
  const around = useContext(WornContext)?.film ?? null;
  const colors = useSkinColors(skin);
  const film = isFilm(skin) ? skin : around;
  const worn = useMemo<Worn>(() => ({ colors, film }), [colors, film]);
  return <WornContext.Provider value={worn}>{children}</WornContext.Provider>;
}

/** Les couleurs de la peau en cours : celle de la page, du volet, de la carte où l'on est. */
export function useSkin(): SkinColors {
  const choice = useThemeChoice();
  return useContext(WornContext)?.colors ?? dress(BRAND_SKIN, choice, null);
}

/** Les couleurs d'une AUTRE peau que celle où l'on est (l'aplat d'une image, la carte d'un film). */
export function useSkinColors(skin: Skin): SkinColors {
  const choice = useThemeChoice();
  return dress(skin, choice, useContext(WornContext)?.film ?? null);
}
