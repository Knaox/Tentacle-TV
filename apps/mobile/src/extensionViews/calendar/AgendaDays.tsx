/** Le fil des jours : chacun son numéro en grand, ses sorties dessous. Un jour passé s'efface un peu ; un jour vide se tait. */
import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { GiantTitle, Tag, Txt, useKitSize } from "@/kit";
import type { Day } from "./CalendarNode";
import { EventLine } from "./EventLine";
import { useDayPlace } from "./jump";

export const AgendaDays = memo(function AgendaDays({ days, at }: { days: readonly Day[]; at: string }) {
  // Aujourd'hui garde sa place, même sans rien : on sait où l'on est.
  return <>{days.filter(({ list, when }) => list.length > 0 || when === "today").map((day) => <AgendaDay key={day.date} day={day} at={at} />)}</>;
});

const AgendaDay = memo(function AgendaDay({ day, at }: { day: Day; at: string }) {
  const { t } = useTranslation("extensionViews");
  const { pad } = useKitSize();
  const ref = useRef<View>(null);
  useDayPlace(day.date, ref);
  const now = day.when === "today", past = day.when === "past";
  const month = day.label.replace(/^\S+\s+/, "").replace(/[\d,]/g, "").trim();
  return (
    <View ref={ref} collapsable={false} style={[st.day, past && st.past]}>
      <View style={st.head} accessible accessibilityRole="header" accessibilityLabel={[day.label, now && t("today")].filter(Boolean).join(", ")}>
        {day.number !== null ? <GiantTitle size="page" max={46} lines={1} width={80}>{String(day.number)}</GiantTitle> : null}
        <Txt kind="strong">{day.name}</Txt>
        <Txt kind="note" tone="ink3">{month}</Txt>
        {now ? <View><Tag tone="key">{t("today")}</Tag></View> : null}
      </View>
      {day.list.length === 0 ? <Txt kind="note" tone="ink3" style={st.none}>{t("noEvents")}</Txt> : null}
      <View style={pad ? st.pairs : null}>{day.list.map((event) => <View key={event.id} style={pad ? st.half : null}><EventLine event={event} at={at} /></View>)}</View>
    </View>
  );
});

const st = StyleSheet.create({
  day: { marginTop: 22 },
  past: { opacity: 0.62 },
  head: { flexDirection: "row", alignItems: "center", gap: 10, marginBottom: 2 },
  none: { marginTop: 4 },
  pairs: { flexDirection: "row", flexWrap: "wrap", columnGap: 28 },
  half: { width: "47%" },
});
