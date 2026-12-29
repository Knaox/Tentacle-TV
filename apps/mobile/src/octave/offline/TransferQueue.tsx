/**
 * Octave (mobile) — la FILE des transferts, dans la carte : les premiers titres, puis « Afficher toute la file (n titres) ». Toucher
 * une rangée ouvre ses actions : reprendre, mettre en pause, réessayer et, séparé, « Retirer de cet appareil ».
 */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { KeptTransferGesture } from "@tentacle-tv/core/generated/octave/KeptTransferGesture";
import type { KeptTransferRow } from "@tentacle-tv/core/generated/octave/KeptTransferRow";
import { Divider, OptionRow, TextLink, Txt, type IconName } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { Artwork } from "../pages/ui/Artwork";
import { SheetHead } from "../pages/ui/SheetHead";
import { useLastValue } from "../pages/ui/useLastValue";
import { TransferQueueRow, useStageText } from "./TransferQueueRow";
import { useKeepGestures } from "./useKeepGestures";
import { moveTransfers } from "./useKeptTransfers";

const PEEK = 3;

export const TransferQueue = memo(function TransferQueue({ rows, count }: { rows: readonly KeptTransferRow[]; count: number }) {
  const { t } = useTranslation("musicOffline");
  const [unfolded, setUnfolded] = useState(false);
  const [openFileId, setOpenFileId] = useState<number | null>(null);
  const close = useCallback(() => setOpenFileId(null), []);
  const open = useCallback((one: KeptTransferRow) => setOpenFileId(one.fileId), []);
  // La rangée ouverte est relue dans la file : son état avance pendant que la feuille est là.
  const opened = openFileId === null ? null : (rows.find((one) => one.fileId === openFileId) ?? null);
  const shown = useLastValue(opened);
  if (count === 0) return null;
  return (
    <View style={st.wrap}>
      <Divider />
      <Txt kind="caption" tone="ink3" accessibilityRole="header" style={st.heading}>{t("transfers.queue")}</Txt>
      {(unfolded ? rows : rows.slice(0, PEEK)).map((one) => <TransferQueueRow key={one.fileId} row={one} onOpen={open} />)}
      {count > PEEK ? (
        <TextLink tone="key" onPress={() => setUnfolded((was) => !was)} style={st.more}>{unfolded ? t("transfers.queueLess") : t("transfers.queueMore", { count })}</TextLink>
      ) : null}
      <Sheet visible={opened !== null} onClose={close} label={shown?.title ?? ""}>
        {shown ? <SheetScroll><RowActions row={shown} onClose={close} /></SheetScroll> : null}
      </Sheet>
    </View>
  );
});

const GESTURE: Record<KeptTransferGesture, { label: string; icon: IconName }> = {
  pause: { label: "transfers.pause", icon: "pause-regular" },
  resume: { label: "transfers.resume", icon: "play-regular" },
  retry: { label: "retry", icon: "arrow_clockwise-bold" },
};

function RowActions({ row, onClose }: { row: KeptTransferRow; onClose: () => void }) {
  const { t } = useTranslation("musicOffline");
  const gestures = useKeepGestures();
  return (
    <>
      <SheetHead art={<Artwork url={row.artworkUrl} size={56} />} title={row.title} note={useStageText(row)} />
      <OptionRow title={t(GESTURE[row.gesture].label)} icon={GESTURE[row.gesture].icon} onPress={() => { moveTransfers(row.gesture, row.fileId); onClose(); }} />
      <OptionRow title={t("remove")} icon="trash-regular" danger onPress={() => { void gestures.remove({ fileId: row.fileId }); onClose(); }} />
    </>
  );
}

const st = StyleSheet.create({
  wrap: { marginTop: 14 },
  heading: { marginTop: 14, marginBottom: 4 },
  more: { marginTop: 0, marginBottom: -10 },
});
