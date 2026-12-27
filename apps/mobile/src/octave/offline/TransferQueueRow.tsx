/**
 * Octave (mobile) — une rangée de la FILE des transferts : la pochette, l'anneau qui s'y remplit, le titre, l'étape en mots, et à
 * droite le geste de la rangée (pause, reprise, réessai). Toucher la rangée ouvre ses actions.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { KeptMusicTrack } from "@tentacle-tv/offline-core";
import { keptToTrack, trackFraction, trackStage } from "@tentacle-tv/offline-core/music";
import { Press, RoundButton, Txt } from "@/kit";
import { Artwork } from "../pages/ui/Artwork";
import { keptMusicResourceUri } from "./engineMusic";
import { ProgressRing } from "./ProgressRing";
import { applyRowGesture, rowGesture } from "./transferGestures";

const ART = 44;
const GESTURE_ICON = { pause: "pause-fill", resume: "play-fill", retry: "arrow_clockwise-bold" } as const;

/** L'étape en mots ; une pause voulue se dit « En pause » (la règle partagée la range parmi l'attente). */
export function useStageText(k: KeptMusicTrack): string {
  const { t } = useTranslation("musicOffline");
  if (k.status === "paused" && k.pausedByUser) return t("transfers.stage.paused");
  const stage = trackStage(k);
  if (stage === "transferring") return t("transfers.stage.transferring", { percent: Math.floor(trackFraction(k) * 100) });
  if (stage === "preparing") return t("transfers.stage.preparing");
  if (stage === "failed") return t("transfers.stage.failed");
  return t("transfers.stage.waiting");
}

export const TransferQueueRow = memo(function TransferQueueRow({ kept, onOpen }: { kept: KeptMusicTrack; onOpen: (kept: KeptMusicTrack) => void }) {
  const { t } = useTranslation("musicOffline");
  const stage = useStageText(kept);
  const gesture = rowGesture(kept);
  const label = gesture === "retry" ? t("retry") : t(`transfers.${gesture}`);
  const failed = kept.status === "error";
  return (
    <View style={st.row}>
      <Press label={`${kept.title}, ${stage}`} scale={0.985} onPress={() => onOpen(kept)} style={st.main}>
        <View>
          <Artwork url={keptToTrack(kept, keptMusicResourceUri).artworkUrl} size={ART} />
          {failed ? null : <View style={st.ring}><ProgressRing fraction={trackFraction(kept)} size={30} stroke={3} color="#ffffff" /></View>}
        </View>
        <View style={st.words}>
          <Txt kind="row" lines={1}>{kept.title}</Txt>
          <Txt kind="note" tone={failed ? "bad" : "ink3"} lines={1} num>{kept.artist ? `${stage}, ${kept.artist}` : stage}</Txt>
        </View>
      </Press>
      <RoundButton icon={GESTURE_ICON[gesture]} label={`${label}, ${kept.title}`} kind="plain" size={40} onPress={() => applyRowGesture(kept, gesture)} />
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
