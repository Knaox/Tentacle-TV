/**
 * LE CALENDRIER : une période que l'extension nomme, ses voisines, et ses jours, que le moteur a rangés (`days`). Trois
 * façons de le lire : la semaine (sept jours en bande et leur fil ; sept colonnes sur une tablette couchée), le fil des
 * jours, et le mois en affiches. Aujourd'hui se voit d'un coup d'œil ; d'une période à l'autre, on glisse du bon côté.
 */
import { memo, useEffect, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInLeft, FadeInRight, useReducedMotion } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Message, RoundButton, Title, useKitSize } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { useViewScope } from "../act/ViewScope";
import type { NodeOf, ViewCalendarDay, ViewCalendarEvent } from "../types";
import { AgendaDays } from "./AgendaDays";
import { MonthBoard } from "./MonthBoard";
import { WeekColumns } from "./WeekColumns";
import { WeekStrip } from "./WeekStrip";

/** Un jour et ses sorties, prêts à dessiner. */
export interface Day extends ViewCalendarDay { list: ViewCalendarEvent[] }

export const CalendarNode = memo(function CalendarNode({ node, at }: { node: NodeOf<"calendar">; at: string }) {
  const { t } = useTranslation("extensionViews");
  const { wide } = useKitSize();
  const { restate } = useViewScope();
  const { mode, param, value, title, prev, next, today, events, days: arranged } = node;
  const days = useMemo<Day[]>(() => (arranged ?? []).map((day) => ({ ...day, list: day.events.map((rank) => events[rank]).filter(Boolean) })), [arranged, events]);
  const still = useReducedMotion();
  const was = useRef(value);
  const way = value === was.current ? 0 : value > was.current ? 1 : -1;
  useEffect(() => { was.current = value; }, [value]);
  const go = (period: string | null) => { if (period) restate({ [param]: period }); };
  const empty = events.length === 0;
  const entering = still || way === 0 ? undefined : (way > 0 ? FadeInRight : FadeInLeft).duration(260);
  return (
    <View>
      <View style={st.head}>
        <Title size="card" lines={2} style={st.title}>{title.charAt(0).toUpperCase() + title.slice(1)}</Title>
        {today && today !== value && !days.some(({ when, inside }) => when === "today" && inside) ? <Button size="small" onPress={() => go(today)}>{t("today")}</Button> : null}
        {prev || next ? (
          <>
            <RoundButton size={40} icon="caret_left-bold" label={t("previousPeriod")} disabled={prev === null} onPress={() => go(prev)} />
            <RoundButton size={40} icon="caret_right-bold" label={t("nextPeriod")} disabled={next === null} onPress={() => go(next)} />
          </>
        ) : null}
      </View>
      <Animated.View key={`${mode}:${value}`} entering={entering}>
        {mode === "month" && days.length > 0 ? <MonthBoard days={days} at={at} />
          : mode === "week" && wide && days.length > 0 ? <WeekColumns days={days} at={at} />
            : (
              <>
                {mode === "week" && days.length > 0 ? <NoPull><WeekStrip days={days} /></NoPull> : null}
                {empty ? null : <AgendaDays days={days} at={at} />}
              </>
            )}
      </Animated.View>
      {empty && mode !== "month" ? <Message art={{ icon: "calendar_blank-regular" }} title={t("emptyPeriod")} text={t("emptyPeriodText")} style={st.empty} /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 8, marginBottom: 14 },
  title: { flex: 1 },
  empty: { marginTop: 28 },
});
