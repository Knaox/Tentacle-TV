/**
 * Octave (mobile) — une rangée de la FILE des transferts : la pochette, l'anneau qui s'y remplit, le titre, l'étape en mots, et à
 * droite le geste de la rangée (pause, reprise, réessai). Toucher la rangée ouvre ses actions.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { KeptTransferRow } from "@tentacle-tv/core/generated/octave/KeptTransferRow";
import { Press, RoundButton, Txt } from "@/kit";
import { Artwork } from "../pages/ui/Artwork";
import { ProgressRing } from "./ProgressRing";
import { moveTransfers } from "./useKeptTransfers";

const ART = 44;
const GESTURE_ICON = { pause: "pause-fill", resume: "play-fill", retry: "arrow_clockwise-bold" } as const;

/** L'étape en mots. */
export function useStageText({ stage, percent }: KeptTransferRow): string {
  const { t } = useTranslation("musicOffline");
  return stage === "transferring" ? t("transfers.stage.transferring", { percent }) : t(`transfers.stage.${stage}`);
}

export const TransferQueueRow = memo(function TransferQueueRow({ row, onOpen }: { row: KeptTransferRow; onOpen: (row: KeptTransferRow) => void }) {
  const { t } = useTranslation("musicOffline");
  const stage = useStageText(row);
  const label = row.gesture === "retry" ? t("retry") : t(`transfers.${row.gesture}`);
  const failed = row.stage === "failed";
  return (
    <View style={st.row}>
      <Press label={`${row.title}, ${stage}`} scale={0.985} onPress={() => onOpen(row)} style={st.main}>
        <View>
          <Artwork url={row.artworkUrl} size={ART} />
          {failed ? null : <View style={st.ring}><ProgressRing fraction={row.percent / 100} size={30} stroke={3} color="#ffffff" /></View>}
        </View>
        <View style={st.words}>
          <Txt kind="row" lines={1}>{row.title}</Txt>
          <Txt kind="note" tone={failed ? "bad" : "ink3"} lines={1} num>{row.artist ? `${stage}, ${row.artist}` : stage}</Txt>
        </View>
      </Press>
      <RoundButton icon={GESTURE_ICON[row.gesture]} label={`${label}, ${row.title}`} kind="plain" size={40} onPress={() => moveTransfers(row.gesture, row.fileId)} />
    </View>
  );
});

const st = StyleSheet.create({
  row: { minHeight: 60, flexDirection: "row", alignItems: "center", gap: 10 },
  main: { flex: 1, minWidth: 0, flexDirection: "row", alignItems: "center", gap: 12, paddingVertical: 8 },
  // Un voile sous l'anneau : il se lit sur n'importe quelle pochette.
  ring: { ...StyleSheet.absoluteFillObject, borderRadius: 9, backgroundColor: "rgba(12, 12, 14, 0.5)", alignItems: "center", justifyContent: "center" },
  words: { flex: 1, minWidth: 0, gap: 2 },
});
