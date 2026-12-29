/**
 * LE TEMPS EN COULEURS : un trait par pas, sa hauteur le temps passé, sa couleur le titre qu'on y regardait surtout. Le moteur dit
 * les colonnes, leurs mots (`stats_view/sheet/rhythm.rs`) et la couleur de chaque affiche. Toucher ou glisser dit le jour et la durée.
 */
import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS } from "react-native-reanimated";
import type { SheetFrieze } from "@tentacle-tv/core/generated/SheetFrieze";
import { Txt, useKitSize, useSkin } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { haptic } from "@/utils/haptics";
import { useSay } from "@/utils/said";
import { usePosterTones } from "./usePosterTones";

/** Un compte tout neuf n'a qu'un mois ou deux : une colonne reste une colonne, elle ne devient pas un pan de mur. */
const WIDEST = 64;

export const Frieze = memo(function Frieze({ frieze: { steps, first, undated } }: { frieze: SheetFrieze }) {
  const { say, sayAll } = useSay();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const tones = usePosterTones(useMemo(() => [...new Set(steps.flatMap(({ picture }) => (picture ? [picture] : [])))], [steps]));
  const [picked, setPicked] = useState<number | null>(null);
  const [width, setWidth] = useState(0);
  const at = picked ?? first;
  const pick = useCallback((x: number) => {
    if (width <= 0) return;
    const next = Math.min(steps.length - 1, Math.max(0, Math.floor((x / width) * steps.length)));
    setPicked((was) => { if (was !== next) haptic("select"); return next; });
  }, [width, steps.length]);
  // De côté, on lit la frise ; de haut en bas, la page défile.
  const gesture = Gesture.Exclusive(
    Gesture.Pan().activeOffsetX([-6, 6]).failOffsetY([-12, 12]).onUpdate((event) => { runOnJS(pick)(event.x); }),
    Gesture.Tap().onEnd((event) => { runOnJS(pick)(event.x); }),
  );
  const step = steps[at];
  if (!step) return null;
  const said = `${sayAll(step.day)}, ${say(step.time)}`;
  return (
    <View>
      <View accessibilityLiveRegion="polite" style={st.said}>
        <Txt kind="strong" num>{said}</Txt>
        <Txt kind="note" tone="ink3" lines={1}>{step.names || " "}</Txt>
      </View>
      <View style={{ maxWidth: steps.length * WIDEST }}>
      <NoPull>
        <GestureDetector gesture={gesture}>
          <View accessible accessibilityRole="image" accessibilityLabel={said} onLayout={(event: LayoutChangeEvent) => setWidth(event.nativeEvent.layout.width)} style={[st.plot, { height: pad ? 220 : 130, gap: steps.length > 60 ? 1 : 3 }]}>
            {steps.map(({ key, height, picture }, i) => {
              const tall = height * 100;
              const tone = picture ? tones.get(picture) : undefined;
              return (
                <View key={key} style={st.column}>
                  <Animated.View style={[st.bar, { height: `${Math.max(tall, tall > 0 ? 3 : 1)}%`, opacity: i === at || picked === null ? 1 : 0.5 }, tone ? { backgroundColor: tone } : tall > 0 ? styles.fill.key : styles.fill.fill2]} />
                </View>
              );
            })}
          </View>
        </GestureDetector>
      </NoPull>
      <View style={st.axis} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
        {steps.map(({ key, tick }, i) => (tick ? <Txt key={key} kind="tag" tone="ink3" lines={1} style={[st.tick, { left: `${((i + 0.5) / steps.length) * 100}%` }]}>{say(tick)}</Txt> : null))}
      </View>
      </View>
      {undated ? <Txt kind="note" tone="ink3" style={st.undated}>{say(undated)}</Txt> : null}
    </View>
  );
});

const st = StyleSheet.create({
  said: { marginBottom: 10 },
  plot: { flexDirection: "row", alignItems: "flex-end" },
  column: { flex: 1, height: "100%", justifyContent: "flex-end" },
  bar: { borderRadius: 3 },
  axis: { height: 20, marginTop: 6 },
  tick: { position: "absolute", width: 40, marginLeft: -20, textAlign: "center" },
  undated: { marginTop: 8 },
});
