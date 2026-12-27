/** « Surtout le vendredi, vers 21 h » : la semaine en douze colonnes de deux heures, d'autant plus vives qu'on y regarde. Le moteur dit la phrase et les niveaux. */
import { memo, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Press, Txt, useKitSize, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";
import { Block } from "./parts";
import type { StatsView } from "./useStats";
import { useStatsFormat } from "./useStatsFormat";

const HOURS = 24;
const STEP = 2;
const DAYS = [0, 1, 2, 3, 4, 5, 6] as const;
/** Une case vide se devine ; la plus vive est pleine. */
const FAINT = 0.07;

export const Rhythm = memo(function Rhythm({ view: { stats, insight } }: { view: StatsView }) {
  const f = useStatsFormat();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const { grid } = stats.rhythm;
  const cells = useMemo(() => DAYS.map((day) => Array.from({ length: HOURS / STEP }, (_, i) => (grid[day * HOURS + i * STEP] ?? 0) + (grid[day * HOURS + i * STEP + 1] ?? 0))), [grid]);
  const top = Math.max(1, ...cells.flat());
  const [picked, setPicked] = useState<{ day: number; at: number } | null>(null);
  const { topWeekday, topHour, topDaypart, totalSeconds } = insight.rhythm;
  if (totalSeconds <= 0) return <Block title={f.t("rhythmTitle")}><Txt tone="ink2">{f.t("rhythmEmpty")}</Txt></Block>;
  const headline = topWeekday !== null && topHour !== null ? f.t("rhythmInsight", { weekday: f.weekday(topWeekday), hour: topHour }) : f.t("rhythmTitle");
  const moment = topDaypart ? f.t("rhythmDaypart", { daypart: f.t(`daypart_${topDaypart}`) }) : undefined;
  const seconds = picked ? cells[picked.day][picked.at] : 0;
  const said = picked ? `${f.t("rhythmSlot", { weekday: f.weekday(picked.day), from: picked.at * STEP, to: picked.at * STEP + STEP })}, ${seconds > 0 ? f.duration(seconds) : f.t("noViewing")}` : moment;
  return (
    <Block title={headline} note={said ?? " "}>
      <View style={st.grid}>
        {DAYS.map((day) => (
          <View key={day} style={st.row}>
            <Txt kind="tag" tone="ink3" style={st.day}>{f.weekdayShort(day)}</Txt>
            {cells[day].map((value, at) => (
              <Press key={at} label={`${f.weekday(day)}, ${at * STEP} h`} scale={0.92} onPress={() => { haptic("select"); setPicked({ day, at }); }} style={[st.cell, { height: pad ? 30 : 24 }]}>
                <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.key, { opacity: FAINT + (1 - FAINT) * (value / top) }]} />
                {picked?.day === day && picked.at === at ? <Animated.View style={[StyleSheet.absoluteFill, st.ring, styles.edge.key]} /> : null}
              </Press>
            ))}
          </View>
        ))}
        <View style={st.row} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
          <View style={st.day} />
          {[0, 6, 12, 18].map((hour) => <Txt key={hour} kind="tag" tone="ink3" style={st.hour}>{`${hour} h`}</Txt>)}
        </View>
      </View>
      <Txt kind="note" tone="ink3" style={st.note}>{f.t("rhythmNote")}</Txt>
    </Block>
  );
});

const st = StyleSheet.create({
  grid: { gap: 3 },
  row: { flexDirection: "row", alignItems: "center", gap: 3 },
  day: { width: 32 },
  cell: { flex: 1 },
  fill: { borderRadius: 5 },
  ring: { borderRadius: 5, borderWidth: 2 },
  hour: { flex: 1, marginTop: 3 },
  note: { marginTop: 8 },
});
