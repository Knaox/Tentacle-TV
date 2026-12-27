/**
 * Octave (mobile) — la FILE des transferts, dans la carte : les premiers titres, puis « Afficher toute la file (n titres) ». Toucher
 * une rangée ouvre ses actions : reprendre, mettre en pause, réessayer et, séparé, « Retirer de cet appareil ».
 */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { KeptMusicTrack } from "@tentacle-tv/offline-core";
import { keptToTrack } from "@tentacle-tv/offline-core/music";
import { Divider, OptionRow, TextLink, Txt, type IconName } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { Artwork } from "../pages/ui/Artwork";
import { SheetHead } from "../pages/ui/SheetHead";
import { useLastValue } from "../pages/ui/useLastValue";
import { keptMusicResourceUri } from "./engineMusic";
import { applyRowGesture, rowGesture } from "./transferGestures";
import { TransferQueueRow, useStageText } from "./TransferQueueRow";
import { useKeepGestures } from "./useKeepGestures";

const PEEK = 3;
/** Au-delà, la file dépliée s'arrête là : le reste se lit au fil de l'eau (le compte reste dit). */
const UNFOLDED_MAX = 60;

export const TransferQueue = memo(function TransferQueue({ queue }: { queue: readonly KeptMusicTrack[] }) {
  const { t } = useTranslation("musicOffline");
  const [unfolded, setUnfolded] = useState(false);
  const [openFileId, setOpenFileId] = useState<number | null>(null);
  const close = useCallback(() => setOpenFileId(null), []);
  const open = useCallback((one: KeptMusicTrack) => setOpenFileId(one.fileId), []);
  // La rangée ouverte est relue dans la file : son état avance pendant que la feuille est là.
  const opened = openFileId === null ? null : (queue.find((one) => one.fileId === openFileId) ?? null);
  const shown = useLastValue(opened);
  if (queue.length === 0) return null;
  return (
    <View style={st.wrap}>
      <Divider />
      <Txt kind="caption" tone="ink3" accessibilityRole="header" style={st.heading}>{t("transfers.queue")}</Txt>
      {queue.slice(0, unfolded ? UNFOLDED_MAX : PEEK).map((one) => <TransferQueueRow key={one.fileId} kept={one} onOpen={open} />)}
      {queue.length > PEEK ? (
        <TextLink tone="key" onPress={() => setUnfolded((was) => !was)} style={st.more}>{unfolded ? t("transfers.queueLess") : t("transfers.queueMore", { count: queue.length })}</TextLink>
      ) : null}
      <Sheet visible={opened !== null} onClose={close} label={shown?.title ?? ""}>
        {shown ? <SheetScroll><RowActions kept={shown} onClose={close} /></SheetScroll> : null}
      </Sheet>
    </View>
  );
});

const GESTURE: Record<ReturnType<typeof rowGesture>, { label: string; icon: IconName }> = {
  pause: { label: "transfers.pause", icon: "pause-regular" },
  resume: { label: "transfers.resume", icon: "play-regular" },
  retry: { label: "retry", icon: "arrow_clockwise-bold" },
};

function RowActions({ kept, onClose }: { kept: KeptMusicTrack; onClose: () => void }) {
  const { t } = useTranslation("musicOffline");
  const gestures = useKeepGestures();
  const gesture = rowGesture(kept);
  return (
    <>
      <SheetHead art={<Artwork url={keptToTrack(kept, keptMusicResourceUri).artworkUrl} size={56} />} title={kept.title} note={useStageText(kept)} />
      <OptionRow title={t(GESTURE[gesture].label)} icon={GESTURE[gesture].icon} onPress={() => { applyRowGesture(kept, gesture); onClose(); }} />
      <OptionRow title={t("remove")} icon="trash-regular" danger onPress={() => { void gestures.remove([kept]); onClose(); }} />
    </>
  );
}

const st = StyleSheet.create({
  wrap: { marginTop: 14 },
  heading: { marginTop: 14, marginBottom: 4 },
  more: { marginTop: 0, marginBottom: -10 },
});
