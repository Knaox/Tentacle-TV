import { memo, useCallback, useLayoutEffect, useRef, useState } from "react";
import { ScrollView, StyleSheet, Text } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import {
  heroStripFirst, heroStripIndexOf, heroStripInView, heroStripKey, HERO_MAX_ITEMS, OPEN_CARD_MOTION, openRowMounted,
} from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFrame } from "../cards/CardFrame";
import { CardPicture } from "../cards/CardPicture";
import { CardShell } from "../cards/CardShell";
import { useCardFocused } from "../cards/useCardFocused";
import { ProgressBar } from "../controls/ProgressBar";
import { useForcedFocusKey } from "../focus/focusPreview";
import { motionTo } from "../motion/motion";
import { Rise, RiseGroup } from "../motion/rise";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import type { HeroStripItem } from "./heroTypes";
import { SCENE, STRIP, type StripTile } from "./sceneLayout";
import { SCENE_TEXT_PARTS } from "./SceneText";

/**
 * La BANDE au bas de la scène (artefact « Mue TV », `.stl`) : cinq vignettes à
 * l'écran (six en « Petite », quatre en « Grande » : `tile`), leur nom et ce qu'il en reste. Chacune est une cible, comme une carte
 * (`CardShell`) : la scène montre celle qui a le focus (tv-core
 * `hero/heroStrip.ts`), OK la lance, OK maintenu ouvre ses options. Quand la page
 * arrive, elles montent l'une après l'autre, à la suite du texte (Apple TV).
 *
 * Les reprises vont au-delà : c'est une rangée comme une autre, que sa
 * section fait défiler (`HeroScene`, `rowReveal`) sur le même ressort. Ce qui n'est
 * pas entier à l'écran ne se voit pas (`heroStripInView`) mais se vise toujours : au
 * repos, rien ne dit qu'il y en a d'autres, et le dessin est celui de l'artefact.
 */
export interface SceneStripProps {
  items: readonly HeroStripItem[];
  /** Leur taille, celle du réglage : la monter de nouveau quand elle change (`key`), sa place à l'écran n'est plus la même. */
  tile: StripTile;
  /** La vignette que la scène montre : elle est toujours à l'écran. */
  shown: number;
  onPress?: (index: number) => void;
  onLongPress?: (index: number) => void;
  /** Une vignette prend le focus. */
  onFocus?: (focusKey: string) => void;
}

export const SceneStrip = memo(function SceneStrip({ items, tile, shown, onPress, onLongPress, onFocus }: SceneStripProps) {
  const count = items.length;
  const { visible, step } = tile;
  // Montées d'emblée : celles qu'on voit, et la suivante, que DROITE doit trouver.
  const head = visible + 1;
  // Au banc, le focus figé ne défile rien : la bande va à sa vignette d'elle-même.
  const aimed = heroStripIndexOf(useForcedFocusKey()) ?? shown;
  const track = useRef<ScrollView>(null);
  const [first, setFirst] = useState(() => heroStripFirst(0, aimed, count, visible));
  const [mounted, setMounted] = useState(() => openRowMounted(0, head, aimed, count));
  const live = useRef({ first, count });
  live.current = { first, count };
  /** La position à reprendre sans le focus ; `null` : c'est lui qui mène la bande. */
  const posed = useRef<number | null>(first > 0 ? first * step : null);
  const pose = useCallback(() => {
    if (posed.current !== null) track.current?.scrollTo({ x: posed.current, animated: false });
  }, []);
  const goTo = useCallback((index: number) => {
    setFirst((before) => heroStripFirst(before, index, live.current.count, visible));
    setMounted((before) => openRowMounted(before, head, index, live.current.count));
  }, [visible, head]);
  const focusTile = useCallback((index: number) => {
    posed.current = null;
    goTo(index);
    onFocus?.(heroStripKey(index));
  }, [goTo, onFocus]);
  // La liste a changé sous elle (la reprise qu'on vient de lire est remontée en tête) : la bande suit la scène.
  useLayoutEffect(() => {
    const next = heroStripFirst(live.current.first, aimed, count, visible);
    if (next === live.current.first) return;
    posed.current = next * step;
    goTo(aimed);
    pose();
  }, [aimed, count, visible, step, goTo, pose]);
  return (
    <RiseGroup>
      <ScrollView
        ref={track}
        horizontal
        showsHorizontalScrollIndicator={false}
        onContentSizeChange={pose}
        style={styles.track}
        contentContainerStyle={styles.line}
      >
        {items.slice(0, Math.max(mounted, Math.min(head, count))).map((item, index) => (
          <Rise key={item.id} index={SCENE_TEXT_PARTS + Math.min(index, HERO_MAX_ITEMS)}>
            <Tile item={item} index={index} width={tile.width} height={tile.height} seen={heroStripInView(first, index, visible)} onPress={onPress} onLongPress={onLongPress} onFocus={focusTile} />
          </Rise>
        ))}
      </ScrollView>
    </RiseGroup>
  );
});

/**
 * Hors de l'écran, ou coupée par son bord, une vignette ne se voit plus du tout.
 * Son DESSIN s'efface, jamais sa cible : tvOS ne vise pas une vue effacée, et
 * DROITE doit trouver la suivante.
 */
function useSeen(on: boolean) {
  const reduced = useReducedMotion();
  const target = on ? 1 : 0;
  const seen = useSharedValue(target);
  useLayoutEffect(() => {
    seen.value = motionTo(target, OPEN_CARD_MOTION.pastMs, reduced);
  }, [seen, target, reduced]);
  return useAnimatedStyle(() => ({ opacity: seen.value }));
}

const Tile = memo(function Tile({ item, index, width, height, seen, onPress, onLongPress, onFocus }: Pick<SceneStripProps, "onPress" | "onLongPress"> & { item: HeroStripItem; index: number; width: number; height: number; seen: boolean; onFocus: (index: number) => void }) {
  const { ink, ink3 } = useSkin();
  const fade = useSeen(seen);
  const focusKey = heroStripKey(index);
  const onFocusChange = useCallback((focused: boolean) => {
    if (focused) onFocus(index);
  }, [onFocus, index]);
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  const press = useCallback(() => onPress?.(index), [onPress, index]);
  const longPress = useCallback(() => onLongPress?.(index), [onLongPress, index]);
  return (
    <CardShell
      focusKey={focusKey}
      width={width}
      frameHeight={height}
      front={focused}
      onPress={onPress ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={[item.title, item.note].filter(Boolean).join(", ")}
      flightUri={item.imageUri}
      flightPalette={item.palette}
      frame={
        <Animated.View needsOffscreenAlphaCompositing={false} style={fade}>
          <CardFrame width={width} height={height} radius={STRIP.radius} focused={focused} clip={false}>
            {item.imageUri ? <CardPicture uri={item.imageUri} radius={STRIP.radius} /> : null}
            {item.progress !== undefined ? <ProgressBar value={item.progress} style={styles.bar} /> : null}
          </CardFrame>
        </Animated.View>
      }
    >
      <Animated.View needsOffscreenAlphaCompositing={false} style={[styles.label, fade]}>
        <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{item.title}</Text>
        {item.note ? <Text style={[styles.note, { color: ink3 }]} numberOfLines={1}>{item.note}</Text> : null}
      </Animated.View>
    </CardShell>
  );
});

const styles = StyleSheet.create({
  // Bord à bord, ses vignettes au retrait du contenu : les cotes d'une rangée.
  track: { width: SCENE.width, marginLeft: -SCENE.left, overflow: "visible", flexGrow: 0 },
  line: { gap: STRIP.gap, paddingLeft: SCENE.left, paddingRight: TV_STAGE.safe.x },
  bar: { position: "absolute", left: STRIP.barInset, right: STRIP.barInset, bottom: STRIP.barInset },
  label: { flexDirection: "row", justifyContent: "space-between", gap: 12, marginTop: STRIP.labelGap, height: STRIP.labelHeight },
  title: { ...fonts.semibold, fontSize: 24, lineHeight: STRIP.labelHeight, flexShrink: 1 },
  note: { ...fonts.semibold, fontSize: 24, lineHeight: STRIP.labelHeight, fontVariant: ["tabular-nums"], textAlign: "right" },
});
