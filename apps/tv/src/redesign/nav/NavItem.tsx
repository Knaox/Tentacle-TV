import { memo, useCallback } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useFocusDressing } from "../cards/CardFocusDressing";
import { FocusTarget } from "../focus/FocusTarget";
import { useFocusProgress } from "../focus/useFocusProgress";
import type { IconName } from "../icons/Icon";
import { ActiveFill, FocusFill, NavFace } from "./NavFace";
import { useNavFrame } from "./navFrame";
import { ITEM } from "./navGeometry";
import { RAIL_COLORS, REST_OPACITY } from "./navSkin";

/**
 * Une entrée de la navigation : une icône nue quand la barre est repliée,
 * l'icône et son libellé quand elle s'ouvre. L'entrée de la page courante
 * porte le dégradé de la marque ; celle qui a le focus devient blanche, texte
 * noir. Rien ne grossit.
 *
 * Sa largeur, son ouverture et l'apparition de ses libellés viennent du rail
 * (`useNavFrame`) : ouverte, elle prend la largeur que le texte le plus long
 * du rail lui donne ; ses libellés paraissent et s'effacent avec le panneau.
 *
 * Deux états d'organisation :
 * - `held` : son menu d'appui long est ouvert — un liseré de la couleur vive
 *   dit de quelle entrée il parle ;
 * - `moving` : on la déplace — son pictogramme devient la flèche double, le
 *   blanc du focus porte le même liseré.
 *
 * `fade` : le fondu du défilement, posé sur le dessin seulement — la cible
 * focalisable, elle, reste opaque (le moteur de focus l'ignore sinon).
 *
 * Le blanc du focus et son dessin noir (pictogramme, libellé) n'existent
 * qu'avec le focus et le temps de son retour (`FocusFill`) : au repos, il vaut
 * zéro. Monté pour chaque entrée, il doublait le rail.
 */

export type NavItemMode = "held" | "moving";

export interface NavItemProps {
  itemKey: string;
  label: string;
  icon: IconName;
  /** Ce qu'il y a derrière l'entrée, barre ouverte (« +3 »). */
  badge?: string | null;
  active: boolean;
  mode?: NavItemMode | null;
  fade?: StyleProp<ViewStyle>;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
}

const RADIUS = TV_STAGE.nav.itemRadius;

export const NavItem = memo(function NavItem(props: NavItemProps) {
  const { itemKey, label, onSelect, onLongPress, onFocusChange } = props;
  const press = useCallback(() => onSelect?.(itemKey), [onSelect, itemKey]);
  const longPress = useCallback(() => onLongPress?.(itemKey), [onLongPress, itemKey]);
  const focusChange = useCallback((focused: boolean) => onFocusChange?.(itemKey, focused), [onFocusChange, itemKey]);
  return (
    <FocusTarget
      focusKey={`nav:${itemKey}`}
      form="row"
      onPress={onSelect ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onFocusChange={focusChange}
      accessibilityLabel={label}
    >
      {(focused) => <Body {...props} focused={focused} />}
    </FocusTarget>
  );
});

function Body(props: NavItemProps & { focused: boolean }) {
  const { active, mode, fade, focused, label, badge } = props;
  const { expanded, openness, itemWidth, labels, labelWidth } = useNavFrame();
  const p = useFocusProgress(focused);
  const labelIn = useAnimatedStyle(() => ({ opacity: openness.value, transform: [{ translateX: -12 * (1 - openness.value) }] }));
  const rest = useAnimatedStyle(() => ({ opacity: REST_OPACITY + (1 - REST_OPACITY) * openness.value }));
  const [dressed, settle] = useFocusDressing(focused);
  const icon = mode === "moving" ? "moveVertical" : props.icon;
  const face = { icon, label, badge, filled: active, width: itemWidth, labelWidth, labelStyle: labelIn };
  const lit = active || !!mode;
  return (
    <Animated.View style={[{ width: itemWidth, height: ITEM }, fade]}>
      {active ? <ActiveFill radius={RADIUS} /> : null}
      {mode === "held" && !active ? <View style={[StyleSheet.absoluteFill, styles.held]} /> : null}
      <Animated.View style={lit ? null : rest}>
        <NavFace {...face} ink={lit ? "active" : "rest"} labels={labels} />
      </Animated.View>
      {/* Le texte noir n'existe que barre ouverte : au repli, le blanc est
          déjà réduit à son pictogramme. */}
      {dressed ? (
        <FocusFill progress={p} focused={focused} radius={RADIUS} onSettled={settle}>
          <NavFace {...face} ink="focus" labels={expanded} />
        </FocusFill>
      ) : null}
      {mode ? <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.ring]} /> : null}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  held: { borderRadius: RADIUS, backgroundColor: RAIL_COLORS.fill2 },
  ring: { borderRadius: RADIUS, borderWidth: 4, borderColor: RAIL_COLORS.key },
});
