/** La semaine sur une tablette couchée : sept colonnes, les affiches de chaque jour l'une sous l'autre. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Press, Title, Txt, useSkin } from "@/kit";
import { ViewPicture } from "../pieces/ViewPicture";
import type { ViewCalendarEvent } from "../types";
import type { Day } from "./CalendarNode";
import { useEventPress } from "./EventLine";

export const WeekColumns = memo(function WeekColumns({ days, at }: { days: readonly Day[]; at: string }) {
  const { t } = useTranslation("extensionViews");
  const { styles } = useSkin();
  return (
    <View style={st.week}>
      {days.map((day) => {
        const now = day.when === "today";
        return (
          <View key={day.date} style={[st.column, day.when === "past" && st.past]}>
            <Animated.View style={[st.head, now ? styles.edge.key : styles.edge.line]} accessible accessibilityRole="header" accessibilityLabel={day.label}>
              <Title size="card" tone={now ? "key" : "ink"}>{String(day.number ?? "")}</Title>
              <Txt kind="note" tone={now ? "key" : "ink3"}>{day.weekday ?? ""}</Txt>
            </Animated.View>
            {day.list.length === 0 ? <Txt kind="note" tone="ink3">{t("noEvents")}</Txt> : day.list.map((event) => <ColumnEvent key={event.id} event={event} at={at} />)}
          </View>
        );
      })}
    </View>
  );
});

function ColumnEvent({ event, at }: { event: ViewCalendarEvent; at: string }) {
  const { touch, press, origin, label } = useEventPress(event, at);
  return (
    <Press label={label} onPressIn={touch} onPress={press}>
      <ViewPicture image={event.image?.url} name={event.title} badge={event.badges[0]} origin={origin} />
      <Txt kind="card" lines={2} style={st.name}>{event.title}</Txt>
      <Txt kind="cardNote" tone="ink3" lines={2}>{event.time ? <Txt kind="cardNote" tone="key" num>{event.time}  </Txt> : null}{event.subtitle}</Txt>
    </Press>
  );
}

const st = StyleSheet.create({
  week: { flexDirection: "row", gap: 12 },
  column: { flex: 1, minWidth: 0, gap: 16 },
  past: { opacity: 0.62 },
  head: { flexDirection: "row", alignItems: "baseline", gap: 7, paddingBottom: 6, borderBottomWidth: 3 },
  name: { marginTop: 8 },
});
