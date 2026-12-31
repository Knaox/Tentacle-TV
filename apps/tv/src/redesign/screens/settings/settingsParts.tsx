import { Children, createContext, Fragment, isValidElement, memo, useContext, type ReactElement, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { settingsRowKey } from "@tentacle-tv/tv-core";
import { Icon, type IconName } from "../../icons/Icon";
import { ICON_ALPHA, LIST_ROW, ListRow } from "../../list/ListRow";
import { Rise, RiseGroup } from "../../motion/rise";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, text } from "../../theme/tokens";
import { chosenLabel } from "./settingsChoices";
import type { ChoiceListModel, SettingKey } from "./settingsTypes";
import { READABLE } from "../../text/readable";

/**
 * Les pièces d'un panneau des réglages (« Mue TV », `.split`, `.cap2`) : son
 * titre, l'intitulé d'un groupe, et UNE sorte de ligne (`list/ListRow`) — un
 * choix (`ValueRow`), une bascule (`ToggleRow`), un geste. Tout se cale sur la
 * même marge de texte (`LIST_ROW.padX`), sans cadre ni carte.
 */

/** La largeur d'une ligne (`.in2` : 1010, dont 6 de marge de chaque côté). */
export const LINES_WIDTH = 998;

/** Un titre `text.d1` : sa boîte (139, la hauteur de la police) rentre dans les 104,4 de l'artefact. */
export const TITLE_BOX = { marginTop: -18, marginBottom: -16.6 } as const;

/** Le panneau arrive-t-il avec la page (`false`), ou parce qu'on a changé de rubrique (`true`) ? */
const TabChangeContext = createContext(false);

/**
 * Un panneau change : ses morceaux montent l'un après l'autre (`ON.tab` de
 * l'artefact : 18 points, 18 ms d'écart). À l'arrivée de la page, il monte d'un
 * bloc avec elle, un pas après la colonne des rubriques.
 */
export function PanelArrival({ changed, children }: { changed: boolean; children: ReactNode }) {
  const inner = <TabChangeContext.Provider value={changed}>{children}</TabChangeContext.Provider>;
  return changed ? <RiseGroup delayMs={0} dy={18} stepMs={18}>{inner}</RiseGroup> : inner;
}

/** Un morceau plus large que les lignes (les vignettes des thèmes). */
export function Wide({ children }: { children: ReactNode }) {
  return <>{children}</>;
}

/** Les morceaux d'un panneau, fragments dépliés, chacun avec une clé qui ne change pas quand un voisin paraît. */
function piecesOf(children: ReactNode, path = ""): { key: string; piece: ReactElement }[] {
  return Children.toArray(children).flatMap((child) => {
    if (!isValidElement<{ children?: ReactNode }>(child)) return [];
    const key = `${path}${child.key}`;
    return child.type === Fragment ? piecesOf(child.props.children, key) : [{ key, piece: child }];
  });
}

/** Le corps d'un panneau : chaque morceau monte à son tour. Un fondu par ligne, jamais un seul de la taille du panneau. */
export function PanelBody({ children }: { children: ReactNode }) {
  const changed = useContext(TabChangeContext);
  return (
    <>
      {piecesOf(children).map(({ key, piece }, index) => (
        <Rise key={key} index={changed ? index : 1} style={piece.type === Wide ? undefined : styles.piece}>{piece}</Rise>
      ))}
    </>
  );
}

/** Le titre d'un panneau, et la phrase qui le suit sur trois pages. `gap` : l'espace avant la suite. */
export const PanelTitle = memo(function PanelTitle({ title, lead, gap = 26, leadWidth }: { title: string; lead?: string; gap?: number; leadWidth?: number }) {
  const skin = useSkin();
  return (
    <>
      <Text style={[text.d1, styles.title, { color: skin.ink, marginBottom: TITLE_BOX.marginBottom + gap }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.6}>{title}</Text>
      {lead ? <Text style={[styles.lead, { color: skin.ink2, maxWidth: leadWidth }]}>{lead}</Text> : null}
    </>
  );
});

/** « https://tentacle.exemple.fr » se lit « tentacle.exemple.fr ». */
export const hostOf = (url: string): string => url.replace(/^https?:\/\//, "").replace(/\/+$/, "");

/** L'intitulé d'un groupe de lignes (`.cap2`). */
export const GroupTitle = memo(function GroupTitle({ title }: { title: string }) {
  const skin = useSkin();
  return <Text style={[styles.group, { color: skin.ink3 }]} numberOfLines={1}>{title}</Text>;
});

/** Un réglage à choix : son nom, une phrase au plus, la valeur retenue ; OK ouvre le volet. */
export const ValueRow = memo(function ValueRow({ setting, title, note, icon, list, active, onOpen }: {
  setting: SettingKey;
  title: string;
  note?: string;
  icon?: IconName;
  /** Sa liste (`settingChoices`) : la ligne en dit la valeur retenue. */
  list: ChoiceListModel | null;
  /** La valeur dit un état posé (« Activé »). */
  active?: boolean;
  onOpen?: (setting: SettingKey) => void;
}) {
  if (!list) return null;
  return (
    <ListRow
      focusKey={settingsRowKey(setting)}
      icon={icon}
      title={title}
      note={note}
      value={chosenLabel(list)}
      valueActive={active}
      onPress={onOpen ? () => onOpen(setting) : undefined}
    />
  );
});

/**
 * Ce qu'on vient lire, sans rien pouvoir y faire (« Appareil  Apple TV ») : le
 * dessin exact d'une ligne, jamais une cible — on ne focalise pas du texte.
 */
export const InfoLine = memo(function InfoLine({ label, value, icon, note }: { label: string; value: string; icon?: IconName; note?: string }) {
  const skin = useSkin();
  return (
    <View style={[styles.info, { minHeight: note ? LIST_ROW.noteHeight : LIST_ROW.minHeight }]} {...READABLE} accessibilityLabel={`${label}, ${value}`}>
      {icon ? <View style={styles.infoIcon}><Icon name={icon} size={35} color={alpha(skin.ink, ICON_ALPHA)} /></View> : null}
      <View style={styles.infoTexts}>
        <Text style={[styles.infoLabel, { color: skin.ink }]} numberOfLines={1}>{label}</Text>
        {note ? <Text style={[styles.infoNote, { color: skin.ink3 }]}>{note}</Text> : null}
      </View>
      <Text style={[styles.infoValue, { color: skin.ink2 }]} numberOfLines={1}>{value}</Text>
    </View>
  );
});

const GUTTER = LIST_ROW.padX;

const styles = StyleSheet.create({
  piece: { width: LINES_WIDTH },
  title: { marginHorizontal: GUTTER, marginTop: TITLE_BOX.marginTop },
  lead: { ...fonts.medium, fontSize: 28, lineHeight: 39.7, marginTop: -1, marginBottom: 26.5, marginHorizontal: GUTTER },
  // Sa hauteur EXACTE (26 + 32,66 + 8) : le texte, lui, s'arrondit au point.
  group: { ...fonts.semibold, fontSize: 23, lineHeight: 31, height: 66.66, paddingTop: 26, paddingHorizontal: GUTTER },
  info: { flexDirection: "row", alignItems: "center", gap: 22, paddingVertical: 14, paddingHorizontal: GUTTER },
  infoIcon: { height: 36 },
  infoTexts: { flex: 1, paddingBottom: 2 },
  infoLabel: { ...fonts.semibold, fontSize: 28, lineHeight: 38 },
  infoNote: { ...fonts.medium, fontSize: 23, lineHeight: 31, marginTop: 3 },
  infoValue: { ...fonts.semibold, fontSize: 25, lineHeight: 35, paddingBottom: 1, maxWidth: "62%", textAlign: "right" },
});
