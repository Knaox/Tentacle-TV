import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useIsFocused } from "@react-navigation/native";
import type { LivePlace } from "@tentacle-tv/core/generated/LivePlace";
import { Icon, Picture, PictureProgress, PictureTag, Progress, Txt } from "@/kit";
import { clockText, shareOf } from "@/player/screen/filmTime";
import { useNow } from "./useNow";

/** Où en est une lecture, entre deux relevés : la position avance seule, à la seconde. */
function usePlace({ seconds, atMs, durationSeconds, paused }: LivePlace) {
  const now = useNow(useIsFocused() && !paused);
  const reached = paused ? seconds : seconds + Math.max(0, now - atMs) / 1_000;
  const at = durationSeconds === null ? reached : Math.min(durationSeconds, reached);
  return { part: durationSeconds ? shareOf(at, durationSeconds) : 0, clock: [clockText(at), durationSeconds ? clockText(durationSeconds) : null].filter(Boolean).join(" / ") };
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
export const Stage = memo(function Stage({ scene, poster, name, paused, place }: { scene: string | null; poster: string | null; name: string; paused: string; place: LivePlace }) {
  const { part, clock } = usePlace(place);
  const wide = useWide(scene, poster);
  return (
    <Picture source={wide} shape="wide" radius={20} name={name}>
      <PictureTag raised>{place.paused ? `${paused}, ${clock}` : clock}</PictureTag>
      <PictureProgress value={part} inset={10} />
    </Picture>
  );
});

/** Une écoute n'a pas d'image large : sa barre et son heure suffisent. */
export const Listening = memo(function Listening({ place }: { place: LivePlace }) {
  const { part, clock } = usePlace(place);
  return (
    <View style={st.listening}>
      <Icon name={place.paused ? "pause-fill" : "play-fill"} size={14} tone="ink3" />
      <Progress value={part} height={5} style={st.grow} />
      <Txt kind="note" tone="ink3" num>{clock}</Txt>
    </View>
  );
});

const st = StyleSheet.create({
  listening: { flexDirection: "row", alignItems: "center", gap: 10, marginTop: 12 },
  grow: { flex: 1 },
});
