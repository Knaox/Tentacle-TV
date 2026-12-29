import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineQueueRow } from "@tentacle-tv/core/generated/OfflineQueueRow";
import type { OfflineQueueTitle } from "@tentacle-tv/core/generated/OfflineQueueTitle";
import { Caption, OptionRow, Panel, RoundButton, Row, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { pauseTransfer, resumeTransfer } from "../engineApi";
import { nameText, phraseText, queueNote, type Say } from "../parts/words";
import { useConnectivity } from "../useConnectivity";
import { removeTitles } from "./removeTitles";

/** Les gestes d'un titre qui arrive ; d'une série, chacun de ses épisodes. */
export function QueueRowSheet({ row, visible, onClose }: { row: OfflineQueueRow; visible: boolean; onClose: () => void }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const router = useRouter();
  const online = useConnectivity().state === "online";
  const name = nameText(row.name, say);
  const then = (gesture: () => void) => () => {
    onClose();
    gesture();
  };
  return (
    <Sheet visible={visible} onClose={onClose} label={name}>
      <SheetScroll>
        <Title size="card" lines={2}>{name}</Title>
        <Txt kind="note" tone="ink3" style={st.note}>{queueNote(row, null, say)}</Txt>
        {row.canPause ? <OptionRow icon="pause-fill" title={t("offline:pause")} onPress={then(() => row.titles.forEach((title) => { if (title.canPause) pauseTransfer(title.fileId); }))} /> : null}
        {row.canResume ? <OptionRow icon="arrow_clockwise-bold" title={t(row.state === "failed" ? "offline:retry" : "offline:resume")} onPress={then(() => row.titles.forEach((title) => { if (title.canResume) resumeTransfer(title.fileId); }))} /> : null}
        {online && row.detailId ? <OptionRow icon="info-regular" title={t("offline:openTitle")} onPress={then(() => router.push(`/media/${row.detailId}`))} /> : null}
        <OptionRow icon="x-bold" danger title={t(row.series ? "offline:giveUpSeries" : "offline:giveUp")} onPress={then(() => void removeTitles(row.files, say))} />
        {row.series ? (
          <View>
            <Caption>{t("offline:rowEpisodes", { count: row.titles.length })}</Caption>
            <Panel>{row.titles.map((title) => <Episode key={title.fileId} title={title} />)}</Panel>
          </View>
        ) : null}
      </SheetScroll>
    </Sheet>
  );
}

function Episode({ title }: { title: OfflineQueueTitle }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const name = nameText(title.name, t as Say);
  const stops = title.canPause;
  return (
    <Row
      title={name} note={phraseText(title.note, t as Say)}
      right={(
        <RoundButton
          size={40} icon={stops ? "pause-fill" : title.state === "failed" ? "arrow_clockwise-bold" : "play-fill"} disabled={!stops && !title.canResume}
          label={t(stops ? "offline:pauseNamed" : "offline:resumeNamed", { title: name })}
          onPress={() => (stops ? pauseTransfer(title.fileId) : resumeTransfer(title.fileId))}
        />
      )}
    />
  );
}

const st = StyleSheet.create({ note: { marginTop: 4, marginBottom: 10 } });
