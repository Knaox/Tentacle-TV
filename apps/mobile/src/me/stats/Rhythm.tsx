/** « Surtout le vendredi, vers 21 h » : la semaine en douze colonnes de deux heures, d'autant plus vives qu'on y regarde. Le moteur dit la phrase, les niveaux et les durées. */
import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { SheetRhythm } from "@tentacle-tv/core/generated/SheetRhythm";
import { Press, Txt, useKitSize, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";
import { useSay } from "@/utils/said";
import { Block } from "./parts";

/** Une case dure deux heures. */
const STEP = 2;
/** Une case vide se devine ; la plus vive est pleine. */
const FAINT = 0.07;

export const Rhythm = memo(function Rhythm({ rhythm: { title, note, week } }: { rhythm: SheetRhythm }) {
  const { t } = useTranslation("stats");
  const { say } = useSay();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const [picked, setPicked] = useState<{ day: number; at: number } | null>(null);
  if (week.length === 0) return <Block title={say(title)}>{note ? <Txt tone="ink2">{say(note)}</Txt> : null}</Block>;
  const weekday = (day: number) => t(`weekday_${day}` as "weekday_0");
  const slot = picked ? week[picked.day]?.[picked.at] : undefined;
  const said = picked && slot ? `${t("rhythmSlot", { weekday: weekday(picked.day), from: picked.at * STEP, to: picked.at * STEP + STEP })}, ${say(slot.time)}` : note ? say(note) : " ";
  return (
    <Block title={say(title)} note={said}>
      <View style={st.grid}>
        {week.map((slots, day) => (
          <View key={day} style={st.row}>
            <Txt kind="tag" tone="ink3" style={st.day}>{t(`weekdayShort_${day}` as "weekdayShort_0")}</Txt>
            {slots.map(({ level }, at) => (
              <Press key={at} label={`${weekday(day)}, ${at * STEP} h`} scale={0.92} onPress={() => { haptic("select"); setPicked({ day, at }); }} style={[st.cell, { height: pad ? 30 : 24 }]}>
                <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.key, { opacity: FAINT + (1 - FAINT) * level }]} />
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
      <Txt kind="note" tone="ink3" style={st.note}>{t("rhythmNote")}</Txt>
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
