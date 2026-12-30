/**
 * LA PEAU : cinq nombres, toutes les couleurs (`@tentacle-tv/theme`,
 * `tvSkin/` : le calcul, les thèmes et leurs essais). Trois règles : BLANC = le
 * focus ; le DÉGRADÉ = lire et mesurer ; la COULEUR DU FILM = le décor.
 * `BRAND_SKIN` et `NEUTRAL_SKIN` se donnent à `SkinProvider` ou à
 * `useSkinColors` : ce sont les repères du THÈME du profil (`SkinProvider.tsx`).
 * `skinColors` n'est donc pas ici. Trois endroits ont besoin d'une peau qui ne
 * suit pas le thème et le prennent dans `@tentacle-tv/theme` : les vignettes des
 * thèmes, le graphite du lecteur, le spectre d'un mur rangé par couleur.
 */
export {
  alpha,
  BRAND_SKIN,
  DANGER_INK,
  FOCUS_INK,
  FOCUS_INK_SOFT,
  FOCUS_WHITE,
  GRAPHITE_SKIN,
  NEUTRAL_SKIN,
  OVERLAY_VEIL,
  type Skin,
  type SkinColors,
} from "@tentacle-tv/theme";
