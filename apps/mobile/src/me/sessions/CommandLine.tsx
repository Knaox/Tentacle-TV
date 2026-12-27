import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { Feedback } from "@tentacle-tv/shared";
import { Icon, Spinner, Txt } from "@/kit";

const ASKED = { Pause: "pauseRequested", Unpause: "resumeRequested", Stop: "stopRequested" } as const;

/** Une commande partie se suit : demandée, puis constatée ; ou l'appareil tarde, et on le dit. Sans commande, rien. */
export const CommandLine = memo(function CommandLine({ feedback }: { feedback: Feedback | undefined }) {
  const { t } = useTranslation("sessions");
  if (!feedback || feedback.command === "message") return null;
  const { command, phase } = feedback;
  if (phase === "failed") return null;
  const late = phase === "late";
  const text = late ? t("deviceLate") : phase === "done" ? t(command === "Pause" ? "paused" : command === "Unpause" ? "playing" : "stopped") : t(ASKED[command]);
  return (
    <View style={st.line} accessible accessibilityLiveRegion="polite" accessibilityLabel={text}>
      {late ? <Icon name="warning_circle-regular" size={15} tone="warn" /> : phase === "done" ? <Icon name="check-bold" size={14} tone="ok" /> : <Spinner size={14} />}
      <Txt kind="note" tone={late ? "warn" : phase === "done" ? "ok" : "ink2"} style={st.text}>{text}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 8, marginTop: 10 },
  text: { flex: 1 },
});
