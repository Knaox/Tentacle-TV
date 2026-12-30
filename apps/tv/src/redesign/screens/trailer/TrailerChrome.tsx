import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { TRAILER_CLOSE_KEY, TRAILER_PLAYPAUSE_KEY, TRAILER_QUALITY_KEY, TRAILER_SUBTITLES_KEY, TRAILER_TIMELINE_KEY } from "@tentacle-tv/tv-core";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusTarget } from "../../focus/FocusTarget";
import { useMotion } from "../../motion/useMotion";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { OsdTimeline } from "../player/OsdTimeline";
import { PlayerButton } from "../player/PlayerButton";
import {
  BAR_ROW, CONTROLS_GAP, CONTROLS_HEIGHT, CONTROLS_TOP, PLAYER_EDGE, TIMELINE_WIDTH, TRAILER_TIMELINE_TOP, TRAILER_TITLE_BOTTOM,
} from "../player/playerLayout";
import { useChromeMotion, useChromeRow } from "../player/playerMotion";
import { BOTTOM_SHADE, PLAYER } from "../player/surfaces";
import type { TrailerTimeline, TrailerTools } from "./trailerTypes";

/**
 * L'habillage de la bande-annonce, celui du lecteur en plus court : la ligne
 * qui la nomme, le titre de l'œuvre, la barre, et UNE rangée — Lecture/Pause,
 * [Sous-titres] [Qualité], et « Voir la fiche » à l'autre bout.
 *
 * La barre est une CIBLE (`trailer:timeline`) : focalisée, ←/→ avancent et
 * reculent (règles de tv-core, posées par l'adaptateur). Pendant un
 * défilement (`scrubTarget`), elle montre où l'on vise, et la rangée n'est
 * plus qu'un dessin.
 *
 * Éteint, la barre reste montée, à l'opacité plancher : elle garde le focus.
 * La rangée, elle, se démonte ; une bande vide sous la barre
 * (`trailer:bar-bridge`) est le pont que l'intégration arme quand elle a le
 * focus : BAS → le dernier bouton visité.
 */

export interface TrailerChromeLabels {
  /** « Bande-annonce, VOSTFR ». */
  kicker: string;
  /** Le nom lu de la barre (accessibilité). */
  timeline: string;
  play: string;
  pause: string;
  subtitles: string;
  quality: string;
  /** « Voir la fiche ». */
  leave: string;
}

export interface TrailerChromeProps {
  title: string;
  labels: TrailerChromeLabels;
  timeline: TrailerTimeline;
  tools: TrailerTools;
  paused: boolean;
  /** L'habillage à l'écran — pendant un défilement aussi. */
  shown: boolean;
  /** Un volet est ouvert : l'habillage se voit dessous, sans se focaliser. */
  covered: boolean;
  scrubTarget?: number | null;
  onPlayPause?: () => void;
  onOpenSubtitles?: () => void;
  onOpenQuality?: () => void;
  onLeave?: () => void;
  /** OK sur la barre : montrer l'habillage, puis la pause (« OK puis OK »). */
  onPressTimeline?: () => void;
}

const Shade = memo(function Shade({ shown }: { shown: boolean }) {
  const p = useMotion(shown, "chrome");
  const fade = useAnimatedStyle(() => ({ opacity: p.value }));
  return (
    <Animated.View needsOffscreenAlphaCompositing={false} pointerEvents="none" style={[styles.shade, fade]}>
      <SoftGradient width={STAGE_SIZE.width} height={BOTTOM_SHADE.height} colors={BOTTOM_SHADE.colors} locations={BOTTOM_SHADE.locations} />
    </Animated.View>
  );
});

/** Présente, ou partie : à l'opacité plancher, un titre se verrait encore sur l'image. */
function usePresent(fade: SharedValue<number>) {
  return useAnimatedStyle(() => ({ opacity: fade.value > 0.001 ? 1 : 0 }));
}

export const TrailerChrome = memo(function TrailerChrome({ title, labels, timeline, shown, scrubTarget, onPressTimeline, ...row }: TrailerChromeProps) {
  const scrubbing = scrubTarget != null;
  const motion = useChromeMotion(shown, false);
  const present = usePresent(motion.fade);
  const caption = useChromeRow(motion, 0);
  const bar = useChromeRow(motion, 1);
  const buttons = useChromeRow(motion, 2);
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <Shade shown={shown} />
      <Animated.View pointerEvents="none" style={[styles.caption, present]}>
        <Animated.View style={caption}>
          <Text style={styles.kicker} numberOfLines={1}>{labels.kicker}</Text>
          <DisplayTitle width={TIMELINE_WIDTH} max={62} style={styles.title}>{title}</DisplayTitle>
        </Animated.View>
      </Animated.View>
      <Animated.View style={[styles.timeline, bar]} pointerEvents="box-none">
        <FocusTarget focusKey={TRAILER_TIMELINE_KEY} onPress={onPressTimeline} accessibilityLabel={labels.timeline}>
          {(focused) => <OsdTimeline {...timeline} position={scrubTarget ?? timeline.position} focused={focused || scrubbing} />}
        </FocusTarget>
      </Animated.View>
      <FocusGroup focusKey="trailer:bar-bridge" style={styles.bridge} pointerEvents="none" />
      {shown ? (
        <Animated.View style={[styles.row, buttons]} pointerEvents="box-none">
          <Row {...row} labels={labels} inert={scrubbing || row.covered} />
        </Animated.View>
      ) : null}
    </View>
  );
});

const Row = memo(function Row({ tools, labels, paused, inert, onPlayPause, onOpenSubtitles, onOpenQuality, onLeave }: {
  labels: TrailerChromeLabels;
  inert: boolean;
} & Pick<TrailerChromeProps, "tools" | "paused" | "onPlayPause" | "onOpenSubtitles" | "onOpenQuality" | "onLeave">) {
  return (
    <>
      <PlayerButton icon={paused ? "play" : "pause"} label={paused ? labels.play : labels.pause} focusKey={TRAILER_PLAYPAUSE_KEY} onPress={onPlayPause} inert={inert} />
      {tools.subtitles ? (
        <PlayerButton icon="subtitles" label={labels.subtitles} text={labels.subtitles} focusKey={TRAILER_SUBTITLES_KEY} onPress={onOpenSubtitles} inert={inert} />
      ) : null}
      {tools.quality ? (
        <PlayerButton icon="gauge" label={labels.quality} text={labels.quality} focusKey={TRAILER_QUALITY_KEY} onPress={onOpenQuality} inert={inert} />
      ) : null}
      <View style={styles.grow} pointerEvents="none" />
      <PlayerButton label={labels.leave} text={labels.leave} focusKey={TRAILER_CLOSE_KEY} onPress={onLeave} inert={inert} />
    </>
  );
});

const styles = StyleSheet.create({
  shade: { position: "absolute", left: 0, top: STAGE_SIZE.height - BOTTOM_SHADE.height, width: STAGE_SIZE.width, height: BOTTOM_SHADE.height },
  caption: { position: "absolute", left: PLAYER_EDGE, bottom: STAGE_SIZE.height - TRAILER_TITLE_BOTTOM },
  kicker: { ...fonts.text[500], fontSize: 28, lineHeight: 40, color: PLAYER.ink3 },
  // Un point plus haut que ne le poserait iOS (cf. `OsdTitle`).
  title: { marginTop: 3, marginBottom: 1 },
  timeline: { position: "absolute", left: PLAYER_EDGE, top: TRAILER_TIMELINE_TOP, width: TIMELINE_WIDTH },
  // Entre la barre et ses boutons : ne chevauche aucune cible.
  bridge: { position: "absolute", left: PLAYER_EDGE, width: TIMELINE_WIDTH, top: TRAILER_TIMELINE_TOP + BAR_ROW + 4, height: 12 },
  row: {
    position: "absolute", left: PLAYER_EDGE, top: CONTROLS_TOP, width: TIMELINE_WIDTH, height: CONTROLS_HEIGHT,
    flexDirection: "row", alignItems: "center", gap: CONTROLS_GAP,
  },
  grow: { flex: 1 },
});
