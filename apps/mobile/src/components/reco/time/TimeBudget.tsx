import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View, type FlatList } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { TimeBudgetPick } from "@tentacle-tv/core/generated/TimeBudgetPick";
import { GiantTitle, Panel, Rail, Section, Slider, Txt, useKitSize } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { ROW_IMAGES } from "@/components/titles/imageSizes";
import { durationText } from "@/components/titles/words";
import { TimePoster } from "./TimePoster";
import { useEndTime } from "./useEndTime";

interface TimeBudgetProps {
  /** Les titres de la bibliothèque que la page recommande, dans l'ordre. */
  suggested: readonly string[];
}

const GAP = 10;

/**
 * « COMBIEN DE TEMPS AVEZ-VOUS ? » On règle le temps de sa soirée : les titres qui tiennent restent allumés, du plus court
 * au plus long, et la rangée suit le doigt jusqu'au dernier qui tient. Le moteur donne les titres, les crans, et combien
 * tiennent à chacun : pendant le geste, rien ne se demande.
 */
export const TimeBudget = memo(function TimeBudget({ suggested }: TimeBudgetProps) {
  const { t } = useTranslation();
  const { pad } = useKitSize();
  const [stop, setStop] = useState<number | null>(null);
  const [long, setLong] = useState(false);
  const budget = useCoreQuery({ domain: "discovery", type: "timeBudget", suggested: [...suggested], long, imageSizes: ROW_IMAGES });
  // Les films fleuves arrivent dans une seconde réponse : la première reste à l'écran jusque-là.
  const kept = useRef(budget.data);
  if (budget.data) kept.current = budget.data;
  const view = budget.data ?? kept.current;
  const at = stop ?? view?.kept ?? 0;
  const now = view?.stops[at];
  const fits = useSharedValue(0);
  const lit = now?.fits ?? 0;
  useEffect(() => { fits.value = lit; }, [fits, lit]);

  const keep = useCoreGesture({ ask: (minutes: number) => ({ domain: "discovery", type: "timeBudgetKeep", minutes }) });
  const change = useCallback((next: number) => {
    const index = Math.round(next);
    setStop(index);
    if (view && index >= view.longFrom) setLong(true);
  }, [view]);
  const done = useCallback((next: number) => {
    const chosen = view?.stops[Math.round(next)];
    if (chosen) void keep.run(chosen.minutes);
  }, [view, keep]);

  const list = useRef<FlatList<TimeBudgetPick>>(null);
  const width = pad ? 112 : 86;
  useEffect(() => {
    // Le dernier qui tient reste en vue, avec un avant-goût de ceux qui ne tiennent pas encore.
    if (stop !== null && lit > 0) list.current?.scrollToOffset({ offset: Math.max(0, (lit - (pad ? 6 : 3)) * (width + GAP)), animated: true });
  }, [lit, stop, width, pad]);

  const ends = useEndTime(now && !now.endless ? now.minutes : null);
  const time = now ? durationText(t, now.minutes) : "";
  const count = lit === 0 ? t("mueDiscover:timeNone") : t("mueDiscover:timeCount", { count: lit });
  const said = now?.endless ? t("mueDiscover:timeWhole") : t("mueDiscover:timeEnd", { time: ends });
  const render = useCallback((pick: TimeBudgetPick, index: number) => <TimePoster pick={pick} index={index} fits={fits} width={width} />, [fits, width]);
  const picks = view?.picks;
  const words = useMemo(() => (
    <View style={pad ? st.aside : null}>
      <Txt kind="note" tone="ink2" num style={st.right}>{said}</Txt>
      <Txt kind="note" tone="ink3" num style={st.right}>{count}</Txt>
    </View>
  ), [pad, said, count]);
  if (!view || !picks || picks.length === 0) return null;
  const slider = (
    <NoPull style={pad ? st.track : undefined}>
      <Slider label={t("mueDiscover:timeSlider")} spoken={`${time}, ${count}`} value={at} min={0} max={view.stops.length - 1} step={1} onChange={change} onDone={done} />
    </NoPull>
  );
  const big = (
    <View style={[st.big, pad && st.bigPad]}>
      <GiantTitle size="page" max={pad ? 60 : 46} lines={1}>{time}</GiantTitle>
      {now?.endless ? <Txt kind="strong" tone="key" style={st.more}>{t("mueDiscover:timeMore")}</Txt> : null}
    </View>
  );
  return (
    <Section title={t("mueDiscover:timeTitle")}>
      <Panel loose style={pad ? st.panelPad : st.panel}>
        {pad ? <>{big}{slider}{words}</> : <><View style={st.head}>{big}{words}</View>{slider}</>}
      </Panel>
      <View style={st.gap} />
      <Rail listRef={list} items={picks} keyOf={keyOf} render={render} itemWidth={width} gap={GAP} />
    </Section>
  );
});

const keyOf = (pick: TimeBudgetPick) => pick.id;

const st = StyleSheet.create({
  panel: { paddingVertical: 14, paddingHorizontal: 18 },
  panelPad: { flexDirection: "row", alignItems: "center", gap: 28, paddingVertical: 18, paddingHorizontal: 26 },
  head: { flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between", gap: 12 },
  big: { flexDirection: "row", alignItems: "flex-end", gap: 8, flexShrink: 1 },
  bigPad: { width: 220 },
  more: { marginBottom: 6 },
  track: { flex: 1 },
  aside: { width: 150 },
  right: { textAlign: "right" },
  gap: { height: 14 },
});
