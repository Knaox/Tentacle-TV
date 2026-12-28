/**
 * D'UNE PÉRIODE À L'AUTRE : la page se glisse du doigt, sa voisine arrive avec elle, et les flèches font le même mouvement.
 * Rien n'attend le réseau : la voisine est déjà lue, ou montre sa forme le temps d'arriver. Une seule est montée au repos.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useKitSize } from "@/kit";
import { projected, releaseVelocity, rubberBand, springTo } from "@/kit/motion";
import { haptic } from "@/utils/haptics";
import { placeOf, type Places } from "./periods";

interface PeriodPagerProps {
  /** La période montrée, ou celle qu'on vient de demander. */
  value: string;
  prev: string | null;
  next: string | null;
  onPick: (period: string) => void;
  render: (period: string) => ReactNode;
  /** Faux : un doigt de côté appartient à autre chose (une rangée dépliée). */
  slides?: boolean;
}

/** Le bord de l'écran le referme. */
const EDGE = 30;
/** L'élan d'un doigt qui lâche, en secondes ; et la part de la largeur à passer. */
const REACH = 0.18, PART = 0.34;

export function PeriodPager({ value, prev, next, onPick, render, slides = true }: PeriodPagerProps) {
  const { width } = useKitSize();
  const known = useRef<Places>({ value, index: 0, at: { 0: value } });
  known.current = placeOf(known.current, value, prev, next);
  const { index, at } = known.current;
  const before = prev ?? at[index - 1] ?? null, after = next ?? at[index + 1] ?? null;

  const offset = useSharedValue(index * width);
  /** Reprise en plein vol, la bande repart d'où elle est. */
  const from = useSharedValue(0);
  const travel = useSharedValue({ downAt: 0, movedAt: 0 });
  const [moving, setMoving] = useState(false);
  const rest = useCallback(() => setMoving(false), []);
  const shown = useRef({ index, width });
  useEffect(() => {
    const was = shown.current;
    if (was.index === index && was.width === width) return;
    shown.current = { index, width };
    if (was.width !== width) { offset.value = index * width; return; }
    setMoving(true);
    offset.value = springTo(index * width, "slide", { precision: 0.5, onDone: (finished) => { "worklet"; if (finished) runOnJS(rest)(); } });
  }, [index, width, offset, rest]);

  const pick = useCallback((way: -1 | 1) => { const to = way < 0 ? before : after; if (to) { haptic("select"); onPick(to); } }, [before, after, onPick]);
  const hasBefore = before !== null, hasAfter = after !== null;
  const pan = useMemo(() => Gesture.Pan()
    .enabled(slides && (hasBefore || hasAfter))
    .activeOffsetX([-12, 12]).failOffsetY([-10, 10]).maxPointers(1).hitSlop({ left: -EDGE })
    .onBegin(() => { travel.value = { downAt: Date.now(), movedAt: Date.now() }; })
    .onStart(() => { from.value = offset.value - index * width; runOnJS(setMoving)(true); })
    .onUpdate((event) => {
      const x = event.translationX - from.value;
      const blocked = x > 0 ? !hasBefore : !hasAfter;
      offset.value = index * width - (blocked ? Math.sign(x) * rubberBand(Math.abs(x), width, 0.3) : x);
      travel.value = { downAt: travel.value.downAt, movedAt: Date.now() };
    })
    .onEnd((event) => {
      const velocity = releaseVelocity(event.velocityX, event.translationX, travel.value, Date.now());
      const reach = projected(event.translationX - from.value, velocity, REACH);
      const way = reach > width * PART && hasBefore ? -1 : reach < -width * PART && hasAfter ? 1 : 0;
      offset.value = springTo((index + way) * width, way === 0 ? "settle" : "slide", { velocity: -velocity, precision: 0.5, onDone: (finished) => { "worklet"; if (finished) runOnJS(rest)(); } });
      if (way !== 0) runOnJS(pick)(way);
    }), [slides, hasBefore, hasAfter, index, width, offset, from, travel, rest, pick]);

  const track = useAnimatedStyle(() => ({ transform: [{ translateX: -offset.value }] }));
  const pages = [
    ...(moving && before ? [{ period: before, place: index - 1 }] : []),
    { period: value, place: index },
    ...(moving && after ? [{ period: after, place: index + 1 }] : []),
  ];
  return (
    // Le geste tient à une vue qui ne bouge pas : posé sur la bande, il sortait de l'écran avec elle.
    <GestureDetector gesture={pan}>
      <View collapsable={false}>
      <Animated.View style={track}>
        {/* La même clé d'un bout à l'autre du glisser : la voisine DEVIENT la page, sans se redessiner. */}
        {pages.map(({ period, place }) => (
          <View
            key={period} style={place === index ? { left: place * width } : [st.beside, { left: place * width }]}
            pointerEvents={place === index ? "auto" : "none"} accessibilityElementsHidden={place !== index} importantForAccessibility={place === index ? "auto" : "no-hide-descendants"}
          >
            {render(period)}
          </View>
        ))}
      </Animated.View>
      </View>
    </GestureDetector>
  );
}

const st = StyleSheet.create({ beside: { position: "absolute", top: 0, width: "100%" } });
