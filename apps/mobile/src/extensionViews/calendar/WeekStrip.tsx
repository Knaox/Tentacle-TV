/** Les sept jours en bande : leur nom, leur numéro, un point par sortie. Toucher un jour mène à lui dans le fil. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Press, Title, Txt, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";
import type { Day } from "./CalendarNode";
import { useDayJump } from "./jump";

const DOTS = 3;

export const WeekStrip = memo(function WeekStrip({ days }: { days: readonly Day[] }) {
  const { t } = useTranslation("extensionViews");
  const { styles } = useSkin();
  const jump = useDayJump();
  return (
    <View style={st.strip}>
      {days.map((day) => {
        const now = day.when === "today";
        const count = day.list.length;
        return (
          <Press
            key={day.date} label={count ? t("dayEvents", { count, day: day.label }) : t("dayEmpty", { day: day.label })} state={{ selected: now }}
            disabled={count === 0} pales={false} onPress={() => { haptic("select"); jump?.to(day.date); }} style={st.cell}
          >
            <Animated.View style={[st.day, now ? styles.fill.ink : styles.fill.fill]}>
              <Txt kind="tag" tone={now ? "bg" : "ink3"} maxFontSizeMultiplier={1.1}>{day.weekday ?? ""}</Txt>
              <Title size="section" tone={now ? "bg" : count ? "ink" : "ink3"}>{String(day.number ?? "")}</Title>
              <View style={st.dots}>{day.list.slice(0, DOTS).map((event) => <Animated.View key={event.id} style={[st.dot, now ? styles.fill.bg : styles.fill.key]} />)}</View>
            </Animated.View>
          </Press>
        );
      })}
    </View>
  );
});

const st = StyleSheet.create({
  strip: { flexDirection: "row", gap: 4, marginHorizontal: -4 },
  cell: { flex: 1 },
  day: { alignItems: "center", gap: 2, paddingTop: 9, paddingBottom: 8, borderRadius: 16 },
  dots: { flexDirection: "row", gap: 3, height: 5, marginTop: 1 },
  dot: { width: 5, height: 5, borderRadius: 3 },
});
