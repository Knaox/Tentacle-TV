import { memo, useEffect, useState } from "react";
import { StyleSheet, Text, View, useWindowDimensions, type TextStyle } from "react-native";
import type { PlayerSubtitle } from "@tentacle-tv/core/generated/PlayerSubtitle";
import type { PlayerSubtitleFile } from "@tentacle-tv/core/generated/PlayerSubtitleFile";
import type { SubtitleCue } from "@tentacle-tv/core/generated/SubtitleCue";
import type { SubtitleSegment } from "@tentacle-tv/core/generated/SubtitleSegment";
import { TABLET_MIN_WIDTH } from "@/theme";
import type { FilmClock } from "../session/clock";
import { cueNow } from "./cueAt";
import { useCues } from "./useCues";

interface Props {
  subtitle: PlayerSubtitle;
  files: readonly PlayerSubtitleFile[];
  clock: FilmClock;
}

/** La réplique du moment. Elle suit l'horloge du film, et se réveille à son bord exact, pas au prochain quart de seconde. */
function useCue(cues: readonly SubtitleCue[], clock: FilmClock): SubtitleCue | null {
  const [shown, setShown] = useState<SubtitleCue | null>(null);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = (position: number, running: boolean) => {
      clearTimeout(timer);
      const { cue, until } = cueNow(cues, position);
      setShown(cue);
      if (running && until !== null) timer = setTimeout(() => look(until, true), Math.max(0, (until - position) * 1000));
    };
    const leave = clock.follow(({ position, running }) => look(position, running));
    return () => { clearTimeout(timer); leave(); };
  }, [cues, clock]);
  return shown;
}

/**
 * Les sous-titres du lecteur du système, dessinés par l'app comme mpv les dessine : du blanc cerné de noir, sans boîte. Le
 * gras, l'italique et la place (en haut, au milieu) viennent de la piste.
 */
export const Subtitles = memo(function Subtitles({ subtitle, files, clock }: Props) {
  const cue = useCue(useCues(subtitle, files), clock);
  const { width, height } = useWindowDimensions();
  if (!cue || cue.lines.length === 0) return null;
  const small = Math.min(width, height);
  const size = small >= TABLET_MIN_WIDTH ? Math.round(small * 0.028) : 16;
  const edge = Math.min(60, Math.round(height * 0.08));
  const place = cue.anchor === "middle" ? st.middle : cue.anchor === "top" ? { top: edge } : { bottom: edge };
  return (
    <View pointerEvents="none" style={[st.lines, { paddingHorizontal: Math.min(24, Math.round(width * 0.06)) }, place]}>
      {cue.lines.map((segments, index) => <Line key={index} segments={segments} size={size} />)}
    </View>
  );
});

function styleOf({ bold, italic, underline }: SubtitleSegment): TextStyle {
  return {
    ...(bold ? { fontWeight: "800" } : null),
    ...(italic ? { fontStyle: "italic" } : null),
    ...(underline ? { textDecorationLine: "underline" } : null),
  };
}

/** Le contour : React Native n'en sait pas dessiner autour des lettres, huit copies noires en tiennent lieu. */
function Line({ segments, size }: { segments: readonly SubtitleSegment[]; size: number }) {
  const near = Math.max(1, Math.round(size / 16));
  const far = near * 2;
  const around: readonly [number, number][] = [
    [-near, -near], [near, -near], [-near, near], [near, near], [-far, 0], [far, 0], [0, -far], [0, far],
  ];
  const text = [st.text, { fontSize: size, lineHeight: Math.round(size * 1.4) }];
  const words = segments.map((segment, index) => <Text key={index} style={styleOf(segment)}>{segment.text}</Text>);
  return (
    <View>
      {around.map(([x, y], index) => (
        <Text key={index} style={[text, st.edge, { transform: [{ translateX: x }, { translateY: y }] }]}>{words}</Text>
      ))}
      <Text style={text}>{words}</Text>
    </View>
  );
}

const st = StyleSheet.create({
  lines: { position: "absolute", left: 0, right: 0, alignItems: "center" },
  middle: { top: 0, bottom: 0, justifyContent: "center" },
  text: { color: "#fff", textAlign: "center", fontWeight: "500" },
  edge: { ...StyleSheet.absoluteFillObject, color: "#000" },
});
