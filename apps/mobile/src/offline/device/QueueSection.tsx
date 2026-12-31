import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineQueueHead } from "@tentacle-tv/core/generated/OfflineQueueHead";
import { Button, Divider, GiantTitle, Progress, Txt, useContentWidth, useKitSize } from "@/kit";
import { pauseAllTransfers, resumeAllTransfers, resumeTransfer } from "../engineApi";
import { continueOnMobileData } from "../transferGate";
import { phraseText, type Say } from "../parts/words";
import { MoreButton } from "./MoreButton";
import { QueueRow } from "./QueueRow";

interface Props {
  queue: OfflineQueueHead;
  focusItemId: string | null;
  onMore: () => void;
}

/** Ce qui arrive : l'avancement du lot en grand, son geste, puis chaque titre. */
export const QueueSection = memo(function QueueSection({ queue, focusItemId, onMore }: Props) {
  const { t } = useTranslation(["offline", "downloads"]);
  const width = useContentWidth();
  const { pad } = useKitSize();
  // Le titre qu'une notification vient montrer passe devant ; les autres gardent l'ordre de la file.
  const rows = useMemo(() => {
    const leads = (row: OfflineQueueHead["rows"][number]): boolean => row.titles.some((title) => title.itemId === focusItemId);
    return focusItemId === null ? queue.rows : [...queue.rows.filter(leads), ...queue.rows.filter((row) => !leads(row))];
  }, [queue.rows, focusItemId]);
  const number = queue.percent === null ? queue.receivedText : `${queue.percent} %`;
  return (
    <View style={st.section}>
      <View style={st.head}>
        <GiantTitle size="film" lines={1} width={width * 0.52}>{number}</GiantTitle>
        <View style={st.words} accessibilityLiveRegion="polite">
          <Txt kind="note" tone="ink2" num style={st.right}>{t("offline:queueCount", { count: queue.flying })}</Txt>
          <Txt kind="note" tone="ink2" num style={st.right}>{phraseText(queue.moodText, t as Say)}</Txt>
        </View>
      </View>
      <Progress value={(queue.percent ?? 0) / 100} height={8} label={t("offline:overviewProgressLabel")} style={st.bar} />
      <View style={st.gestures}>
        <View style={pad ? null : st.grow}><MainGesture queue={queue} wide={!pad} /></View>
        <MoreButton onPress={onMore} />
      </View>
      <View style={st.rows}>
        {rows.map((row, i) => (
          <View key={row.key}>
            {i > 0 ? <Divider /> : null}
            <QueueRow row={row} />
          </View>
        ))}
      </View>
    </View>
  );
});

/** Le geste de toute la file ; lequel vaut maintenant, le moteur le dit. */
function MainGesture({ queue, wide }: { queue: OfflineQueueHead; wide: boolean }) {
  const { t } = useTranslation("offline");
  switch (queue.gesture) {
    case "acceptCellular": return <Button wide={wide} icon="wifi_high-regular" onPress={continueOnMobileData}>{t("continueOnCellular")}</Button>;
    case "pauseAll": return <Button wide={wide} icon="pause-fill" onPress={pauseAllTransfers}>{t("pauseAll")}</Button>;
    case "retryFailed": return <Button wide={wide} icon="arrow_clockwise-bold" onPress={() => retryFailed(queue)}>{t("retryAll")}</Button>;
    case "resumeAll": return <Button wide={wide} icon="play-fill" disabled={!queue.canResume} onPress={resumeAllTransfers}>{t("resumeAll")}</Button>;
  }
}

/** « Tout réessayer » : chaque titre en échec repart. */
export function retryFailed(queue: OfflineQueueHead): void {
  for (const title of queue.rows.flatMap((row) => row.titles)) if (title.state === "failed") resumeTransfer(title.fileId);
}

const st = StyleSheet.create({
  section: { marginTop: 18 },
  head: { flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between", gap: 16 },
  words: { flex: 1, paddingBottom: 6 },
  right: { textAlign: "right" },
  bar: { marginTop: 12 },
  gestures: { flexDirection: "row", gap: 10, marginTop: 16 },
  grow: { flex: 1 },
  rows: { marginTop: 14 },
});
