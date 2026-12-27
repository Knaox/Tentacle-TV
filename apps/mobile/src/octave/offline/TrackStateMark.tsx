/**
 * Octave (mobile) — LA marque d'état d'un titre, la même sur toute rangée (règle unique `trackState`, offline-core) : gardé sur cet
 * appareil, en route (l'anneau), en attente, en défaut, dans la bibliothèque, ailleurs, indisponible. Chaque état a sa FORME, et
 * son nom pour VoiceOver. « Dans la bibliothèque » ne se dit que là où un titre peut venir d'ailleurs : sinon toutes les rangées
 * la portent, et elle ne distingue rien. Une session de profil ne lit rien du disque.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { trackFraction, trackStage, trackState, type TrackState } from "@tentacle-tv/offline-core/music";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Icon, type IconName } from "@/kit";
import { useMusicOfflineContext } from "./musicOfflineContext";
import { ProgressRing } from "./ProgressRing";
import { useKeptTrack } from "./useKeptMusic";

interface Props {
  track: Pick<MusicTrack, "key" | "availability" | "jellyfinId">;
  /** Le titre n'est lisible nulle part. */
  unavailable?: boolean;
}

const MARKS: Partial<Record<TrackState, { icon: IconName; tone: "ok" | "bad" | "ink3" }>> = {
  kept: { icon: "check_circle-fill", tone: "ok" },
  keepFailed: { icon: "warning-bold", tone: "bad" },
  library: { icon: "books-regular", tone: "ink3" },
  cloud: { icon: "cloud-bold", tone: "ink3" },
  unavailable: { icon: "cloud_slash-regular", tone: "bad" },
};
const SIZE = 13;

export const TrackStateMark = memo(function TrackStateMark({ track, unavailable = false }: Props) {
  const { t } = useTranslation("musicOffline");
  const { surface, provider } = useMusicOfflineContext();
  const kept = useKeptTrack(track.key);
  const stage = surface.visible ? trackStage(kept) : "none";
  const state = trackState({ availability: track.availability, jellyfinId: track.jellyfinId, keptStage: stage, unavailable });
  if (state === "library" && provider === null) return null;
  const percent = kept && stage === "transferring" ? Math.floor(trackFraction(kept) * 100) : 0;
  const going = stage === "transferring" ? t("transferring", { percent }) : t(stage === "preparing" ? "preparing" : "waiting");
  const label = state === "kept" ? t("kept") : state === "keepFailed" ? t("failed") : state === "keeping" ? going : t(`state.${state}`);
  const mark = MARKS[state];
  return (
    <View accessible accessibilityLabel={label} style={st.mark}>
      {mark ? <Icon name={mark.icon} size={SIZE} tone={mark.tone} /> : stage === "transferring" ? <ProgressRing fraction={percent / 100} size={SIZE} stroke={2.5} /> : <Icon name="clock-bold" size={SIZE - 1} tone="ink3" />}
    </View>
  );
});

const st = StyleSheet.create({ mark: { width: SIZE, height: SIZE + 2, alignItems: "center", justifyContent: "center" } });
