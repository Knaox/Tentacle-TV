import { memo, useCallback } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useFocusDressing } from "../cards/CardFocusDressing";
import { FocusTarget } from "../focus/FocusTarget";
import { useFocusProgress } from "../focus/useFocusProgress";
import type { IconName } from "../icons/Icon";
import { ActiveFill, FocusFill, NavFace } from "./NavFace";
import { useNavFrame } from "./navFrame";
import { ITEM } from "./navGeometry";
import { REST_OPACITY } from "./navSkin";

/**
 * Une entrée de la barre : une icône nue quand la barre est repliée, l'icône et
 * son libellé quand elle s'ouvre. L'entrée de la page courante porte le dégradé
 * du thème ; celle qui a le focus devient blanche, texte noir. Rien ne grossit.
 *
 * Sa largeur, son ouverture et l'apparition de son libellé viennent de la barre
 * (`useNavFrame`).
 *
 * `fade` : le fondu du défilement, posé sur le dessin seulement — la cible
 * focalisable, elle, reste opaque (le moteur de focus l'ignore sinon).
 *
 * Le blanc du focus et son dessin noir (pictogramme, libellé) n'existent
 * qu'avec le focus et le temps de son retour (`FocusFill`) : au repos, il vaut
 * zéro. Monté pour chaque entrée, il doublait la barre.
 */

export interface NavItemProps {
  itemKey: string;
  label: string;
  icon: IconName;
  /** Ce qui attend derrière l'entrée, barre ouverte (« 2 »). */
  badge?: string | null;
  active: boolean;
  /** Son pictogramme garde son trait sur la page courante (le sablier des demandes). */
  outlined?: boolean;
  /** Son rang dans la barre, de haut en bas. */
  rank: number;
  fade?: StyleProp<ViewStyle>;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
}

export const NAV_RADIUS = TV_STAGE.nav.itemRadius;

export const NavItem = memo(function NavItem(props: NavItemProps) {
  const { itemKey, label, badge, onSelect, onLongPress, onFocusChange } = props;
  const press = useCallback(() => onSelect?.(itemKey), [onSelect, itemKey]);
  const longPress = useCallback(() => onLongPress?.(itemKey), [onLongPress, itemKey]);
  const focusChange = useCallback((focused: boolean) => onFocusChange?.(itemKey, focused), [onFocusChange, itemKey]);
  if (useNavFrame().still) return <Body {...props} focused={false} />;
  return (
    <FocusTarget
      focusKey={`nav:${itemKey}`}
      form="row"
      onPress={onSelect ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onFocusChange={focusChange}
      accessibilityLabel={badge ? `${label}, ${badge}` : label}
    >
      {(focused) => <Body {...props} focused={focused} />}
    </FocusTarget>
  );
});

function Body({ active, outlined = false, fade, focused, label, badge, icon, rank }: NavItemProps & { focused: boolean }) {
  const { expanded, openness, itemWidth, labels } = useNavFrame();
  const p = useFocusProgress(focused, "fill");
  const rest = useAnimatedStyle(() => ({ opacity: REST_OPACITY + (1 - REST_OPACITY) * Math.min(1, openness.value) }));
  // Sous le blanc posé, le dégradé s'en va : il en bordait les coins d'un filet violet.
  const under = useAnimatedStyle(() => ({ opacity: p.value > 0.99 ? 0 : 1 }));
  const [dressed, settle] = useFocusDressing(focused);
  const face = { icon, label, badge, filled: active && !outlined, width: itemWidth, rank };
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} style={[{ width: itemWidth, height: ITEM }, fade]}>
      {active ? <Animated.View style={[StyleSheet.absoluteFill, under]}><ActiveFill radius={NAV_RADIUS} width={itemWidth} /></Animated.View> : null}
      {/* Repliée, chaque entrée est estompée en permanence, sur toutes les pages : sans opacité de GROUPE, qui demanderait
          une surface par pictogramme, à chaque image. Rien ne s'y recouvre : le dessin est le même. */}
      <Animated.View needsOffscreenAlphaCompositing={false} style={active ? null : rest}>
        <NavFace {...face} ink={active ? "active" : "rest"} labels={labels} />
      </Animated.View>
      {/* Le texte noir n'existe que barre ouverte : au repli, le blanc est
          déjà réduit à son pictogramme. */}
      {dressed ? (
        <FocusFill progress={p} focused={focused} radius={NAV_RADIUS} onSettled={settle}>
          <NavFace {...face} ink="focus" labels={expanded} />
        </FocusFill>
      ) : null}
    </Animated.View>
  );
}
