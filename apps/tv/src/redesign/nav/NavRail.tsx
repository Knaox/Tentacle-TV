import { memo, useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { RAIL_GROUP_KEY, railMaxOffset } from "@tentacle-tv/tv-core";
import { FocusGroup } from "../focus/FocusGroup";
import type { IconName } from "../icons/Icon";
import { usePresence } from "../motion/useMotion";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider } from "../skin/SkinProvider";
import { NavAccountItem } from "./NavAccountItem";
import { NavFrameContext, type NavFrame } from "./navFrame";
import {
  COLLAPSED_WIDTH,
  ITEM_WIDTH,
  LIST_TOP,
  PAD_X,
  RAIL_LEFT,
  SEARCH_TOP,
  captionIndex,
  expandedItemWidth,
  labelWidthOf,
  listGeometry,
  navExpandedWidth,
  navLayout,
  railGeometryOf,
  slotCount,
  slotOf,
  type NavRailGeometry,
  type NavTextWidths,
} from "./navGeometry";
import { HINTS_GAP, NavHints } from "./NavHints";
import { NavItem } from "./NavItem";
import type { NavHint } from "./NavLegend";
import { NavList } from "./NavList";
import { NavPanel } from "./NavPanel";
import { RAIL_VEIL } from "./navSkin";
import { NavTextMeasure } from "./NavTextMeasure";

export type { NavHint } from "./NavLegend";
export type { NavRailGeometry } from "./navGeometry";

/**
 * La barre (« Mue TV », `.rail` de l'artefact). Au repos, une colonne
 * d'icônes nues sur la page ; ouverte (le focus y est), un seul panneau de
 * verre, haut comme l'écran, paraît dessous, les libellés avec lui, et la page
 * s'assombrit (`navGeometry.ts`).
 *
 * De haut en bas : Rechercher, puis Accueil, Pour vous, Ma liste, Favoris,
 * chaque bibliothèque sous leur intitulé, « Tout afficher » quand une entrée est masquée — la
 * liste défile en suivant le focus (`NavList`) quand elle est plus longue que
 * la place. Ancré en bas, le bloc du profil, jamais caché ni poussé : les
 * demandes en cours quand il y en a (`accessory`), « Changer de profil » sur
 * une TV passée aux profils (`switcher`), et le compte (`NavAccountItem`).
 *
 * Elle porte TOUJOURS les couleurs de la marque : la page prend celles du
 * film, la barre reste à Tentacle (`navSkin.ts`).
 *
 * Ouverte, elle prend la largeur de son intitulé le plus long, mesurée
 * (`NavTextMeasure`) et bornée. À droite, les astuces (`NavHints`) : pendant un
 * déplacement, la bulle de ses touches ; sinon, quand l'intégration le dit
 * (tv-core `nav/railHint`), « Maintenir OK : organiser » à côté de l'entrée
 * organisable focalisée et « ◀ Réglages » à hauteur du profil.
 *
 * L'organisation se voit ici, se décide à l'intégration : `heldKey` (le menu
 * d'appui long de cette entrée est ouvert), `movingKey` (on la déplace).
 *
 * Clés de focus : `nav:<entrée>` — `nav:Search`, `nav:Home`,
 * `nav:Library_<id>`, `nav:RailShowAll`, `nav:SwitchProfile`, `nav:Settings` (le compte)…
 * Les ponts de focus de l'intégration se posent sur la géométrie que la vue
 * publie (`onGeometry`).
 */

export interface NavEntry {
  key: string;
  label: string;
  icon: IconName;
}

/** Le compte et ses réglages : son portrait, son nom, et dessous ce qu'on y trouve. */
export interface NavAccount {
  key: string;
  label: string;
  caption?: string;
  icon: IconName;
  /** Le portrait de qui regarde (sans image : son initiale sur sa couleur) ; absent, l'engrenage. */
  portrait?: { uri?: string; color: FamilyProfileColor | null } | null;
}

/** Un profil de cette TV, pour qui le montre. */
export interface StackProfile {
  id: string;
  name: string;
  color: FamilyProfileColor;
  avatarUri?: string;
}

/**
 * « Changer de profil » (Famille) : juste au-dessus du compte ; « +N », les
 * autres profils de la TV (tv-core `railSwitcherSummary`).
 */
export interface NavSwitcher {
  key: string;
  label: string;
  current: StackProfile | null;
  badge: string | null;
}

/**
 * Ce qui se pose au-dessus du profil — l'élément des demandes en cours
 * (Vigie). Sa hauteur est réservée par la géométrie (64 : celle d'une entrée ;
 * bornée à `ACCESSORY_MAX`) ; il lit l'état du rail par `useNavFrame`.
 */
export interface NavAccessory {
  height: number;
  node: ReactNode;
}

export interface NavRailProps {
  /** Rechercher : à part, en tête, fixe. */
  search: NavEntry;
  /** Ce qui défile : Accueil… les bibliothèques, « Tout afficher ». */
  entries: NavEntry[];
  /** Le compte, tout en bas. */
  account: NavAccount;
  /** Au-dessus du profil. */
  accessory?: NavAccessory | null;
  activeKey: string;
  expanded: boolean;
  /** « Changer de profil », au-dessus du compte ; absent hors Famille. */
  switcher?: NavSwitcher | null;
  /** La légende du rail ouvert — seulement pendant un déplacement, ses touches. */
  hints?: NavHint[];
  /** « Maintenir OK : organiser », à côté de l'entrée qu'elle concerne — quand l'intégration le dit. */
  organizeHint?: { entryKey: string; label: string } | null;
  /** « ◀ Réglages », à hauteur du profil — quand l'intégration le dit. */
  settingsHint?: { label: string } | null;
  heldKey?: string | null;
  movingKey?: string | null;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
  /** Rappelé à chaque changement de géométrie (bibliothèques, langue, élément du profil). */
  onGeometry?: (geometry: NavRailGeometry) => void;
}

const sameWidths = (a: NavTextWidths | null, b: NavTextWidths) => !!a && a.label === b.label && a.caption === b.caption;

export const NavRail = memo(function NavRail(props: NavRailProps) {
  const { search, entries, account, accessory, switcher, activeKey, expanded, hints, organizeHint, settingsHint, heldKey, movingKey, onGeometry } = props;
  const { onSelect, onLongPress, onFocusChange } = props;
  // Le panneau et les libellés : montés barre ouverte, et le temps de leur retour.
  const panel = usePresence(expanded, "unfold");
  const veil = usePresence(expanded, "veil");
  const veilFade = useAnimatedStyle(() => ({ opacity: veil.progress.value }));
  const openness = panel.progress;
  const labels = panel.mounted;

  const accessoryHeight = accessory?.height ?? 0;
  const hasSwitcher = !!switcher;
  const captionAt = useMemo(() => captionIndex(entries.map((entry) => entry.key)), [entries]);
  const slots = slotCount(entries.length, captionAt);
  const layout = useMemo(() => navLayout({ count: slots, accessoryHeight, switcher: hasSwitcher }), [slots, accessoryHeight, hasSwitcher]);
  const listScroll = useSharedValue(0);
  const scrolls = railMaxOffset(slots, listGeometry(layout.viewport)) > 0;
  const [widths, setWidths] = useState<NavTextWidths | null>(null);
  const onMeasure = useCallback((next: NavTextWidths) => setWidths((previous) => (sameWidths(previous, next) ? previous : next)), []);
  const expandedWidth = navExpandedWidth(widths);
  const openItemWidth = expandedItemWidth(expandedWidth);
  const frame = useMemo<NavFrame>(
    () => ({ expanded, openness, itemWidth: expanded ? openItemWidth : ITEM_WIDTH, labels, labelWidth: labelWidthOf(openItemWidth) }),
    [expanded, openness, openItemWidth, labels],
  );

  useEffect(() => {
    onGeometry?.(railGeometryOf(layout, expandedWidth));
  }, [onGeometry, layout, expandedWidth]);

  // Sa pastille (« +3 ») prend de la place à côté du libellé : elle se mesure avec lui.
  const switcherLabel = switcher ? [switcher.label, switcher.badge].filter(Boolean).join("     ") : undefined;
  const texts = useMemo(
    () => [search.label, ...entries.map((entry) => entry.label), ...(switcherLabel ? [switcherLabel] : []), account.label],
    [search.label, entries, switcherLabel, account.label],
  );
  const hintIndex = organizeHint ? entries.findIndex((entry) => entry.key === organizeHint.entryKey) : -1;
  const captions = useMemo(() => (account.caption ? [account.caption] : []), [account.caption]);

  const item = { onSelect, onLongPress, onFocusChange };
  return (
    <SkinProvider skin={BRAND_SKIN}>
      <NavFrameContext.Provider value={frame}>
        {/* Une vue plein écran posée sur le contenu — la couche de la barre
            comme ce voile, même transparents — empêche le moteur de focus de
            tvOS d'y entrer (mesuré au simulateur). Le voile et le panneau
            n'existent donc que barre ouverte ; l'intégration mène alors du
            rail au contenu. */}
        {veil.mounted ? <Animated.View pointerEvents="none" style={[styles.veil, veilFade]} /> : null}
        {panel.mounted ? <NavPanel width={expandedWidth} openness={openness} /> : null}
        {/* Le rail forme un tout pour le focus (`RAIL_GROUP_KEY`) : la plateforme décide ce qu'il retient. */}
        <FocusGroup
          focusKey={RAIL_GROUP_KEY}
          pointerEvents="box-none"
          style={[styles.layer, { width: RAIL_LEFT + (expanded ? expandedWidth : COLLAPSED_WIDTH) }]}
        >
          <View style={[styles.slot, { top: SEARCH_TOP }]}>
            <NavItem itemKey={search.key} label={search.label} icon={search.icon} active={search.key === activeKey} {...item} />
          </View>
          <View style={[styles.list, { height: layout.viewport }]}>
            <NavList
              entries={entries}
              captionAt={captionAt}
              viewport={layout.viewport}
              scrolls={scrolls}
              activeKey={activeKey}
              heldKey={heldKey}
              movingKey={movingKey}
              scrollY={listScroll}
              {...item}
            />
          </View>
          {accessory && layout.accessory ? (
            <View style={[styles.slot, { top: layout.accessory.top, height: layout.accessory.height, width: frame.itemWidth }]}>{accessory.node}</View>
          ) : null}
          {switcher && layout.switcherTop !== null ? (
            <View style={[styles.slot, { top: layout.switcherTop }]}>
              <NavItem itemKey={switcher.key} label={switcher.label} icon="users" badge={switcher.badge} active={false} {...item} />
            </View>
          ) : null}
          <View style={[styles.slot, { top: layout.accountTop }]}>
            <NavAccountItem account={account} active={account.key === activeKey} {...item} />
          </View>
        </FocusGroup>
        <NavHints
          moveHints={hints}
          organize={organizeHint}
          settings={settingsHint}
          organizeSlot={slotOf(hintIndex, captionAt)}
          layout={layout}
          left={RAIL_LEFT + expandedWidth + HINTS_GAP}
          openness={openness}
          listScroll={listScroll}
          expanded={expanded}
          labels={labels}
        />
        <NavTextMeasure labels={texts} captions={captions} onMeasure={onMeasure} />
      </NavFrameContext.Provider>
    </SkinProvider>
  );
});

const styles = StyleSheet.create({
  // La région des entrées seulement (voir le voile, plus haut).
  layer: { position: "absolute", left: 0, top: 0, height: 1080 },
  veil: { position: "absolute", left: 0, top: 0, width: 1920, height: 1080, backgroundColor: RAIL_VEIL },
  slot: { position: "absolute", left: RAIL_LEFT + PAD_X },
  list: { position: "absolute", top: LIST_TOP, left: RAIL_LEFT, right: 0 },
});
