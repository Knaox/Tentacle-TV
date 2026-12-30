import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { OsdControls } from "./OsdControls";
import { OsdClocks, OsdTimeline } from "./OsdTimeline";
import { OsdTitle } from "./OsdTitle";
import { BAR_ROW, CONTROLS_TOP, PLAYER_EDGE, TIMELINE_TOP, TITLE_BOTTOM } from "./playerLayout";
import type { PlayerLabels, PlayerMedia, PlayerTimeline, PlayerTransport } from "./playerTypes";

/**
 * L'habillage tel qu'on le voit quand il ne tient PAS la télécommande : sous
 * un volet (la page qu'il recouvre), et pendant l'avance, où la barre montre
 * la cible. Le même dessin que `LiveOsd`, sans une seule cible de focus — le
 * vrai habillage, lui, reste monté et caché : pour tvOS, rien ne change.
 */

/** Où se pose chaque morceau de l'habillage : le même endroit pour les deux. */
export const OSD_PLACES = StyleSheet.create({
  title: { position: "absolute", left: PLAYER_EDGE, bottom: 1080 - TITLE_BOTTOM },
  bar: { position: "absolute", left: PLAYER_EDGE, top: TIMELINE_TOP },
  clocks: { position: "absolute", left: PLAYER_EDGE, top: TIMELINE_TOP + BAR_ROW },
  controls: { position: "absolute", left: PLAYER_EDGE, top: CONTROLS_TOP },
});

export interface OsdStillProps {
  media: PlayerMedia;
  timeline: PlayerTimeline;
  transport: PlayerTransport;
  paused: boolean;
  labels: PlayerLabels;
  /** Où l'on vise pendant l'avance : la barre, les durées et l'heure de fin le suivent. */
  aim?: number;
  /** La place de la vignette de l'avance, le long de la barre (`OsdTitle`). */
  clear?: { from: number; to: number };
  /** 0 → 1 : son fondu, posé sur chaque morceau (jamais sur l'écran entier). Absent : là d'un coup. */
  appear?: SharedValue<number>;
}

/** Ce qui reste à lire depuis `position` ; `null` : durée inconnue. */
export const remainingFrom = (position: number, duration: number) => (duration > 0 ? Math.max(0, duration - position) : null);

export const OsdStill = memo(function OsdStill({ media, timeline, transport, paused, labels, aim, clear, appear }: OsdStillProps) {
  const position = aim ?? timeline.position;
  const fade = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="none">
      <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.title, fade]}>
        <OsdTitle media={media} remaining={remainingFrom(position, timeline.duration)} shown clear={clear} />
      </Animated.View>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.bar, fade]}>
        <OsdTimeline {...timeline} position={position} focused={aim !== undefined} />
      </Animated.View>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.clocks, fade]}>
        <OsdClocks position={position} duration={timeline.duration} />
      </Animated.View>
      <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.controls, fade]}>
        <OsdControls transport={transport} paused={paused} labels={labels} inert />
      </Animated.View>
    </View>
  );
});
