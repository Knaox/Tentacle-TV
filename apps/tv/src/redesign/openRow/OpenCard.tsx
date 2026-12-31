import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import Animated, { useAnimatedReaction, useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue } from "react-native-reanimated";
import { OPEN_CARD_MOTION, OPEN_CARD_PAST_OPACITY, previewZoneWatchingMs, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { FocusSheen, useSheenPass } from "../cards/CardFocusDressing";
import { CardShell } from "../cards/CardShell";
import type { CardModel } from "../cards/cardTypes";
import { useCardFocused } from "../cards/useCardFocused";
import { useCardZoneFocus, useStageSurface } from "../cards/trailerPreviewPort";
import { useForcedFocusKey } from "../focus/focusPreview";
import { useFocusProgress } from "../focus/useFocusProgress";
import { motionTo } from "../motion/motion";
import { TILT_ALONG_MARK, TILT_MARK } from "../motion/tilt";
import { RENDER } from "../render/renderProfile";
import { skinOfPalette } from "../skin/artworkSkin";
import { useSkinColors } from "../skin/SkinProvider";
import { OpenFrame } from "./OpenFrame";
import { LIFT, liftAt, openTo } from "./openMotion";
import { OpenPoster } from "./OpenPoster";
import { OpenVisual } from "./OpenVisual";
import { useOpenedCard } from "./pageSections";

/**
 * Une carte de RANGÉE (tv-core `cards/openCard.ts`, artefact « Mue TV »,
 * `.card`) : une affiche. Focalisée, elle prend le cadre blanc ; le focus POSÉ un
 * instant (`OPEN_CARD_MOTION.delayMs`), elle s'ouvre en 16:9 à la même hauteur
 * (`OpenVisual`), pendant que les cartes qui la suivent glissent de la
 * différence. Une flèche tenue n'ouvre donc rien, et ne monte rien.
 *
 * Des translations et des opacités seulement : la cellule garde la taille de
 * l'affiche, rien ne se remet en page, HAUT et BAS partent du même endroit. Tout
 * se lit sur le fil d'interface : la rangée tient l'index OUVERT (`opened`, -1 :
 * aucun) et le dernier focalisé (`anchor`, posé au bord gauche) ; chaque carte en
 * tire son ouverture, son glissement, et son effacement si elle est PASSÉE.
 */

/** La carte ouverte à ce point, l'affiche de la cible lui cède : c'est la même, dessinée au même endroit. */
const HANDOVER = 0.6;

export interface OpenRowPlace {
  opened: SharedValue<number>;
  anchor: SharedValue<number>;
  index: number;
  /** La carte qui a le focus n'est plus à la même place. Stable. */
  moved: (index: number) => void;
}

export const OpenCard = memo(function OpenCard({ card, place, metrics, focusKey, onPress, onLongPress, onFocusChange }: {
  card: CardModel;
  place: OpenRowPlace;
  metrics: OpenCardMetrics;
  focusKey: string;
  onPress?: () => void;
  onLongPress?: () => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  useCardZoneFocus(card, focused);
  const reduced = useReducedMotion();
  const open = useSharedValue(0);
  const shift = useSharedValue(0);
  const past = useSharedValue(0);
  const { opened, anchor, index, moved } = place;
  const { height, posterWidth: width, openWidth, posterRadius } = metrics;
  const delta = openWidth - width;
  useAnimatedReaction(
    () => {
      const at = opened.value;
      return { open: at === index ? 1 : 0, shift: at >= 0 && index > at ? 1 : 0, past: index < anchor.value ? 1 : 0 };
    },
    (next, previous) => {
      const first = previous === null;
      if (next.open !== previous?.open) open.value = openTo(next.open, first || reduced);
      if (next.shift !== previous?.shift) shift.value = openTo(next.shift, first || reduced);
      if (next.past !== previous?.past) past.value = motionTo(next.past, first ? 0 : OPEN_CARD_MOTION.pastMs, reduced);
    },
    [index, reduced],
  );
  // Un titre qui part avant elle la déplace SANS que le focus le dise : la rangée se recale sur elle.
  const last = useRef(index);
  useLayoutEffect(() => {
    if (focused && last.current !== index) moved(index);
    last.current = index;
  }, [focused, index, moved]);
  const visual = useOpened(focused, focusKey, opened, index);
  // Ouverte, c'est toute la carte qui part vers la fiche, avec le fond du film ; tant qu'il n'est pas là, son affiche.
  const wide = useLoadedImage(visual && !card.absent && !card.opensWall ? card.billboard?.backdropUri : undefined);
  const cell = useAnimatedStyle(() => ({
    opacity: 1 - past.value * (1 - OPEN_CARD_PAST_OPACITY),
    transform: [{ translateX: shift.value * delta }],
  }));
  // Son affiche grandit avec toute la carte ouverte : c'est de cette place-là qu'elle s'envole.
  const flightLift = useMemo(() => ({ scale: LIFT, span: openWidth }), [openWidth]);
  const lift = useFocusProgress(focused);
  const light = useSheenPass(focused);
  const poster = useAnimatedStyle(() => ({ opacity: open.value < HANDOVER ? 1 : 0, transform: liftAt(lift.value, width + delta * open.value) }));
  const body = useAnimatedStyle(() => ({ transform: liftAt(lift.value, width + delta * open.value) }));
  const { bg2 } = useSkinColors(useMemo(() => skinOfPalette(card.palette), [card.palette]));
  return (
    <Animated.View collapsable={false} needsOffscreenAlphaCompositing={false} style={[{ width }, cell, focused && styles.front]}>
      <CardShell
        focusKey={focusKey}
        width={width}
        frameHeight={height}
        onPress={onPress}
        onLongPress={onLongPress}
        onTargetFocusChange={onTargetFocusChange}
        accessibilityLabel={card.title}
        flightUri={card.absent || card.opensWall ? null : wide ?? card.posterUri ?? card.landscapeUri}
        flightWidth={wide ? openWidth : undefined}
        flightPalette={card.palette}
        flightLift={flightLift}
        frame={
          <Animated.View nativeID={TILT_MARK} style={[styles.poster, card.absent && styles.clip, { width, height, borderRadius: posterRadius, backgroundColor: bg2 }, poster]}>
            <OpenPoster card={card} width={width} height={height} radius={posterRadius} focused={focused} />
            {focused ? <FocusSheen width={width} height={height} radius={posterRadius} pass={light} /> : null}
          </Animated.View>
        }
      >
        {visual ? (
          <Animated.View pointerEvents="none" style={[styles.body, { width: openWidth, height }, body]}>
            <WatchedVisual card={card} metrics={metrics} open={open} light={light} focused={focused} />
          </Animated.View>
        ) : null}
        <View nativeID={TILT_ALONG_MARK} collapsable={false} pointerEvents="none" style={[styles.beside, { width, height }]}>
          {focused ? (
            <Animated.View style={[styles.body, { width: openWidth, height }, body]}>
              <View style={{ width, height }}><OpenFrame metrics={metrics} open={open} /></View>
            </Animated.View>
          ) : null}
        </View>
      </CardShell>
    </Animated.View>
  );
});

/** L'adresse d'une image, une fois qu'elle est dans le cache : la rangée l'y met d'avance autour du focus (`useCardPreviewWarm`). */
function useLoadedImage(uri: string | undefined): string | undefined {
  const [loaded, setLoaded] = useState<string>();
  useEffect(() => {
    if (!uri || !RENDER.travel) return undefined;
    let live = true;
    Image.prefetch(uri).then((there) => {
      if (live && there) setLoaded(uri);
    }, () => undefined);
    return () => {
      live = false;
    };
  }, [uri]);
  return uri !== undefined && loaded === uri ? uri : undefined;
}

/** La carte ouverte, abonnée à la bande-annonce de sa page — elle seule : ses voisines ne se redessinent pas quand une vidéo paraît. */
function WatchedVisual({ card, metrics, open, light, focused }: { card: CardModel; metrics: OpenCardMetrics; open: SharedValue<number>; light: SharedValue<number>; focused: boolean }) {
  const reduced = useReducedMotion();
  const watch = useSharedValue(0);
  const surface = useStageSurface(card.id);
  // Quittée pendant sa vidéo, elle reprend son image d'un coup, à l'image même où la scène se
  // coupe : sinon une carte transparente le temps qu'elle s'en aille.
  useEffect(() => {
    const watched = surface === "watching";
    watch.value = motionTo(watched ? 1 : 0, previewZoneWatchingMs(watched, surface !== "away"), reduced);
  }, [surface, watch, reduced]);
  return <OpenVisual card={card} metrics={metrics} open={open} light={light} watch={watch} focused={focused} />;
}

/**
 * La carte ouverte est montée quand le focus a tenu, PUIS elle s'ouvre : jamais
 * une ouverture sur du vide. Elle reste ouverte tant qu'aucun autre élément de la
 * PAGE n'a pris le focus (`pageSections`) ; fermée, elle se démonte ensuite.
 * Retirée de la rangée pendant qu'elle est ouverte (un titre qu'on vient de demander,
 * une suggestion refusée), elle la referme en partant : sa place, elle, reste, et la
 * carte qui la prend s'ouvrait sur un trou.
 */
function useOpened(focused: boolean, focusKey: string, opened: SharedValue<number>, index: number): boolean {
  const forced = useForcedFocusKey() !== null;
  const hold = useOpenedCard();
  const [state, setState] = useState<"closed" | "open" | "closing">("closed");
  const close = useCallback(() => setState((now) => (now === "open" ? "closing" : now)), []);
  useEffect(() => {
    if (!focused) return undefined;
    // Au banc, le focus figé n'attend pas : la photo montre la carte ouverte.
    const timer = setTimeout(() => setState("open"), forced ? 0 : OPEN_CARD_MOTION.delayMs);
    return () => clearTimeout(timer);
  }, [focused, forced]);
  useEffect(() => {
    if (!hold && !focused) close();
  }, [hold, focused, close]);
  useLayoutEffect(() => {
    if (state === "open") {
      opened.value = index;
      hold?.(focusKey, close);
    }
    if (state !== "closing") return undefined;
    opened.value = -1;
    const timer = setTimeout(() => setState((now) => (now === "closing" ? "closed" : now)), OPEN_CARD_MOTION.openMs + 160);
    return () => clearTimeout(timer);
  }, [state, opened, index, hold, focusKey, close]);
  const isOpen = useRef(false);
  isOpen.current = state === "open";
  useLayoutEffect(() => () => {
    if (isOpen.current) opened.value = -1;
  }, [opened]);
  return state !== "closed";
}

const styles = StyleSheet.create({
  front: { zIndex: 10 },
  poster: { borderCurve: "circular", transformOrigin: "0% 50%" },
  // Une affiche grisée et son voile ne savent pas s'arrondir seuls.
  clip: { overflow: "hidden" },
  // Le cadre, à la place de l'affiche : il se penche avec elle (`motion/tilt`).
  beside: { position: "absolute", left: 0, top: 0 },
  body: { position: "absolute", left: 0, top: 0, transformOrigin: "0% 50%" },
});
