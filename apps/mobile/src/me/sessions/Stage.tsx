import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useIsFocused } from "@react-navigation/native";
import { formatClock, livePositionTicks } from "@tentacle-tv/shared";
import { Icon, Picture, PictureProgress, PictureTag, Progress, Txt } from "@/kit";
import { useNow } from "./useNow";

export interface Playhead {
  positionTicks: number;
  positionAt: number;
  runTimeTicks: number | null;
  isPaused: boolean;
}

interface PlaceProps extends Playhead {
  /** Horloge du serveur moins la nôtre (ms). */
  offset: number;
}

/** Où en est une lecture, entre deux relevés : la position avance seule, à la seconde. */
function usePlace({ positionTicks, positionAt, runTimeTicks, isPaused, offset }: PlaceProps) {
  const now = useNow(useIsFocused() && !isPaused);
  const at = livePositionTicks(positionTicks, positionAt, isPaused, now, offset, runTimeTicks ?? undefined);
  return { part: runTimeTicks ? Math.min(1, at / runTimeTicks) : 0, clock: [formatClock(at), runTimeTicks ? formatClock(runTimeTicks) : null].filter(Boolean).join(" / ") };
}

/** Un titre n'a pas toujours d'image large, et le serveur ne le dit pas d'avance : on la demande, l'affiche prend la place. */
function useWide(scene: string | null, poster: string | null): string | null {
  const [without, setWithout] = useState<string | null>(null);
  useEffect(() => {
    if (!scene) return undefined;
    let here = true;
    void Image.prefetch(scene, "memory-disk").then((found) => { if (here && !found) setWithout(scene); }).catch(() => undefined);
    return () => { here = false; };
  }, [scene]);
  return scene && without !== scene ? scene : poster;
}

/** L'image de ce qui se regarde, sa barre et son heure dessus. Seul ce morceau se redessine chaque seconde. */
export const Stage = memo(function Stage({ scene, poster, name, paused, ...place }: PlaceProps & { scene: string | null; poster: string | null; name: string; paused: string }) {
  const { part, clock } = usePlace(place);
  const wide = useWide(scene, poster);
  return (
    <Picture source={wide} shape="wide" radius={20} name={name}>
      <PictureTag raised>{place.isPaused ? `${paused}, ${clock}` : clock}</PictureTag>
      <PictureProgress value={part} inset={10} />
    </Picture>
  );
});

/** Une écoute n'a pas d'image large : sa barre et son heure suffisent. */
export const Listening = memo(function Listening(place: PlaceProps) {
  const { part, clock } = usePlace(place);
  return (
    <View style={st.listening}>
      <Icon name={place.isPaused ? "pause-fill" : "play-fill"} size={14} tone="ink3" />
      <Progress value={part} height={5} style={st.grow} />
      <Txt kind="note" tone="ink3" num>{clock}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  listening: { flexDirection: "row", alignItems: "center", gap: 10, marginTop: 12 },
  grow: { flex: 1 },
});
