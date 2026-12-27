/**
 * LES REPÈRES au bord d'un mur : des lettres par titre, des décennies par année, des notes… selon le tri. Chacun a la même
 * place : « K » se touche aussi bien que « L », même s'il n'a que deux titres. Une pastille suit la page. Le ruban de
 * couleurs (`ColorSpine`) est le même geste, pour la couleur.
 */
import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View, type AccessibilityActionEvent, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnUI, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallMark } from "@tentacle-tv/core/generated/WallMark";
import { useTranslation } from "react-i18next";
import { FAMILY, Glass, Txt, useSkin } from "@/kit";
import { useWords } from "@/components/collection/useWords";
import { EdgeBubble } from "./EdgeBubble";
import { EDGE_REACH } from "./edge";
import { useEdgeTouch } from "./useEdgeTouch";
import { slotOf, spotAt } from "./wallKeys";

interface MarkSpineProps {
  marks: readonly WallMark[];
  tiles: readonly TitleTile[];
  onAim: (index: number) => void;
  follow: (index: number) => void;
  /** Le premier titre montré, tenu sur le fil d'interface. */
  here: SharedValue<number>;
  style?: StyleProp<ViewStyle>;
}

/** La colonne des repères : la largeur de la marge, moins un cheveu. */
const WIDE = 24;
/** Moins haut que ça, un repère sur deux s'écrit. */
const LEAST = 12.5;
/** Un repère n'a pas à s'étirer : peu nombreux, ils se groupent au milieu. */
const MOST = 46;

export const MarkSpine = memo(function MarkSpine({ marks, tiles, onAim, follow, here, style }: MarkSpineProps) {
  const { t } = useTranslation("library");
  const words = useWords();
  const { styles } = useSkin();
  const total = tiles.length;
  const starts = useMemo(() => marks.map((mark) => mark.at), [marks]);
  const [room, setRoom] = useState(0);
  const spot = useCallback((at: number) => {
    "worklet";
    return spotAt(at, starts, total);
  }, [starts, total]);
  const notch = useCallback((index: number) => slotOf(index, starts), [starts]);
  const touch = useEdgeTouch({ vertical: true, spot, follow, onAim, notch });
  const { aimed, along, long, held, measure } = touch;
  const count = marks.length;
  const slot = Math.min(MOST, room / count);
  const every = slot > 0 ? Math.ceil(LEAST / slot) : 1;
  const tall = useSharedValue(0);
  useEffect(() => { tall.value = slot; }, [tall, slot]);

  const pill = useAnimatedStyle(() => {
    // Sous le doigt, la pastille est au doigt ; sinon, à la page.
    const at = held.value > 0.5 ? Math.min(count - 1, Math.floor((along.value / Math.max(1, long.value)) * count)) : slotOf(here.value, starts);
    return { opacity: here.value > 0 || held.value > 0 ? 1 : 0, transform: [{ translateY: (at + 0.5) * tall.value - PILL / 2 }] };
  }, [count, starts]);
  const plate = useAnimatedStyle(() => ({ opacity: held.value }));
  const whole = useCallback((event: LayoutChangeEvent) => setRoom(event.nativeEvent.layout.height), []);
  const tile = aimed >= 0 ? tiles[aimed] : undefined;
  // Sans le doigt : VoiceOver passe d'un repère au suivant.
  const step = useCallback((event: AccessibilityActionEvent) => {
    const by = event.nativeEvent.actionName === "increment" ? 1 : -1;
    runOnUI(() => {
      "worklet";
      follow(starts[Math.min(count - 1, Math.max(0, slotOf(here.value, starts) + by))]);
    })();
  }, [count, starts, here, follow]);
  return (
    <View onLayout={whole} style={[st.lane, style]} pointerEvents="box-none">
      {room > 0 ? (
        <View style={{ height: slot * count }} pointerEvents="box-none">
          <GestureDetector gesture={touch.gesture}>
            <View
              onLayout={measure} accessible accessibilityRole="adjustable" accessibilityLabel={t("browseByMark")}
              accessibilityActions={STEPS} onAccessibilityAction={step} style={st.reach}
            >
              <Animated.View pointerEvents="none" style={[st.plate, plate]}><Glass radius={WIDE / 2} /></Animated.View>
              <Animated.View pointerEvents="none" style={[st.pill, styles.fill.fill2, pill]} />
              {marks.map((mark, i) => (
                <View key={mark.at} style={[st.slot, { height: slot }]}>
                  {i % every === 0 ? <Txt kind="tag" tone="ink2" center lines={1} allowFontScaling={false} style={mark.short.length > 2 ? st.tight : st.mark}>{mark.short}</Txt> : null}
                </View>
              ))}
            </View>
          </GestureDetector>
          {tile ? <EdgeBubble touch={touch} vertical tile={tile} mark={words(marks[slotOf(aimed, starts)].name)} away={WIDE + 16} /> : null}
        </View>
      ) : null}
    </View>
  );
});

const PILL = 20;
const STEPS = [{ name: "increment" }, { name: "decrement" }];

const st = StyleSheet.create({
  lane: { justifyContent: "center" },
  reach: { width: EDGE_REACH, height: "100%", alignSelf: "flex-end", alignItems: "flex-end" },
  plate: { position: "absolute", right: 0, top: -8, bottom: -8, width: WIDE },
  pill: { position: "absolute", right: 1, top: 0, width: WIDE - 2, height: PILL, borderRadius: PILL / 2 },
  slot: { width: WIDE, justifyContent: "center" },
  mark: { fontSize: 11, lineHeight: 13, fontFamily: FAMILY.strong },
  tight: { fontSize: 9, lineHeight: 12, fontFamily: FAMILY.strong, letterSpacing: -0.3 },
});
