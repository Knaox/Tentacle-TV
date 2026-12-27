/**
 * LE PARCOURS d'un élément : un ruban d'étapes, faites, celle où il en est, à venir ; une étape qui coince est au ton du
 * danger. En grand (`named`), chaque étape dit son nom, et la phrase de la suite les suit.
 */
import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { ActionGradient, Txt, useSkin, type TextRole } from "@/kit";
import type { ViewJourney } from "../types";

type StepState = ViewJourney["steps"][number]["state"];
const INK: Record<StepState, TextRole> = { done: "ink2", current: "ink", todo: "ink3", error: "bad" };

export const JourneyRibbon = memo(function JourneyRibbon({ journey, named, style }: { journey: ViewJourney; named?: boolean; style?: StyleProp<ViewStyle> }) {
  const { t } = useTranslation("extensionViews");
  const { steps, hint } = journey;
  const at = Math.max(0, steps.findIndex(({ state }) => state === "current" || state === "error"));
  const done = steps.every(({ state }) => state === "done");
  const where = done ? steps.length - 1 : at;
  const said = [t("stepOf", { at: where + 1, count: steps.length, label: steps[where]?.label ?? "" }), hint].filter(Boolean).join(", ");
  return (
    <View accessible accessibilityLabel={said} style={style}>
      <View style={st.ribbon}>
        {steps.map((step, rank) => (
          <View key={rank} style={st.step}>
            <Bar state={step.state} height={named ? 6 : 4} first={rank === 0} last={rank === steps.length - 1} />
            {named ? <Txt kind="tag" tone={INK[step.state]} lines={2} maxFontSizeMultiplier={1.15} style={st.name}>{step.label}</Txt> : null}
          </View>
        ))}
      </View>
      {named && hint ? <Txt kind="strong" tone="key" style={st.hint}>{hint}</Txt> : null}
    </View>
  );
});

/** Les bouts du ruban sont ronds, ses jointures droites : un seul trait en plusieurs temps. */
function Bar({ state, height, first, last }: { state: StepState; height: number; first: boolean; last: boolean }) {
  const { styles, color } = useSkin();
  const round = height / 2;
  const shape = {
    height, borderTopLeftRadius: first ? round : 0, borderBottomLeftRadius: first ? round : 0,
    borderTopRightRadius: last ? round : 0, borderBottomRightRadius: last ? round : 0, overflow: "hidden" as const,
  };
  if (state === "current") return <View style={shape}><Animated.View style={[StyleSheet.absoluteFill, styles.fill.fill2]} /><View style={st.half}><ActionGradient style={StyleSheet.absoluteFill} /></View></View>;
  if (state === "error") return <View style={[shape, { backgroundColor: color("bad") }]} />;
  return <Animated.View style={[shape, state === "done" ? styles.fill.key : styles.fill.fill2]} />;
}

const st = StyleSheet.create({
  ribbon: { flexDirection: "row", gap: 3 },
  step: { flex: 1, minWidth: 0 },
  half: { width: "62%", height: "100%" },
  name: { marginTop: 7 },
  hint: { marginTop: 10 },
});
