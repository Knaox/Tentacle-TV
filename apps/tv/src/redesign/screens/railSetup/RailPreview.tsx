import { Fragment, memo, useEffect } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import Animated, { FadeIn, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { RAIL_HOME_KEY } from "@tentacle-tv/tv-core";
import { GlassSurface } from "../../glass/GlassSurface";
import { useNativeGlassBacking } from "../../glass/glassBacking";
import { EASE, MOTION_ENABLED } from "../../motion/motion";
import { ActiveFill, NavFace } from "../../nav/NavFace";
import {
  ITEM, ITEM_GAP, LIST_TOP, MARGIN_BOTTOM, MIN_EXPANDED_WIDTH, PAD_X, PANEL_RADIUS, PANEL_TOP, PITCH, RAIL_LEFT, SEARCH_TOP,
  captionIndex, expandedItemWidth, ICON_PAD, labelWidthOf, slotCount, slotOf,
} from "../../nav/navGeometry";
import { RAIL_COLORS } from "../../nav/navSkin";
import { navText } from "../../nav/navText";
import type { RailPreviewEntry } from "./railSetupTypes";

/**
 * La barre, OUVERTE, à sa place exacte et dans son dessin (`nav/NavFace`,
 * `nav/navGeometry`) : Rechercher, Accueil, puis ce qui sera affiché, dans
 * l'ordre. Elle suit la liste en direct : une bibliothèque épinglée y entre en
 * fondu, celle qu'on survole s'y éclaire, celle qu'on déplace y porte le
 * liseré de la couleur vive.
 *
 * Rien n'y est focalisable : c'est un dessin. Avec beaucoup d'entrées, la
 * liste suit l'entrée éclairée.
 */

const ITEM_WIDTH = expandedItemWidth(MIN_EXPANDED_WIDTH);
const LABEL_WIDTH = labelWidthOf(ITEM_WIDTH);
const RADIUS = TV_STAGE.nav.itemRadius;
/** La hauteur visible de la liste : du haut de la vraie, au bas du panneau. */
const LIST_MAX = 1080 - MARGIN_BOTTOM - (SEARCH_TOP - PANEL_TOP) - LIST_TOP;
const SCROLL_MS = 240;

/** Le décalage qui garde l'entrée éclairée au milieu de la liste visible, sans dépasser ses bords. */
function listOffset(index: number, count: number): number {
  const content = count * PITCH - ITEM_GAP;
  if (index < 0 || content <= LIST_MAX) return 0;
  const centered = index * PITCH - (LIST_MAX - ITEM) / 2;
  return Math.min(Math.max(0, centered), content - LIST_MAX);
}

export const RailPreview = memo(function RailPreview({ entries, focusedKey, movingKey }: {
  /** Rechercher en tête, puis Accueil et ce qui sera affiché. */
  entries: RailPreviewEntry[];
  /** La bibliothèque que le focus vise dans la liste : éclairée ici. */
  focusedKey: string | null;
  movingKey: string | null;
}) {
  const { t } = useTranslation("nav");
  const [search, ...list] = entries;
  const captionAt = captionIndex(list.map((entry) => entry.key));
  const backing = useNativeGlassBacking("strong");
  const lit = movingKey ?? focusedKey;
  const offset = listOffset(slotOf(list.findIndex((entry) => entry.key === lit), captionAt), slotCount(list.length, captionAt));
  const scroll = useSharedValue(offset);
  useEffect(() => {
    scroll.value = MOTION_ENABLED ? withTiming(offset, { duration: SCROLL_MS, easing: EASE.out }) : offset;
  }, [offset, scroll]);
  const listStyle = useAnimatedStyle(() => ({ transform: [{ translateY: -scroll.value }] }));

  return (
    <View style={styles.panel} pointerEvents="none">
      <View style={[StyleSheet.absoluteFill, styles.base, backing]} />
      <GlassSurface radius={PANEL_RADIUS} tone="strong" style={StyleSheet.absoluteFill} />
      {search ? <View style={styles.search}><PreviewItem entry={search} /></View> : null}
      <View style={styles.window}>
        <Animated.View style={listStyle}>
          {list.map((entry, index) => (
            <Fragment key={entry.key}>
              {index === captionAt ? (
                <View style={styles.caption}>
                  <Text style={[navText.section, { color: RAIL_COLORS.ink3 }]} numberOfLines={1}>{t("libraries")}</Text>
                </View>
              ) : null}
              <PreviewItem entry={entry} lit={entry.key === focusedKey && movingKey === null} moving={entry.key === movingKey} />
            </Fragment>
          ))}
        </Animated.View>
      </View>
    </View>
  );
});

function PreviewItem({ entry, lit = false, moving = false }: { entry: RailPreviewEntry; lit?: boolean; moving?: boolean }) {
  const active = entry.key === RAIL_HOME_KEY;
  return (
    <Animated.View entering={MOTION_ENABLED ? FadeIn.duration(220) : undefined} style={styles.item}>
      {active ? <ActiveFill radius={RADIUS} /> : null}
      {lit || moving ? <View style={[StyleSheet.absoluteFill, styles.lit, moving && styles.moving]} /> : null}
      <NavFace
        icon={moving ? "moveVertical" : entry.icon}
        label={entry.label}
        ink={active || lit || moving ? "active" : "rest"}
        filled={active}
        width={ITEM_WIDTH}
        labels
        labelWidth={LABEL_WIDTH}
      />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  panel: { position: "absolute", left: RAIL_LEFT, top: PANEL_TOP, bottom: MARGIN_BOTTOM, width: MIN_EXPANDED_WIDTH },
  base: { borderRadius: PANEL_RADIUS, backgroundColor: RAIL_COLORS.bg1 },
  search: { position: "absolute", left: PAD_X, top: SEARCH_TOP - PANEL_TOP },
  window: { position: "absolute", left: PAD_X, top: LIST_TOP - PANEL_TOP, width: ITEM_WIDTH, height: LIST_MAX, overflow: "hidden" },
  item: { width: ITEM_WIDTH, height: ITEM, marginBottom: ITEM_GAP },
  caption: { height: ITEM, marginBottom: ITEM_GAP, justifyContent: "flex-end", paddingBottom: 10, paddingLeft: ICON_PAD },
  lit: { borderRadius: RADIUS, backgroundColor: RAIL_COLORS.fill2 },
  moving: { borderWidth: 4, borderColor: RAIL_COLORS.key },
});
