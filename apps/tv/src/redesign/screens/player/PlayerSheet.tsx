import { memo, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import type { IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";
import { SIDE_PANEL, SIDE_PANEL_INNER, SidePanel } from "../../panel/SidePanel";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import type { TrackOptionModel } from "./playerTypes";
import { PLAYER, PLAYER_SKIN } from "./surfaces";

/**
 * Le volet d'un choix du lecteur — « Pistes », « Qualité » — : à droite, la
 * vidéo visible à gauche ; un en-tête (la croix Retour, le titre), puis les
 * listes, l'une sous l'autre, ouvertes sur le choix retenu.
 *
 * Clés, pour un volet `p` : `p:close` (la croix) ; groupes `p:panel` — le
 * volet, où l'intégration retient le focus tant qu'il est ouvert — et
 * `p:back`, la marge gauche : GAUCHE depuis n'importe quelle ligne y entre et
 * rejoint la croix. HAUT depuis la première ligne y mène aussi. Une liste
 * nomme ses options `p:<colonne>:<clé>`.
 */

/** La croix, et la place de son libellé (« Retour ») qui paraît dessous. */
const HEADER_MIN = 104;
const TITLE_LEFT = 82;
/** Une ligne à deux étages, le cas courant. */
const ROW_STEP = 99;

/** L'en-tête d'un volet : la croix, le titre, une précision. */
export function SheetHeader({ closeKey, title, note, onClose }: { closeKey: string; title: string; note?: string; onClose?: () => void }) {
  return (
    <View style={styles.header}>
      <BackButton focusKey={closeKey} onPress={onClose} />
      <View style={styles.titles}>
        <DisplayTitle max={62} lines={2} width={SIDE_PANEL_INNER - 20 - TITLE_LEFT}>{title}</DisplayTitle>
        {note ? <Text style={styles.note}>{note}</Text> : null}
      </View>
    </View>
  );
}

/** Le nom d'une liste. */
export function SheetHeading({ title }: { title: string; icon?: IconName }) {
  return <Text style={styles.heading}>{title}</Text>;
}

/** Une liste de choix : son nom (absent quand le volet le dit déjà), puis ses options. */
export const SheetColumn = memo(function SheetColumn({
  title,
  options,
  keyPrefix,
  autoLabel,
  onSelect,
}: {
  title?: string;
  icon?: IconName;
  options: TrackOptionModel[];
  /** `p:<colonne>` — chaque option ajoute `:<clé>`. */
  keyPrefix: string;
  /** Le mot d'un choix fait par le plafond automatique de débit. */
  autoLabel: string;
  onSelect?: (key: string) => void;
}) {
  return (
    <View>
      {title ? <SheetHeading title={title} /> : null}
      {options.map((option) => (
        <ListRow
          key={option.key}
          focusKey={`${keyPrefix}:${option.key}`}
          title={option.label}
          note={[option.detail, ...(option.badges ?? [])].filter(Boolean).join(" · ") || undefined}
          value={option.auto ? autoLabel : undefined}
          selected={option.selected}
          trailingIcon={option.selected ? "check" : undefined}
          onPress={onSelect ? () => onSelect(option.key) : undefined}
        />
      ))}
    </View>
  );
});

/** Entre deux listes, l'espace suffit. */
export function SheetDivider() {
  return null;
}

export const PlayerSheet = memo(function PlayerSheet({
  prefix,
  title = "",
  note,
  entry = 0,
  onClose,
  children,
}: {
  /** `tracks`, `settings` : le préfixe des clés et des groupes. */
  prefix: string;
  title?: string;
  note?: string;
  /** Le rang du choix retenu dans la première liste : le volet s'ouvre dessus. */
  entry?: number;
  onClose?: () => void;
  children: ReactNode;
}) {
  return (
    <FocusGroup focusKey={`${prefix}:panel`} style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <SidePanel skin={PLAYER_SKIN} header={<SheetHeader closeKey={`${prefix}:close`} title={title} note={note} onClose={onClose} />}>
        <ScrollView
          style={styles.scroll}
          contentContainerStyle={styles.lists}
          contentOffset={{ x: 0, y: Math.max(0, entry - 3) * ROW_STEP }}
          showsVerticalScrollIndicator={false}
        >
          {children}
        </ScrollView>
        <FocusGroup focusKey={`${prefix}:back`} style={styles.margin} />
      </SidePanel>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  header: { minHeight: HEADER_MIN, flexDirection: "row", gap: TITLE_LEFT - 60, paddingHorizontal: 20 },
  titles: { flex: 1, paddingBottom: 26 },
  note: { ...fonts.text[500], fontSize: 25, lineHeight: 34, marginTop: 10, color: PLAYER.ink3 },
  heading: { ...fonts.text[600], fontSize: 23, lineHeight: 32, paddingTop: 26, paddingBottom: 8, paddingHorizontal: 26, color: PLAYER.ink3 },
  // Jusqu'au bord du volet : une liste qui continue ne se coupe pas dans le vide.
  scroll: { flex: 1, marginBottom: -SIDE_PANEL.padBottom },
  lists: { paddingBottom: SIDE_PANEL.padBottom },
  // Le bord du volet, à gauche des lignes, sans en toucher une.
  margin: { position: "absolute", left: -SIDE_PANEL.padX, top: 0, bottom: 0, width: SIDE_PANEL.padX - 4 },
});
