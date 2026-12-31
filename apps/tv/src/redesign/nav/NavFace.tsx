import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import Animated, { runOnJS, useAnimatedReaction, useAnimatedStyle, useReducedMotion, type SharedValue } from "react-native-reanimated";
import { cssAngle } from "../background/cssAngle";
import { Icon, type IconName } from "../icons/Icon";
import { isPosed } from "../motion/motion";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE, type SkinColors } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { EXPANDED_ITEM_WIDTH, ICON, ICON_PAD, ITEM, LABEL_LEFT, LABEL_TAIL } from "./navGeometry";
import { ACTIVE_ANGLE, activeGradient } from "./navSkin";
import { NavLabel } from "./NavLabel";
import { navText } from "./navText";

/**
 * Le DESSIN d'une entrée de la barre, sans focus ni geste : le pictogramme, le
 * libellé à côté, ce qui attend derrière à droite (« 2 »). Trois encres :
 * `rest`, `active` (la page courante, sur le dégradé du thème, son pictogramme
 * plein), `focus` (noir sur le blanc du focus). Partagé par les entrées
 * (`NavItem`), le compte (`NavAccountItem`) et la barre montrée à la
 * préconfiguration (`NavStill`).
 */

const FILL_POSED = isPosed("fill");

export type NavInk = "rest" | "active" | "focus";

export const navInkSoft = (ink: NavInk, skin: SkinColors): string => (ink === "focus" ? FOCUS_INK_SOFT : skin.ink3);
export const navInk = (ink: NavInk, skin: SkinColors): string => (ink === "focus" ? FOCUS_INK : ink === "active" ? "#ffffff" : skin.ink2);

export interface NavFaceProps {
  icon: IconName;
  label: string;
  /** À droite du libellé, barre ouverte. */
  badge?: string | null;
  ink: NavInk;
  /** Le pictogramme plein : l'entrée de la page courante, même sous le focus. */
  filled?: boolean;
  width: number;
  /** Les libellés sont dessinés. */
  labels: boolean;
  /** Le rang de l'entrée dans la barre : son libellé arrive à son tour. */
  rank: number;
}

export const NavFace = memo(function NavFace({ icon, label, badge, ink, filled = false, width, labels, rank }: NavFaceProps) {
  const skin = useSkin();
  const color = navInk(ink, skin);
  return (
    <View style={[styles.row, { width }]}>
      <Icon name={icon} size={ICON} color={color} filled={filled} />
      {labels ? (
        // Posé à la largeur de la barre ouverte : au repli, il s'efface pendant
        // que l'entrée a déjà repris sa taille de pictogramme.
        <NavLabel rank={rank} style={styles.texts}>
          <Text style={[navText.label, styles.label, { color }]} numberOfLines={1}>{label}</Text>
          {badge ? (
            <View style={[styles.badge, { backgroundColor: skin.fill2 }]}>
              <Text style={[navText.badge, { color }]} numberOfLines={1}>{badge}</Text>
            </View>
          ) : null}
        </NavLabel>
      ) : null}
    </View>
  );
});

/** L'entrée de la page courante : le dégradé du thème, à demi-force. */
export function ActiveFill({ radius, width }: { radius: number; width: number }) {
  const skin = useSkin();
  const line = useMemo(() => cssAngle(ACTIVE_ANGLE, width, ITEM), [width]);
  return <LinearGradient colors={activeGradient(skin)} {...line} style={[StyleSheet.absoluteFill, styles.round, { borderRadius: radius }]} />;
}

/** Le blanc du focus, en fondu ; il dit quand il s'est éteint, focus parti
 *  (`useFocusDressing` le démonte alors). */
export function FocusFill({ progress, focused, radius, onSettled, children }: {
  progress: SharedValue<number>;
  focused: boolean;
  radius: number;
  onSettled: () => void;
  children: ReactNode;
}) {
  // Posé d'un coup (Lite, animations réduites), le blanc naît plein : sa valeur a changé dans l'image même où il se monte.
  const posed = useReducedMotion() || FILL_POSED;
  const whiteLayer = useAnimatedStyle(() => ({ opacity: posed && focused ? 1 : progress.value }), [posed, focused]);
  useAnimatedReaction(
    () => progress.value < 0.002,
    (rested, previous) => {
      if (!focused && rested && previous !== true) runOnJS(onSettled)();
    },
    [focused, onSettled],
  );
  return <Animated.View needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, styles.focusFill, { borderRadius: radius }, whiteLayer]}>{children}</Animated.View>;
}

const styles = StyleSheet.create({
  row: { height: ITEM, flexDirection: "row", alignItems: "center", paddingLeft: ICON_PAD },
  texts: { left: LABEL_LEFT, width: EXPANDED_ITEM_WIDTH - LABEL_LEFT - LABEL_TAIL, gap: 22 },
  label: { flex: 1 },
  // Sans elle, tvOS 26 arrondit en superellipse ; l'artefact est circulaire.
  round: { borderCurve: "circular" },
  badge: { borderRadius: 16, borderCurve: "circular", paddingHorizontal: 12, paddingVertical: 3 },
  focusFill: { backgroundColor: FOCUS_WHITE, borderCurve: "circular" },
});
