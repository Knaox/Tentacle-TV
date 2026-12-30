import { memo, useCallback, useMemo, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import type { ArtworkPalette } from "../color/artworkPalette";
import { FocusTarget } from "../focus/FocusTarget";
import { CARD_FOCUS_SCALE } from "./cardFocus";

/**
 * L'ossature d'une carte focalisable : sa LÉGENDE, puis sa cible
 * (`FocusTarget form="card"`), qui couvre la carte entière — image et légende
 * — mais ne porte que l'IMAGE.
 *
 * - Rien ne recouvre la cible : tvOS ne propose pas au focus un élément
 *   recouvert par ce qui dessine, et fait défiler jusqu'à rendre visible tout
 *   le cadre de la cible — la légende avec l'image.
 * - Seule l'image suit le pouce : la parallaxe d'Apple TV se joue sur la vue
 *   focalisée ; la légende, dessinée avant la cible et hors d'elle, ne
 *   s'incline jamais.
 *
 * La cellule a toujours la taille de la carte au repos : rien ne grandit dans
 * la mise en page (l'aperçu se joue dans la zone fixe en haut de l'écran) —
 * HAUT et BAS partent toujours du centre de la carte, un changement de focus
 * ne remet rien en page.
 *
 * Ce que la carte dessine hors de la cible (légende, indication) lit son focus
 * chez l'appelant (`useCardFocused`), qui passe ici `onTargetFocusChange`.
 */

export interface CardShellProps {
  focusKey?: string;
  /** La largeur de la carte (la cellule). */
  width: number;
  /** La hauteur de l'image : la légende commence dessous. */
  frameHeight: number;
  /** L'image (`CardFrame`…), dessinée DANS la cible, en haut. */
  frame: ReactNode;
  /** L'image centrée dans la largeur (un portrait rond dans sa cellule). */
  centerFrame?: boolean;
  /** La carte focalisée passe devant ses voisines (son ombre n'est pas recouverte). */
  front?: boolean;
  onPress?: () => void;
  onLongPress?: () => void;
  onTargetFocusChange: (focused: boolean) => void;
  accessibilityLabel?: string;
  /** L'image de la carte, qui s'envole vers la page que OK ouvre (`motion/ArrivalPage`) ; sans : la page arrive en fondu. */
  flightUri?: string | null;
  /** Sa largeur, quand elle dépasse la carte à droite : une carte ouverte. */
  flightWidth?: number;
  /** Les couleurs de cette image : la page qui s'ouvre les porte aussitôt. */
  flightPalette?: ArtworkPalette;
  /** Comment l'image grandit sous le focus, si ce n'est pas comme un `CardFrame` : d'un bloc avec une carte ouverte, large de `span`. */
  flightLift?: { scale: number; span: number };
  style?: StyleProp<ViewStyle>;
  /** La légende, dessinée SOUS la cible. */
  children?: ReactNode;
}

export const CardShell = memo(function CardShell(props: CardShellProps) {
  const { focusKey, width, frameHeight, frame, centerFrame = false, front, onPress, onLongPress, onTargetFocusChange, accessibilityLabel, flightUri, flightWidth, flightLift, flightPalette, style, children } = props;
  const renderFrame = useCallback(
    () => (centerFrame ? <View style={styles.center}>{frame}</View> : frame),
    [centerFrame, frame],
  );
  const { scale = CARD_FOCUS_SCALE, span } = flightLift ?? {};
  const flight = useMemo(
    () => (flightUri ? { uri: flightUri, height: frameHeight, width: flightWidth, palette: flightPalette, scale, span } : undefined),
    [flightUri, frameHeight, flightWidth, flightPalette, scale, span],
  );
  return (
    // Jamais aplatie (`collapsable={false}`) : sur Android, `zIndex` posé au
    // focus ferait créer la vue et re-parenter la cible — qui perdait le focus.
    <View collapsable={false} style={[{ width }, front && styles.front, style]}>
      {/* La place de l'image : elle se dessine dans la cible, plus bas. */}
      <View style={{ height: frameHeight }} />
      {children}
      {/* En DERNIER : rien ne recouvre la cible. L'appui (OK enfoncé) qu'elle
          tient, l'image le lit (`usePressProgress`). */}
      <FocusTarget
        focusKey={focusKey}
        form="card"
        onPress={onPress}
        onLongPress={onLongPress}
        onFocusChange={onTargetFocusChange}
        accessibilityLabel={accessibilityLabel}
        flight={flight}
        style={StyleSheet.absoluteFill}
      >
        {renderFrame}
      </FocusTarget>
    </View>
  );
});

const styles = StyleSheet.create({
  front: { zIndex: 10 },
  center: { alignItems: "center" },
});
