import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";
import { Picture, Press, Progress, RoundButton, Title, Txt, useKitSize } from "@/kit";
import { pauseTransfer, resumeTransfer } from "../engineApi";
import { posterOf } from "../parts/localArt";
import { nameText, queueNote, type Say } from "../parts/words";
import { QueueRowSheet } from "./QueueRowSheet";
import { useRetrySeconds } from "./useRetrySeconds";

/** Un titre qui arrive, ou une série entière : où il en est, et le geste qui l'arrête ou le relance. */
export const QueueRow = memo(function QueueRow({ row }: { row: OfflineQueueRow }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const { pad } = useKitSize();
  const [asked, setAsked] = useState(false);
  const seconds = useRetrySeconds(row.retryAt);
  const name = nameText(row.name, say);
  const note = queueNote(row, seconds, say);
  const stops = row.canPause;
  const gesture = stops ? "pauseNamed" : "resumeNamed";
  return (
    <View style={st.row}>
      <Press label={`${name}, ${note}`} hint={t("offline:moreActions")} scale={0.985} onPress={() => setAsked(true)} style={st.main}>
        <Picture source={posterOf(row.itemId)} name={name} radius={9} style={{ width: pad ? 66 : 52 }} />
        <View style={st.words}>
          <Title size="item" lines={2}>{name}</Title>
          <Txt kind="note" tone={row.state === "failed" ? "bad" : "ink3"} num lines={2}>{note}</Txt>
          <Progress value={(row.percent ?? 0) / 100} style={st.bar} />
        </View>
      </Press>
      <RoundButton
        size={44} icon={stops ? "pause-fill" : row.state === "failed" ? "arrow_clockwise-bold" : "play-fill"} disabled={!stops && !row.canResume}
        label={t(`offline:${gesture}`, { title: name })}
        onPress={() => row.titles.forEach((title) => {
          if (stops && title.canPause) pauseTransfer(title.fileId);
          else if (!stops && title.canResume) resumeTransfer(title.fileId);
        })}
      />
      <QueueRowSheet row={row} visible={asked} onClose={() => setAsked(false)} />
    </View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14, paddingVertical: 11 },
  main: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1, gap: 2 },
  bar: { marginTop: 8 },
});
