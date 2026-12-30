import { memo, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { FocusGroup } from "../../focus/FocusGroup";
import { ListRow } from "../../list/ListRow";
import { SIDE_PANEL, SidePanel } from "../../panel/SidePanel";
import { fonts } from "../../theme/tokens";
import type { TrackOptionModel } from "./playerTypes";
import { PLAYER, PLAYER_SKIN } from "./surfaces";

/**
 * Le volet d'un choix du lecteur — « Pistes », « Qualité » — : à droite, la
 * vidéo visible à gauche ; un titre, puis les listes, l'une sous l'autre,
 * ouvertes sur le choix retenu. Retour le ferme.
 *
 * Clés, pour un volet `p` : une liste nomme ses options `p:<colonne>:<clé>` ;
 * groupe `p:panel` — le volet, où l'intégration retient le focus tant qu'il
 * est ouvert.
 */

/** Une ligne à deux étages, le cas courant. */
const ROW_STEP = 101;

/** Une liste de choix : son nom (absent quand le volet le dit déjà), puis ses options. */
export const SheetColumn = memo(function SheetColumn({ title, options, keyPrefix, autoLabel, onSelect }: {
  title?: string;
  options: TrackOptionModel[];
  /** `p:<colonne>` — chaque option ajoute `:<clé>`. */
  keyPrefix: string;
  /** Le mot d'un choix fait par le plafond automatique de débit. */
  autoLabel: string;
  onSelect?: (key: string) => void;
}) {
  return (
    <View>
      {title ? <Text style={styles.heading}>{title}</Text> : null}
      {options.map((option) => (
        <ListRow
          key={option.key}
          focusKey={`${keyPrefix}:${option.key}`}
          title={option.label}
          note={option.detail}
          value={option.auto ? autoLabel : undefined}
          selected={option.selected}
          trailingIcon={option.selected ? "check" : undefined}
          onPress={onSelect ? () => onSelect(option.key) : undefined}
        />
      ))}
    </View>
  );
});

export const PlayerSheet = memo(function PlayerSheet({ prefix, title, note, entry = 0, children }: {
  /** `tracks`, `settings` : le préfixe des clés et du groupe. */
  prefix: string;
  title: string;
  note?: string;
  /** Le rang du choix retenu dans la première liste : le volet s'ouvre dessus. */
  entry?: number;
  children: ReactNode;
}) {
  return (
    <FocusGroup focusKey={`${prefix}:panel`} style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <SidePanel skin={PLAYER_SKIN} title={title} note={note}>
        <ScrollView
          style={styles.scroll}
          contentContainerStyle={[styles.lists, note ? styles.noted : null]}
          contentOffset={{ x: 0, y: Math.max(0, entry - 3) * ROW_STEP }}
          showsVerticalScrollIndicator={false}
        >
          {children}
        </ScrollView>
      </SidePanel>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  heading: { ...fonts.text[600], fontSize: 23, lineHeight: 33, paddingTop: 26, paddingBottom: 8, paddingHorizontal: 26, color: PLAYER.ink3 },
  // Jusqu'au bord du volet : une liste qui continue ne se coupe pas dans le vide.
  scroll: { flex: 1, marginBottom: -SIDE_PANEL.padBottom },
  lists: { paddingBottom: SIDE_PANEL.padBottom },
  /** Sous une note, les demi-points de l'en-tête s'arrondissent vers le haut. */
  noted: { paddingTop: 0.5 },
});
