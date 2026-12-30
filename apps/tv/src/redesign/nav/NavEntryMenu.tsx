import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { IconName } from "../icons/Icon";
import { ListRow } from "../list/ListRow";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider, useSkin } from "../skin/SkinProvider";
import { EXPANDED_WIDTH, RAIL_LEFT } from "./navGeometry";

/**
 * Le menu d'une entrée de la barre, ouvert par l'appui maintenu (`.org` de
 * l'artefact) : posé à droite de la barre ouverte, quatre lignes — Monter,
 * Descendre, Masquer, Réglages de la navigation. Une action impossible (Monter,
 * déjà en tête) reste à sa place, estompée : le focus ne saute pas quand elle
 * le devient.
 *
 * Aucune décision de focus : l'intégration le pose dans une Modal (le focus
 * n'en sort pas, Retour la referme) et garde ses actions du clic fantôme
 * (le menu s'ouvre sous un OK encore enfoncé).
 *
 * Clés de focus : `nav:menu:<action>` — des clés de la navigation : la barre
 * reste ouverte derrière. Il se pose d'un coup, comme dans l'artefact.
 */

export interface NavMenuItem {
  key: string;
  label: string;
  icon: IconName;
  disabled?: boolean;
}

const MENU = { left: RAIL_LEFT + EXPANDED_WIDTH + 24, top: 330, width: 470, padding: 14, radius: 32 } as const;
const nothing = () => undefined;

export const NavEntryMenu = memo(function NavEntryMenu(props: { items: NavMenuItem[]; onPress?: (key: string) => void }) {
  return <SkinProvider skin={BRAND_SKIN}><Menu {...props} /></SkinProvider>;
});

function Menu({ items, onPress }: { items: NavMenuItem[]; onPress?: (key: string) => void }) {
  const skin = useSkin();
  return (
    <View style={[styles.panel, { backgroundColor: skin.bg2 }]}>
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
  );
}

const styles = StyleSheet.create({
  panel: { position: "absolute", left: MENU.left, top: MENU.top, width: MENU.width, padding: MENU.padding, borderRadius: MENU.radius, borderCurve: "circular" },
});
