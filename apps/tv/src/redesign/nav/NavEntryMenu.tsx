import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import type { IconName } from "../icons/Icon";
import { ListRow } from "../list/ListRow";
import { useEntrance } from "../motion/useMotion";
import { SWAP_FLOOR } from "../motion/useSwap";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider } from "../skin/SkinProvider";
import { text } from "../theme/tokens";
import { MIN_EXPANDED_WIDTH, RAIL_LEFT } from "./navGeometry";
import { RAIL_COLORS } from "./navSkin";

/**
 * Le menu d'une entrée de la navigation, ouvert par l'appui long (`.org` de
 * l'artefact) : posé à droite du rail ouvert, où l'entrée concernée porte le
 * liseré de la couleur vive. En tête, son nom et sa place (« 4 sur 24 ») ;
 * dessous, ce qu'on peut en faire — Déplacer, Monter, Descendre, Masquer, Tout
 * afficher, Réglages de la navigation. Une action impossible (Monter, déjà en
 * tête) reste à sa place, estompée : le focus ne saute pas quand elle le
 * devient.
 *
 * Aucune décision de focus : l'intégration le pose dans une Modal (le focus
 * n'en sort pas, Retour la referme) et garde ses actions du clic fantôme
 * (le menu s'ouvre sous un OK encore enfoncé).
 *
 * Clés de focus : `nav:menu:<action>` — une clé de la navigation : le rail
 * reste ouvert derrière.
 *
 * Il entre en fondu en glissant depuis le rail (`useEntrance`, préréglage
 * `reveal`) — pas une animation de mise en page, sujette à se figer dans une
 * Modal ; jamais tout à fait transparent : tvOS y cherche son focus dès
 * l'ouverture (`SWAP_FLOOR`).
 */

/** Ce dont le menu glisse depuis le rail en entrant, en points. */
const SLIDE = 16;
/** Entre le rail ouvert et le menu. */
const GAP = 24;

export interface NavMenuItem {
  key: string;
  label: string;
  icon: IconName;
  disabled?: boolean;
}

export interface NavEntryMenuProps {
  title: string;
  caption?: string;
  items: NavMenuItem[];
  /** La largeur du rail ouvert (`NavRailGeometry.expandedWidth`) : le menu se pose à sa droite. */
  railWidth?: number;
  onPress?: (key: string) => void;
}

const WIDTH = 520;
const RADIUS = 32;

const nothing = () => undefined;

export const NavEntryMenu = memo(function NavEntryMenu({ title, caption, items, railWidth = MIN_EXPANDED_WIDTH, onPress }: NavEntryMenuProps) {
  const p = useEntrance("reveal");
  const arrive = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, p.value), transform: [{ translateX: -SLIDE * (1 - p.value) }] }));
  return (
    <SkinProvider skin={BRAND_SKIN}>
      <Animated.View style={[styles.layer, arrive]} pointerEvents="box-none">
        <View style={[styles.panel, { marginLeft: RAIL_LEFT + railWidth + GAP }]}>
          <View style={styles.header}>
            <Text style={text.d3} numberOfLines={1}>{title}</Text>
            {caption ? <Text style={text.small}>{caption}</Text> : null}
          </View>
          {items.map((item) => (
            <ListRow
              key={item.key}
              focusKey={`nav:menu:${item.key}`}
              title={item.label}
              icon={item.icon}
              disabled={item.disabled}
              onPress={onPress && !item.disabled ? () => onPress(item.key) : nothing}
            />
          ))}
        </View>
      </Animated.View>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  layer: { ...StyleSheet.absoluteFillObject, justifyContent: "center" },
  panel: { width: WIDTH, borderRadius: RADIUS, padding: 14, backgroundColor: RAIL_COLORS.bg2 },
  header: { paddingHorizontal: 26, paddingTop: 20, paddingBottom: 14, gap: 4 },
});
