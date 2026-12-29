/**
 * Octave (mobile) — LA marque d'état d'un titre, la même sur toute rangée (où en est sa copie : dit par le moteur) : gardé sur cet
 * appareil, en route (l'anneau), en attente, en défaut, dans la bibliothèque, ailleurs, indisponible. Chaque état a sa FORME, et
 * son nom pour VoiceOver. « Dans la bibliothèque » ne se dit que là où un titre peut venir d'ailleurs : sinon toutes les rangées
 * la portent, et elle ne distingue rien. Une session de profil ne lit rien du disque.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Icon, type IconName } from "@/kit";
import { useMusicOfflineContext } from "./musicOfflineContext";
import { ProgressRing } from "./ProgressRing";
import { useKeptMark } from "./useKeptMusic";

interface Props {
  track: Pick<MusicTrack, "key" | "availability" | "jellyfinId">;
  /** Le titre n'est lisible nulle part. */
  unavailable?: boolean;
}

/** Ce qu'il y a à dire d'un titre : ce qui est SUR l'appareil d'abord, puis qu'il ne se lit nulle part, puis d'où il vient. */
type Told = "kept" | "keepFailed" | "keeping" | "unavailable" | "library" | "cloud";

const MARKS: Partial<Record<Told, { icon: IconName; tone: "ok" | "bad" | "ink3" }>> = {
  kept: { icon: "check_circle-fill", tone: "ok" },
  keepFailed: { icon: "warning-bold", tone: "bad" },
  library: { icon: "books-regular", tone: "ink3" },
  cloud: { icon: "cloud-bold", tone: "ink3" },
  unavailable: { icon: "cloud_slash-regular", tone: "bad" },
};
const OF_STAGE: Record<string, Told> = { complete: "kept", failed: "keepFailed" };
const SIZE = 13;

export const TrackStateMark = memo(function TrackStateMark({ track, unavailable = false }: Props) {
  const { t } = useTranslation("musicOffline");
  const { surface, provider } = useMusicOfflineContext();
  const known = useKeptMark(track.key);
  const kept = surface.visible ? known : null;
  const origin: Told = track.jellyfinId && track.availability === "library" ? "library" : "cloud";
  const state: Told = kept ? (OF_STAGE[kept.stage] ?? "keeping") : unavailable ? "unavailable" : origin;
  if (state === "library" && provider === null) return null;
  const going = kept?.stage === "transferring" ? t("transferring", { percent: kept.percent }) : t(kept?.stage === "preparing" ? "preparing" : "waiting");
  const label = state === "kept" ? t("kept") : state === "keepFailed" ? t("failed") : state === "keeping" ? going : t(`state.${state}`);
  const mark = MARKS[state];
  return (
    <View accessible accessibilityLabel={label} style={st.mark}>
      {mark ? <Icon name={mark.icon} size={SIZE} tone={mark.tone} /> : kept?.stage === "transferring" ? <ProgressRing fraction={kept.percent / 100} size={SIZE} stroke={2.5} /> : <Icon name="clock-bold" size={SIZE - 1} tone="ink3" />}
    </View>
  );
});

const st = StyleSheet.create({ mark: { width: SIZE, height: SIZE + 2, alignItems: "center", justifyContent: "center" } });
