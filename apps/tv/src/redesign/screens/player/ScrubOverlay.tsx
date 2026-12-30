import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { KeyHint } from "../../controls/KeyHint";
import { Icon } from "../../icons/Icon";
import { Presented } from "../../motion/Presented";
import { FOCUS_WHITE } from "../../skin/skin";
import { fonts, text } from "../../theme/tokens";
import { formatClock, formatDelta, fractionOf } from "./formatClock";
import { FrameView } from "./FrameView";
import { OsdTimeline } from "./OsdTimeline";
import { CONTROLS_HEIGHT, CONTROLS_TOP, PLAYER_EDGE, TIMELINE_TOP, TIMELINE_WIDTH, TITLE_BOTTOM } from "./playerLayout";
import { splitHint } from "./playerLabels";
import type { PlayerTimeline, ScrubModel } from "./playerTypes";
import { ScrubCountdown } from "./ScrubCountdown";
import { BOTTOM_SHADE, FLOATING, PLAYER } from "./surfaces";

/**
 * Avancer, reculer : la vidéo reste là, figée où l'on était. La barre, à sa
 * place de l'habillage, garde la position réelle ; son rond va où l'on vise.
 * Au-dessus de lui, et qui le SUIT : la vignette de l'image visée (trickplay),
 * cernée de blanc, le temps visé en condensé et l'écart (« +12:30 »), puis le
 * décompte (`ScrubCountdown`). La vitesse d'un maintien (×2, ×4, ×8) se lit
 * sur la vignette ; sans vignette (serveur sans trickplay), à côté du temps.
 * Tout en bas, à la place des commandes, les deux gestes.
 *
 * Rien n'y est focalisable : les entrées restent au lecteur. La vue paraît et
 * s'efface en fondu (`appear`), la bulle monte de quelques points en
 * paraissant ; elle suit la cible sans délai (un `transform`) — le doigt mène.
 */

const PEEK = { width: 420, height: 236, radius: 18, line: 4 };
const TIME_ROW = 62;
const COUNTDOWN_ROW = 52;
/** Ce que la bulle monte en paraissant. */
const RISE = 16;

/** Le bord gauche de la bulle : centrée sur la cible, gardée entre les marges. */
export function bubbleLeft(aim: number): number {
  const center = PLAYER_EDGE + aim * TIMELINE_WIDTH;
  return Math.min(STAGE_SIZE.width - PLAYER_EDGE - PEEK.width, Math.max(PLAYER_EDGE, center - PEEK.width / 2));
}

function SpeedChip({ speed }: { speed: NonNullable<ScrubModel["speed"]> }) {
  return (
    <View style={styles.speed}>
      <View style={speed.backward ? styles.mirror : null}>
        <Icon name="fastForward" size={24} color={PLAYER.ink} filled />
      </View>
      <Text style={styles.speedText}>{`×${speed.factor}`}</Text>
    </View>
  );
}

export const ScrubOverlay = memo(function ScrubOverlay({
  scrub,
  timeline,
  confirmLabel,
  cancelLabel,
  appear,
}: {
  scrub: ScrubModel;
  timeline: PlayerTimeline;
  confirmLabel: string;
  cancelLabel: string;
  /** 0 → 1 : l'entrée de la vue, puis sa sortie (`Presented`). */
  appear?: SharedValue<number>;
}) {
  const delta = scrub.target - timeline.position;
  const fade = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  const rise = useAnimatedStyle(() => ({ transform: [{ translateY: RISE * (1 - (appear ? appear.value : 1)) }] }));
  const left = bubbleLeft(fractionOf(scrub.target, timeline.duration));
  return (
    <Animated.View style={[StyleSheet.absoluteFill, fade]} pointerEvents="none">
      <SoftGradient width={STAGE_SIZE.width} height={BOTTOM_SHADE.height} colors={BOTTOM_SHADE.colors} locations={BOTTOM_SHADE.locations} style={styles.shade} />
      <View style={[styles.bubble, { transform: [{ translateX: left }] }]}>
        <Animated.View style={[styles.stack, rise]}>
          {scrub.frame ? (
            <View style={styles.peek}>
              <FrameView frame={scrub.frame} width={PEEK.width} height={PEEK.height} />
              {scrub.speed ? <View style={styles.speedBox}><SpeedChip speed={scrub.speed} /></View> : null}
            </View>
          ) : null}
          <View style={styles.timeRow}>
            <Text style={[text.d2, styles.target]}>{formatClock(scrub.target)}</Text>
            {Math.abs(delta) >= 1 ? <Text style={styles.delta}>{formatDelta(delta)}</Text> : null}
            {scrub.speed && !scrub.frame ? <SpeedChip speed={scrub.speed} /> : null}
          </View>
          {/* Sa place est gardée : il paraît et s'en va sans rien déplacer. */}
          <View style={styles.countdown}>
            <Presented value={scrub.countdown} motion="reveal">
              {(countdown, shown) => <ScrubCountdown model={countdown} appear={shown} />}
            </Presented>
          </View>
        </Animated.View>
      </View>
      <View style={styles.timeline}>
        <OsdTimeline
          position={timeline.position}
          duration={timeline.duration}
          buffered={timeline.buffered}
          ghost={scrub.target}
          segments={timeline.segments}
        />
      </View>
      <View style={styles.hints}>
        <KeyHint hints={[splitHint(confirmLabel), splitHint(cancelLabel)]} />
      </View>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  shade: { top: STAGE_SIZE.height - BOTTOM_SHADE.height },
  bubble: { position: "absolute", left: 0, bottom: STAGE_SIZE.height - TITLE_BOTTOM - 4, width: PEEK.width },
  stack: { alignItems: "center" },
  // Le cerne blanc tient AUTOUR de l'image : sa largeur ne lui prend rien.
  peek: {
    width: PEEK.width + 2 * PEEK.line,
    height: PEEK.height + 2 * PEEK.line,
    borderRadius: PEEK.radius + PEEK.line,
    borderWidth: PEEK.line,
    borderColor: FOCUS_WHITE,
    overflow: "hidden",
    marginBottom: 14,
  },
  speedBox: { position: "absolute", top: 12, left: 12 },
  speed: { flexDirection: "row", alignItems: "center", gap: 8, height: 44, borderRadius: 22, paddingHorizontal: 16, backgroundColor: FLOATING },
  mirror: { transform: [{ scaleX: -1 }] },
  speedText: { ...fonts.text[700], fontSize: 24, color: PLAYER.ink, fontVariant: ["tabular-nums"] },
  timeRow: { height: TIME_ROW, flexDirection: "row", alignItems: "center", gap: 16 },
  target: { fontVariant: ["tabular-nums"] },
  delta: { ...fonts.text[600], fontSize: 28, color: PLAYER.ink2, fontVariant: ["tabular-nums"] },
  // Plus large que la vignette : une phrase longue ne se coupe pas.
  countdown: { height: COUNTDOWN_ROW, width: PEEK.width + 180, alignItems: "center" },
  timeline: { position: "absolute", left: PLAYER_EDGE, top: TIMELINE_TOP },
  hints: { position: "absolute", left: PLAYER_EDGE, top: CONTROLS_TOP, height: CONTROLS_HEIGHT, justifyContent: "center" },
});
