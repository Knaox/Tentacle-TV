/** Une période du calendrier, telle que son mode la montre ; et sa forme, le temps que ses jours arrivent. */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Bone, Message, useKitSize } from "@/kit";
import type { NodeOf } from "../types";
import { AgendaDays } from "./AgendaDays";
import type { Day } from "./CalendarNode";
import { MonthBoard } from "./MonthBoard";
import { WeekColumns } from "./WeekColumns";
import { WeekStrip } from "./WeekStrip";

interface CalendarPeriodProps {
  node: NodeOf<"calendar">;
  at: string;
  /** Vide, la période se tait : l'extension le dit dessous, avec ses mots. */
  hushed?: boolean;
  /** Un jour du mois est déplié : sa rangée garde le doigt pour elle. */
  onUnfold?: (open: boolean) => void;
}

export const CalendarPeriod = memo(function CalendarPeriod({ node: { mode, events, days: arranged }, at, hushed, onUnfold }: CalendarPeriodProps) {
  const { t } = useTranslation("extensionViews");
  const { wide } = useKitSize();
  const days = useMemo<Day[]>(() => (arranged ?? []).map((day) => ({ ...day, list: day.events.map((rank) => events[rank]).filter(Boolean) })), [arranged, events]);
  const none = events.length === 0;
  if (mode === "month" && days.length > 0) return <MonthBoard days={days} at={at} onUnfold={onUnfold} />;
  return (
    <>
      {mode === "week" && days.length > 0 ? (wide ? <WeekColumns days={days} at={at} /> : <WeekStrip days={days} />) : null}
      {none || (mode === "week" && wide) ? null : <AgendaDays days={days} at={at} />}
      {none && !hushed ? <Message art={{ icon: "calendar_blank-regular" }} title={t("emptyPeriod")} text={t("emptyPeriodText")} style={st.empty} /> : null}
    </>
  );
});

const SEVEN = [0, 1, 2, 3, 4, 5, 6];
const WEEKS = [0, 1, 2, 3, 4];

/** Sept jours, cinq semaines ou quelques lignes, aux tailles de ce qui vient. */
export function WaitingPeriod({ mode }: { mode: NodeOf<"calendar">["mode"] }) {
  const { wide } = useKitSize();
  if (mode === "month") {
    return <View style={st.weeks}>{WEEKS.map((week) => <View key={week} style={st.row}>{SEVEN.map((day) => <Bone key={day} height={0} radius={10} rank={week} style={st.cell} />)}</View>)}</View>;
  }
  return (
    <>
      <View style={st.strip}>{SEVEN.map((day) => <Bone key={day} height={wide ? 220 : 76} radius={16} rank={day} style={st.day} />)}</View>
      {wide ? null : [0, 1, 2].map((line) => <View key={line} style={st.line}><Bone width={62} height={93} radius={10} rank={line} /><View style={st.words}><Bone width="70%" height={15} radius={7} rank={line} /><Bone width="40%" height={12} radius={6} rank={line} /></View></View>)}
    </>
  );
}

const st = StyleSheet.create({
  empty: { marginTop: 28 },
  weeks: { gap: 5, marginTop: 20 },
  row: { flexDirection: "row", gap: 5 },
  cell: { flex: 1, height: undefined, aspectRatio: 2 / 2.9 },
  strip: { flexDirection: "row", gap: 4, marginHorizontal: -4, marginBottom: 26 },
  day: { flex: 1 },
  line: { flexDirection: "row", alignItems: "center", gap: 14, paddingVertical: 8 },
  words: { flex: 1, gap: 9 },
});
