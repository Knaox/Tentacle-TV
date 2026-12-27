/**
 * LE TEMPS EN COULEURS : un trait par pas, sa hauteur le temps passé, sa couleur le titre qu'on y regardait surtout. Le moteur dit
 * les colonnes (`stats_view/frieze.rs`) et la couleur de chaque affiche. Toucher ou glisser dit le jour et la durée.
 */
import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS } from "react-native-reanimated";
import type { StatsFrieze } from "@tentacle-tv/core/generated/StatsFrieze";
import { Txt, useKitSize, useSkin } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { haptic } from "@/utils/haptics";
import { usePosterTones } from "./usePosterTones";
import { useStatsFormat } from "./useStatsFormat";

/** Un compte tout neuf n'a qu'un mois ou deux : une colonne reste une colonne, elle ne devient pas un pan de mur. */
const WIDEST = 64;

export const Frieze = memo(function Frieze({ frieze }: { frieze: StatsFrieze }) {
  const f = useStatsFormat();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const { columns, unit, titles } = frieze;
  const tones = usePosterTones(useMemo(() => [...new Set(columns.flatMap((column) => (column.main === null ? [] : [titles[column.main].id])))], [columns, titles]));
  const [picked, setPicked] = useState<number | null>(null);
  const [width, setWidth] = useState(0);
  const at = picked ?? frieze.peak ?? columns.length - 1;
  const top = Math.max(1, ...columns.map((column) => column.measured + column.estimated));
  const pick = useCallback((x: number) => {
    if (width <= 0) return;
    const next = Math.min(columns.length - 1, Math.max(0, Math.floor((x / width) * columns.length)));
    setPicked((was) => { if (was !== next) haptic("select"); return next; });
  }, [width, columns.length]);
  // De côté, on lit la frise ; de haut en bas, la page défile.
  const gesture = Gesture.Exclusive(
    Gesture.Pan().activeOffsetX([-6, 6]).failOffsetY([-12, 12]).onUpdate((event) => { runOnJS(pick)(event.x); }),
    Gesture.Tap().onEnd((event) => { runOnJS(pick)(event.x); }),
  );
  const column = columns[at];
  if (!column) return null;
  const seconds = column.measured + column.estimated;
  const said = `${f.bucket(unit, column.key)}, ${seconds > 0 ? f.duration(seconds) : f.t("noViewing")}`;
  const names = column.bands.map((band) => titles[band.title].name);
  return (
    <View>
      <View accessibilityLiveRegion="polite" style={st.said}>
        <Txt kind="strong" num>{said}</Txt>
        <Txt kind="note" tone="ink3" lines={1}>{names.join(", ") || " "}</Txt>
      </View>
      <View style={{ maxWidth: columns.length * WIDEST }}>
      <NoPull>
        <GestureDetector gesture={gesture}>
          <View accessible accessibilityRole="image" accessibilityLabel={said} onLayout={(event: LayoutChangeEvent) => setWidth(event.nativeEvent.layout.width)} style={[st.plot, { height: pad ? 220 : 130, gap: columns.length > 60 ? 1 : 3 }]}>
            {columns.map((one, i) => {
              const tall = ((one.measured + one.estimated) / top) * 100;
              const tone = one.main === null ? undefined : tones.get(titles[one.main].id);
              return (
                <View key={one.key} style={st.column}>
                  <Animated.View style={[st.bar, { height: `${Math.max(tall, tall > 0 ? 3 : 1)}%`, opacity: i === at || picked === null ? 1 : 0.5 }, tone ? { backgroundColor: tone } : tall > 0 ? styles.fill.key : styles.fill.fill2]} />
                </View>
              );
            })}
          </View>
        </GestureDetector>
      </NoPull>
      <View style={st.axis} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
        {columns.map((one, i) => (one.labelled ? <Txt key={one.key} kind="tag" tone="ink3" lines={1} style={[st.tick, { left: `${((i + 0.5) / columns.length) * 100}%` }]}>{f.tick(unit, one.key)}</Txt> : null))}
      </View>
      </View>
      {frieze.undated > 0 ? <Txt kind="note" tone="ink3" style={st.undated}>{f.t("activityUndated", { duration: f.duration(frieze.undated) })}</Txt> : null}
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
