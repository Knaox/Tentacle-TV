/** Des étapes : chacune son repère, son nom, ce qu'il y a à y faire. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Txt, useSkin } from "@/kit";
import type { NodeOf } from "../types";
import { Nodes } from "./Nodes";

export const StepsNode = memo(function StepsNode({ node: { items }, at }: { node: NodeOf<"steps">; at: string }) {
  const { t } = useTranslation("extensionViews");
  const { styles } = useSkin();
  const said = { done: t("stepDone"), error: t("stepError"), todo: t("stepTodo"), current: "" } as const;
  return (
    <View>
      {items.map((step, rank) => {
        const { state } = step;
        const last = rank === items.length - 1;
        return (
          <View key={rank} style={st.step}>
            <View style={st.rail}>
              <Animated.View style={[st.mark, state === "done" ? styles.fill.okBg : state === "error" ? styles.fill.badBg : state === "current" ? styles.fill.key : styles.fill.fill2]}>
                {state === "done" ? <Icon name="check-bold" size={14} tone="ok" /> : state === "error" ? <Icon name="x-bold" size={14} tone="bad" /> : <Txt kind="tag" num tone={state === "current" ? "onKey" : "ink3"}>{String(rank + 1)}</Txt>}
              </Animated.View>
              {last ? null : <Animated.View style={[st.thread, styles.fill.line]} />}
            </View>
            <View style={[st.body, last && st.lastBody]}>
              <View accessible accessibilityLabel={[step.title, said[state]].filter(Boolean).join(", ")}><Txt kind="strong" tone={state === "todo" ? "ink3" : "ink"}>{step.title}</Txt></View>
              {step.text ? <Txt kind="note" tone="ink2">{step.text}</Txt> : null}
              {step.children.length > 0 ? <View style={st.inside}><Nodes nodes={step.children} at={`${at}.${rank}`} dense /></View> : null}
            </View>
          </View>
        );
      })}
    </View>
  );
});

const st = StyleSheet.create({
  step: { flexDirection: "row", gap: 14 },
  rail: { alignItems: "center", width: 28 },
  mark: { width: 28, height: 28, borderRadius: 14, alignItems: "center", justifyContent: "center" },
  thread: { flex: 1, width: 2, marginVertical: 5 },
  body: { flex: 1, minWidth: 0, gap: 4, paddingTop: 3, paddingBottom: 24 },
  lastBody: { paddingBottom: 0 },
  inside: { marginTop: 10 },
});
