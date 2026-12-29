import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { LiveLine } from "@tentacle-tv/core/generated/LiveLine";
import { Icon, Spinner, Txt } from "@/kit";
import { useSay } from "@/utils/said";

/** Une commande partie se suit : demandée, puis constatée ; ou l'appareil tarde, et on le dit. Sans commande, rien. */
export const CommandLine = memo(function CommandLine({ line }: { line: LiveLine | null | undefined }) {
  const { say } = useSay();
  if (!line) return null;
  const { step } = line;
  const text = say(line.text);
  return (
    <View style={st.line} accessible accessibilityLiveRegion="polite" accessibilityLabel={text}>
      {step === "late" ? <Icon name="warning_circle-regular" size={15} tone="warn" /> : step === "done" ? <Icon name="check-bold" size={14} tone="ok" /> : <Spinner size={14} />}
      <Txt kind="note" tone={step === "late" ? "warn" : step === "done" ? "ok" : "ink2"} style={st.text}>{text}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8, marginTop: 10 },
  text: { flex: 1 },
});
