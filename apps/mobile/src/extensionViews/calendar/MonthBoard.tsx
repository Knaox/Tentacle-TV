/** Le mois en affiches : une case par jour, l'image de ce qui sort, combien d'autres. Toucher un jour l'ouvre sous sa semaine. */
import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, useReducedMotion } from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import { Press, Rail, Title, Txt, useKitSize, useSkin } from "@/kit";
import { haptic } from "@/utils/haptics";
import { ViewPicture } from "../pieces/ViewPicture";
import type { ViewCalendarEvent } from "../types";
import type { Day } from "./CalendarNode";
import { useEventPress } from "./EventLine";

export const MonthBoard = memo(function MonthBoard({ days, at, onUnfold }: { days: readonly Day[]; at: string; onUnfold?: (open: boolean) => void }) {
  const { pad } = useKitSize();
  const still = useReducedMotion();
  const [open, setOpen] = useState<string | null>(null);
  const weeks = useMemo(() => {
    const out: Day[][] = [];
    for (let from = 0; from < days.length; from += 7) out.push(days.slice(from, from + 7));
    return out;
  }, [days]);
  const toggle = useCallback((date: string) => { haptic("select"); setOpen((was) => (was === date ? null : date)); }, []);
  useEffect(() => { onUnfold?.(open !== null); }, [open, onUnfold]);
  return (
    <View style={st.month}>
      <View style={st.week}>{weeks[0]?.map((day) => <Txt key={day.date} kind="tag" tone="ink3" center style={st.name} maxFontSizeMultiplier={1.1}>{pad ? day.weekday ?? "" : (day.name[0] ?? "")}</Txt>)}</View>
      {weeks.map((week) => {
        const unfolded = week.find(({ date }) => date === open);
        return (
          <View key={week[0].date} style={st.block}>
            <View style={st.week}>{week.map((day) => <Cell key={day.date} day={day} on={day.date === open} most={pad ? 4 : 1} onPress={toggle} />)}</View>
            {unfolded ? <Animated.View key={unfolded.date} entering={still ? undefined : FadeIn.duration(220)}><Unfolded day={unfolded} at={at} /></Animated.View> : null}
          </View>
        );
      })}
    </View>
  );
});

const Cell = memo(function Cell({ day, on, most, onPress }: { day: Day; on: boolean; most: number; onPress: (date: string) => void }) {
  const { t } = useTranslation("extensionViews");
  const { styles } = useSkin();
  // Un jour des mois voisins complète la semaine : sa place, rien de plus.
  if (!day.inside) return <View style={st.cell} />;
  const { list } = day;
  const now = day.when === "today", past = day.when === "past";
  const shown = list.filter(({ image }) => image).slice(0, most);
  const rest = list.length - Math.max(1, shown.length);
  return (
    <Press
      label={list.length ? t("dayEvents", { count: list.length, day: day.label }) : t("dayEmpty", { day: day.label })} state={{ expanded: on, selected: now }}
      disabled={list.length === 0} pales={false} onPress={() => onPress(day.date)} style={st.cell}
    >
      <Animated.View style={[st.box, styles.fill.fill]}>
        <View style={[st.mosaic, past && st.past]}>
          {/* Trois images : la dernière prend toute la ligne, aucun trou. */}
          {shown.map((event, rank) => <Image key={event.id} source={event.image?.url} style={{ width: shown.length > 1 && !(shown.length === 3 && rank === 2) ? "50%" : "100%", height: shown.length > 2 ? "50%" : "100%" }} contentFit="cover" transition={160} accessible={false} />)}
        </View>
        <Animated.View style={[st.number, shown.length > 0 && styles.fill.badge]}><Txt kind="tag" num {...(shown.length > 0 ? { color: "#ffffff" } : { tone: "ink3" as const })} maxFontSizeMultiplier={1.1}>{String(day.number ?? "")}</Txt></Animated.View>
        {rest > 0 ? <Animated.View style={[st.rest, styles.fill.badge]}><Txt kind="tag" num color="#ffffff" maxFontSizeMultiplier={1}>{`+${rest}`}</Txt></Animated.View> : null}
      </Animated.View>
      {now || on ? <Animated.View pointerEvents="none" style={[st.ring, styles.edge.key]} /> : null}
    </Press>
  );
});

function Unfolded({ day, at }: { day: Day; at: string }) {
  const render = useCallback((event: ViewCalendarEvent) => <DayCard event={event} at={at} />, [at]);
  return (
    <View style={st.unfolded}>
      <Title size="item" style={st.dayName}>{`${day.name} ${day.number ?? ""}`}</Title>
      <Rail items={day.list} keyOf={idOf} itemWidth={122} render={render} />
    </View>
  );
}
const idOf = (event: ViewCalendarEvent) => event.id;

function DayCard({ event, at }: { event: ViewCalendarEvent; at: string }) {
  const { touch, press, origin, label } = useEventPress(event, at);
  return (
    <Press label={label} onPressIn={touch} onPress={press} style={st.card}>
      <ViewPicture image={event.image?.url} name={event.title} badge={event.badges[0]} origin={origin} />
      <Txt kind="card" lines={1} style={st.cardName}>{event.title}</Txt>
      <Txt kind="cardNote" tone="ink3" lines={2}>{[event.time, event.subtitle].filter(Boolean).join("  ")}</Txt>
    </Press>
  );
}

const st = StyleSheet.create({
  month: { gap: 5 },
  block: { gap: 5 },
  week: { flexDirection: "row", gap: 5 },
  name: { flex: 1, marginBottom: 2 },
  cell: { flex: 1, aspectRatio: 2 / 2.9 },
  box: { flex: 1, borderRadius: 10, overflow: "hidden" },
  mosaic: { ...StyleSheet.absoluteFillObject, flexDirection: "row", flexWrap: "wrap" },
  past: { opacity: 0.45 },
  number: { position: "absolute", left: 3, top: 3, minWidth: 20, alignItems: "center", paddingHorizontal: 5, paddingVertical: 1, borderRadius: 7 },
  rest: { position: "absolute", right: 3, bottom: 3, paddingHorizontal: 5, paddingVertical: 1, borderRadius: 7 },
  ring: { position: "absolute", top: -3, left: -3, right: -3, bottom: -3, borderRadius: 13, borderWidth: 2.5 },
  unfolded: { paddingTop: 12, paddingBottom: 14 },
  dayName: { marginBottom: 10 },
  card: { width: 122 },
  cardName: { marginTop: 8 },
});
