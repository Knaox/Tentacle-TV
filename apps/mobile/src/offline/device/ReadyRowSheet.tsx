import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineReadyRow } from "@tentacle-tv/core/generated/OfflineReadyRow";
import type { OfflineReadyTitle } from "@tentacle-tv/core/generated/OfflineReadyTitle";
import { Caption, OptionRow, Panel, RoundButton, Row, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { ConfirmSheet } from "@/quickConnect/ConfirmSheet";
import { aimPlayer, openPlayer } from "@/player/openPlayer";
import { setAutoDeleteAfterWatch } from "../engineApi";
import { markWatched } from "../parts/markWatched";
import { scheduleText } from "../parts/scheduleText";
import { nameText, readyNote, type Say } from "../parts/words";
import { DeleteAfter, type DeleteDelay } from "./DeleteAfter";
import { removeTitles } from "./removeTitles";

/** Les gestes d'un titre prêt ; d'une série, chacun de ses épisodes. Rien n'est demandé au serveur. */
export function ReadyRowSheet({ row, visible, onClose }: { row: OfflineReadyRow; visible: boolean; onClose: () => void }) {
  const { t, i18n } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const router = useRouter();
  const [sure, setSure] = useState(false);
  const series = row.seriesKey !== null;
  const missing = row.titles.reduce((sum, title) => sum + title.subtitlesMissing, 0);
  const then = (gesture: () => void) => () => {
    onClose();
    gesture();
  };
  const setDelay = (delay: DeleteDelay): void => {
    for (const file of row.files) setAutoDeleteAfterWatch(file, delay !== null, delay ?? 0);
  };
  return (
    <>
      <Sheet visible={visible} onClose={onClose} label={row.title}>
        <SheetScroll>
          <Title size="card" lines={2}>{row.title}</Title>
          <Txt kind="note" tone="ink3" num style={st.note}>{readyNote(row, say)}</Txt>
          {row.deleteScheduledAt !== null ? <Txt kind="note" tone="warn" style={st.note}>{scheduleText(row.deleteScheduledAt, say, i18n.language)}</Txt> : null}
          {missing > 0 ? <Txt kind="note" tone="ink3" style={st.note}>{t("offline:subtitlesMissing", { count: missing })}</Txt> : null}
          <View style={st.gestures}>
            <OptionRow icon="play-fill" title={t("offline:play")} onPress={then(() => openPlayer(row.playItemId))} />
            {row.detailId ? <OptionRow icon="info-regular" title={t("offline:openTitle")} onPress={then(() => router.push(`/media/${row.detailId}`))} /> : null}
            <OptionRow icon={row.watched ? "eye_slash-regular" : "eye-regular"} title={t(row.watched ? "offline:markUnwatched" : "offline:markWatched")} onPress={then(() => markWatched(row.titles.map((title) => title.itemId), !row.watched))} />
          </View>
          <DeleteAfter value={row.autoDelete ? row.autoDeleteDelayMinutes : null} onChange={setDelay} />
          {series ? (
            <View>
              <Caption>{t("offline:episodesHere")}</Caption>
              <Panel>{row.titles.map((title) => <Episode key={title.fileId} title={title} onPlay={onClose} />)}</Panel>
            </View>
          ) : null}
          <OptionRow icon="trash-regular" danger title={t(series ? "offline:removeEpisodes" : "offline:remove")} onPress={then(() => setSure(true))} />
        </SheetScroll>
      </Sheet>
      <ConfirmSheet
        asked={sure ? { title: t("offline:bulkRemoveConfirmTitle", { count: row.files.length }), text: t("offline:removeConfirmMessage"), confirm: t("offline:actionRemove") } : null}
        onConfirm={() => void removeTitles(row.files, say)}
        onClose={() => setSure(false)}
      />
    </>
  );
}

function Episode({ title, onPlay }: { title: OfflineReadyTitle; onPlay: () => void }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const name = nameText(title.name, t as Say);
  return (
    <Row
      title={name} note={[title.sizeText, title.watched ? t("offline:watched") : null].filter(Boolean).join(", ")}
      right={(
        <View style={st.pair}>
          <RoundButton size={40} icon="play-fill" label={t("offline:playNamed", { title: name })} onPressIn={() => aimPlayer(title.itemId)} onPress={() => { onPlay(); openPlayer(title.itemId); }} />
          <RoundButton size={40} icon="trash-regular" label={`${t("offline:remove")} : ${name}`} onPress={() => void removeTitles([title.fileId], t as Say)} />
        </View>
      )}
    />
  );
}

const st = StyleSheet.create({
  note: { marginTop: 4 },
  gestures: { marginTop: 8 },
  pair: { flexDirection: "row", gap: 8 },
});
