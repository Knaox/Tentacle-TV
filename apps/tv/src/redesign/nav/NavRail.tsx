import { memo, useEffect, useLayoutEffect, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming } from "react-native-reanimated";
import { RAIL_GROUP_KEY } from "@tentacle-tv/tv-core";
import { FocusGroup } from "../focus/FocusGroup";
import { MOTION_ENABLED } from "../motion/motion";
import { usePresence } from "../motion/useMotion";
import { BRAND_SKIN } from "../skin/skin";
import { SkinProvider } from "../skin/SkinProvider";
import { NavAccountItem } from "./NavAccountItem";
import { NavFrameContext, type NavFrame } from "./navFrame";
import {
  COLLAPSED_WIDTH, EXPANDED_ITEM_WIDTH, EXPANDED_WIDTH, ITEM_WIDTH, LIST_TOP, PAD_X, RAIL_LEFT, SEARCH_TOP, captionIndex, navLayout, railGeometryOf,
} from "./navGeometry";
import { NavItem } from "./NavItem";
import { NavList } from "./NavList";
import { NavPanel } from "./NavPanel";
import { RAIL_VEIL } from "./navSkin";
import type { NavRailProps } from "./navTypes";

export type { NavRailGeometry } from "./navGeometry";
export type { NavAccessory, NavAccount, NavEntry, NavRailProps, NavSwitcher } from "./navTypes";

/**
 * La barre (« Mue TV », `.rail` de l'artefact). Au repos, une colonne d'icônes
 * nues sur la page ; ouverte (le focus y est), un seul panneau de verre, haut
 * comme l'écran, paraît dessous, les libellés avec lui, la page s'assombrit et
 * recule vers la droite (`PageBody`).
 *
 * De haut en bas : Rechercher, puis Accueil, Pour vous, Ma liste, Mes favoris,
 * chaque bibliothèque sous leur intitulé — la liste défile en suivant le focus
 * (`NavList`) quand elle est plus longue que la place. Ancré en bas, jamais
 * caché ni poussé : les demandes en cours (`accessory`), « Changer de profil »
 * sur une TV passée aux profils (`switcher`), et le compte (`NavAccountItem`).
 *
 * Elle porte TOUJOURS les couleurs du thème : la page prend celles du film. Elle
 * se pose sur toutes les pages, fiches comprises (`activeKey` vide) — en dernier
 * dans la page, au-dessus de son contenu. Aucune astuce à côté : l'appui
 * maintenu ouvre le menu d'une entrée (`NavEntryMenu`).
 *
 * Clés de focus : `nav:<entrée>` — `nav:Search`, `nav:Home`, `nav:Library_<id>`,
 * `nav:Requests`, `nav:SwitchProfile`, `nav:Settings` (le compte)… Les ponts de
 * focus de l'intégration se posent sur la géométrie que la vue publie
 * (`onGeometry`).
 */

/** Assez pour que le dernier libellé soit posé (`NavLabel`). */
const CLOCK_MS = 800;

export const NavRail = memo(function NavRail(props: NavRailProps) {
  const { search, entries, account, accessory, switcher, activeKey, heldKey, onGeometry, still = false } = props;
  const expanded = props.expanded || still;
  const { onSelect, onLongPress, onFocusChange } = props;
  // Le panneau et les libellés : montés barre ouverte, et le temps de leur retour.
  const panel = usePresence(expanded, "rail");
  const veil = usePresence(expanded && !still, "railVeil");
  const veilFade = useAnimatedStyle(() => ({ opacity: veil.progress.value }));
  const posed = useSharedValue(1);
  const openness = still ? posed : panel.progress;
  const labels = panel.mounted;
  const clock = useRailClock(expanded && !still);

  const accessoryHeight = accessory?.height ?? 0;
  const hasSwitcher = !!switcher;
  const captionAt = useMemo(() => captionIndex(entries.map((entry) => entry.key)), [entries]);
  const layout = useMemo(
    () => navLayout({ count: entries.length, captionAt, accessoryHeight, switcher: hasSwitcher }),
    [entries.length, captionAt, accessoryHeight, hasSwitcher],
  );
  const frame = useMemo<NavFrame>(
    () => ({ expanded, openness, clock, itemWidth: expanded ? EXPANDED_ITEM_WIDTH : ITEM_WIDTH, labels, activeKey, still }),
    [expanded, openness, clock, labels, activeKey, still],
  );
  useEffect(() => {
    onGeometry?.(railGeometryOf(layout));
  }, [onGeometry, layout]);

  const item = { onSelect, onLongPress, onFocusChange };
  const last = entries.length + (captionAt >= 0 ? 2 : 1);
  const region = [styles.layer, { width: RAIL_LEFT + (expanded ? EXPANDED_WIDTH : COLLAPSED_WIDTH) }];
  const content = (
    <>
      <View style={[styles.slot, { top: SEARCH_TOP }]}>
        <NavItem itemKey={search.key} label={search.label} icon={search.icon} active={search.key === activeKey} rank={0} {...item} />
      </View>
      <View style={[styles.list, { height: layout.viewport }]}>
        <NavList entries={entries} captionAt={captionAt} viewport={layout.viewport} activeKey={activeKey} heldKey={heldKey} {...item} />
      </View>
      {accessory && layout.accessory ? (
        <View style={[styles.slot, { top: layout.accessory.top, height: layout.accessory.height, width: frame.itemWidth }]}>{accessory.node}</View>
      ) : null}
      {switcher && layout.switcherTop !== null ? (
        <View style={[styles.slot, { top: layout.switcherTop }]}>
          <NavItem itemKey={switcher.key} label={switcher.label} icon="users" active={false} rank={last + 1} {...item} />
        </View>
      ) : null}
      <View style={[styles.slot, { top: layout.accountTop }]}>
        <NavAccountItem account={account} active={account.key === activeKey} rank={last + 2} {...item} />
      </View>
    </>
  );
  return (
    <SkinProvider skin={BRAND_SKIN}>
      <NavFrameContext.Provider value={frame}>
        {/* Une vue plein écran posée sur le contenu — la couche de la barre
            comme ce voile, même transparents — empêche le moteur de focus de
            tvOS d'y entrer (mesuré au simulateur). Le voile et le panneau
            n'existent donc que barre ouverte ; l'intégration mène alors de
            la barre au contenu. */}
        {veil.mounted ? <Animated.View pointerEvents="none" style={[styles.veil, veilFade]} /> : null}
        {panel.mounted ? <NavPanel openness={openness} /> : null}
        {/* La barre forme un tout pour le focus (`RAIL_GROUP_KEY`) : la plateforme décide ce qu'il retient. */}
        {still ? (
          <View style={region} pointerEvents="none">{content}</View>
        ) : (
          <FocusGroup focusKey={RAIL_GROUP_KEY} pointerEvents="box-none" style={region}>{content}</FocusGroup>
        )}
      </NavFrameContext.Provider>
    </SkinProvider>
  );
});

/** Les millisecondes écoulées depuis l'ouverture ; à l'arrêt barre fermée, et une fois tout posé. */
function useRailClock(expanded: boolean) {
  const still = useReducedMotion() || !MOTION_ENABLED;
  const clock = useSharedValue(CLOCK_MS);
  useLayoutEffect(() => {
    if (!expanded || still) return;
    clock.value = 0;
    clock.value = withTiming(CLOCK_MS, { duration: CLOCK_MS, easing: Easing.linear });
  }, [expanded, still, clock]);
  return clock;
}

const styles = StyleSheet.create({
  // La région des entrées seulement (voir le voile, plus haut).
  layer: { position: "absolute", left: 0, top: 0, height: 1080 },
  veil: { position: "absolute", left: 0, top: 0, width: 1920, height: 1080, backgroundColor: RAIL_VEIL },
  slot: { position: "absolute", left: RAIL_LEFT + PAD_X },
  list: { position: "absolute", top: LIST_TOP, left: RAIL_LEFT, right: 0 },
});
