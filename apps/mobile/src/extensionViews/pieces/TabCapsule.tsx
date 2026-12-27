/**
 * LES RUBRIQUES d'une page, dans une capsule de verre : elle flotte en haut, une pastille glisse sous celle qu'on lit. Plus
 * large que l'écran, elle se fait glisser et amène la rubrique choisie sous les yeux. Aucun mot coupé.
 */
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View, type LayoutRectangle } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withTiming, Easing } from "react-native-reanimated";
import { Glass, Press, Txt, glassInks, useSkin } from "@/kit";
import { HEADER } from "@/kit/shell/useShellInsets";
import { haptic } from "@/utils/haptics";
import type { ViewTab } from "../types";

const EASE = { duration: 360, easing: Easing.bezier(0.23, 1, 0.32, 1) };
const INSET = 3;
/** Autour d'un mot : au large, puis serré quand tout ne tient pas — la voisine coupée dit qu'il y en a d'autres. */
const PAD = { roomy: 12, tight: 8 } as const;

interface TabCapsuleProps {
  tabs: readonly ViewTab[];
  value: string;
  onChange: (value: string) => void;
  label: string;
  /** Les comptes à côté des mots : là où la place ne manque pas. La barre du bas dit déjà celui de l'extension. */
  counted?: boolean;
}

export const TabCapsule = memo(function TabCapsule({ tabs, value, onChange, label, counted }: TabCapsuleProps) {
  const { styles, mode } = useSkin();
  const still = useReducedMotion();
  const [places, setPlaces] = useState<Readonly<Record<string, LayoutRectangle>>>({});
  const [room, setRoom] = useState(0);
  const list = useRef<ScrollView>(null);
  const left = useSharedValue(0), width = useSharedValue(0);
  const place = places[value];
  const shown = useRef(false);
  useEffect(() => {
    if (!place) return;
    const slide = shown.current && !still;
    shown.current = true;
    left.value = slide ? withTiming(place.x, EASE) : place.x;
    width.value = slide ? withTiming(place.width, EASE) : place.width;
    if (room > 0) list.current?.scrollTo({ x: Math.max(0, place.x + place.width / 2 - room / 2), animated: slide });
  }, [place, room, left, width, still]);
  const blob = useAnimatedStyle(() => ({ opacity: width.value > 0 ? 1 : 0, width: width.value, transform: [{ translateX: left.value }] }));
  const measure = useCallback((key: string, layout: LayoutRectangle) => setPlaces((was) => {
    const before = was[key];
    return before && before.x === layout.x && before.width === layout.width ? was : { ...was, [key]: layout };
  }), []);
  // La largeur au large, quelle que soit celle d'à présent : le choix ne se renverse pas de lui-même.
  const [tight, setTight] = useState(false);
  useEffect(() => {
    const widths = tabs.map((tab) => places[tab.value]?.width ?? 0);
    if (room === 0 || widths.includes(0)) return;
    const natural = widths.reduce((sum, one) => sum + one, 2 * INSET) + (tight ? widths.length * 2 * (PAD.roomy - PAD.tight) : 0);
    setTight(natural > room + 0.5);
  }, [tabs, places, room, tight]);
  const rest = glassInks(mode).word;
  const items = useMemo(() => tabs.map((tab) => ({ ...tab, on: tab.value === value })), [tabs, value]);
  return (
    <View pointerEvents="box-none" style={st.room} onLayout={(event) => setRoom(event.nativeEvent.layout.width)}>
      <View style={st.capsule}>
        <Glass radius={HEADER.height / 2} />
        <ScrollView ref={list} horizontal bounces={false} showsHorizontalScrollIndicator={false} accessibilityRole="tablist" accessibilityLabel={label} style={st.clip} contentContainerStyle={st.row}>
          <Animated.View pointerEvents="none" style={[st.blob, blob, styles.fill.ink]} />
          {items.map(({ value: key, label: word, badge, on }) => (
            <View key={key} onLayout={(event) => measure(key, event.nativeEvent.layout)}>
              <Press role="tab" state={{ selected: on }} label={[word, badge?.label].filter(Boolean).join(", ")} hitSlop={{ top: 4, bottom: 4 }} scale={0.97} onPress={() => { if (!on) { haptic("select"); onChange(key); } }} style={[st.tab, tight && st.tight]}>
                <Txt kind="chip" tone={on ? "bg" : rest} lines={1} maxFontSizeMultiplier={1.15}>{word}</Txt>
                {badge && counted ? <Txt kind="tag" num tone={on ? "bg" : rest} maxFontSizeMultiplier={1.1}>{badge.label}</Txt> : null}
              </Press>
            </View>
          ))}
        </ScrollView>
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  // Toute la place de la ligne ; la capsule n'en prend que ce qu'il lui faut.
  room: { flex: 1, flexDirection: "row" },
  capsule: { height: HEADER.height, flexShrink: 1, borderRadius: HEADER.height / 2 },
  clip: { borderRadius: HEADER.height / 2, flexGrow: 0 },
  row: { height: HEADER.height, alignItems: "center", paddingHorizontal: INSET },
  blob: { position: "absolute", left: 0, top: INSET, bottom: INSET, borderRadius: (HEADER.height - 2 * INSET) / 2 },
  tab: { height: HEADER.height - 2 * INSET, flexDirection: "row", alignItems: "center", gap: 5, paddingHorizontal: PAD.roomy },
  tight: { paddingHorizontal: PAD.tight },
});
