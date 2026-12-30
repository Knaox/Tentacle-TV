import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Icon, type IconName } from "../icons/Icon";
import { RAIL_COLORS } from "./navSkin";
import { navText } from "./navText";

/**
 * La légende d'un DÉPLACEMENT dans le rail : une bulle posée à
 * DROITE du rail, en bas, à côté du bloc du profil — une ligne par touche, un
 * pictogramme de touche et ce qu'elle fait (« Haut, bas : déplacer », « OK
 * pose, Retour annule »). Jamais focalisable. Hors déplacement, les astuces
 * sont des lignes seules (`NavHintLine`, posées par `NavHints`).
 *
 * Hors du rail exprès : dans la colonne, elle réservait sa place sous le bloc
 * des pages (le bloc n'était plus centré dès que l'élément des demandes était
 * là) et dictait la largeur du rail ouvert (sa ligne la plus longue l'était
 * plus que tous les libellés). Ici, elle se cale sur son propre texte.
 *
 * Montée seulement rail ouvert, quand le moteur de focus est dans le rail :
 * elle recouvre le contenu, jamais pendant qu'on y navigue. Elle paraît avec
 * le panneau (`openness`), glissée depuis le rail.
 */

export interface NavHint {
  icon: IconName;
  label: string;
}

/** Ce dont la bulle glisse depuis le rail en paraissant, en points. */
const SLIDE = 12;
const RADIUS = 28;

export const NavLegend = memo(function NavLegend({ hints, openness, left, bottom }: {
  hints: NavHint[];
  openness: SharedValue<number>;
  /** Son bord gauche : un écart après le rail ouvert. */
  left: number;
  /** Son bord bas, depuis le bas de l'écran : celui du bloc du profil. */
  bottom: number;
}) {
  const shown = useAnimatedStyle(() => ({ opacity: openness.value, transform: [{ translateX: -SLIDE * (1 - openness.value) }] }));
  return (
    <Animated.View pointerEvents="none" style={[styles.card, { left, bottom }, shown]}>
      {hints.map((hint) => (
        <View key={hint.label} style={styles.row}>
          <Icon name={hint.icon} size={28} color={RAIL_COLORS.ink2} />
          <Text style={[navText.hint, styles.label]} numberOfLines={1}>
            {hint.label}
          </Text>
        </View>
      ))}
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  // Elle passe sur le contenu : un aplat dense garde la légende lisible.
  card: { position: "absolute", paddingHorizontal: 26, paddingVertical: 18, gap: 10, borderRadius: RADIUS, backgroundColor: RAIL_COLORS.bg2 },
  row: { flexDirection: "row", alignItems: "center", height: 34, gap: 16 },
  label: { color: RAIL_COLORS.ink },
});
