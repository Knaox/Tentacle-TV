import { memo } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { type LinearTransition } from "react-native-reanimated";

import { GlassSenseView } from "../../../modules/glass-sense";
import { useSkin } from "../theme";
import { useStrongContrast } from "../theme/contrast";
import { FILM_RULE, useGlassTint } from "./glassTint";
import type { GlassWeight } from "./measures";

const Sense = GlassSenseView ? Animated.createAnimatedComponent(GlassSenseView) : null;

interface GlassFilmProps {
  weight: GlassWeight;
  /** Elle ne s'adapte pas : ce verre-là porte des mots en couleur ou à l'encre seconde. */
  steady?: boolean;
  /** Sa forme, et ses coins : elle remplit sa pièce. */
  style?: StyleProp<ViewStyle>;
  /** La même transition que sa pièce, quand celle-ci change de taille. */
  layout?: LinearTransition;
}

/**
 * LA TEINTE posée sur un verre. En clair, elle s'épaissit quand quelque chose de sombre passe dessous et s'allège ensuite :
 * c'est natif (`modules/glass-sense`), sans un rendu ni une valeur partagée. En sombre, pour la colonne, ou sans le module,
 * elle est fixe.
 */
export const GlassFilm = memo(function GlassFilm({ weight, steady, style, layout }: GlassFilmProps) {
  const { styles, mode } = useSkin();
  const strong = useStrongContrast();
  const film = useGlassTint(weight);
  if (Sense && mode === "light" && !steady && !strong) {
    return (
      <Sense rule={FILM_RULE} pointerEvents="none" layout={layout} style={[StyleSheet.absoluteFill, style, st.clip]}>
        {/* Plus grande que sa pièce : pendant qu'elle rétrécit, la teinte ne la quitte pas d'un bord. */}
        <Animated.View style={[st.wide, styles.fill.glassSolid]} />
      </Sense>
    );
  }
  return <Animated.View pointerEvents="none" layout={layout} style={[StyleSheet.absoluteFill, style, { opacity: film.opacity }, styles.fill[film.role]]} />;
});

const st = StyleSheet.create({
  clip: { overflow: "hidden" },
  wide: { position: "absolute", left: 0, top: 0, right: -600, bottom: -60 },
});
