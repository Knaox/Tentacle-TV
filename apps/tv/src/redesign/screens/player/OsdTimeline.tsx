import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { BrandGradient } from "../../brand/BrandGradient";
import { FOCUS_WHITE } from "../../skin/skin";
import { fonts, white } from "../../theme/tokens";
import { formatClock, formatRemaining, fractionOf } from "./formatClock";
import { BAR_ROW, CLOCK_ROW, TIMELINE_WIDTH } from "./playerLayout";
import type { TimelineSegment } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * La barre du lecteur : fine, d'un bord à l'autre. Trois teintes, une par
 * sens : le dégradé violet → rose pour ce qui est LU (le rose arrive toujours
 * à la tête de lecture), un voile pour ce qui est chargé, un autre pour le
 * reste ; le rond blanc est la position. Focalisée, elle s'épaissit et son
 * rond grandit.
 *
 * `segments` : les passages connus (intro, résumé, générique) la coupent à
 * leurs bords, comme des chapitres — une forme, pas une couleur.
 *
 * Pendant l'avance, elle montre OÙ L'ON VISE : on lui donne la cible pour
 * position (`ScrubOverlay`).
 */

const BAR = { rest: 8, focused: 12 } as const;
const KNOB = { rest: 22, focused: 36 } as const;
/** La coupure entre deux morceaux de barre. */
const CUT = { width: 4, height: 8 } as const;
/** Un bord à moins de 0,5 % d'une extrémité ne coupe rien (passage qui ouvre ou clôt le média). */
const EDGE = 0.005;
/** Deux bords à moins de 1 % l'un de l'autre font UNE coupure (résumé suivi de l'intro). */
const APART = 0.01;

/** Les coupures de la barre, en fractions de la durée, dans l'ordre. */
export function timelineCuts(segments: readonly TimelineSegment[] | undefined, duration: number): number[] {
  if (!segments?.length || !(duration > 0)) return [];
  const edges = segments
    .flatMap((segment) => [segment.start / duration, segment.end / duration])
    .filter((edge) => edge > EDGE && edge < 1 - EDGE)
    .sort((a, b) => a - b);
  const cuts: number[] = [];
  for (const edge of edges) if (!cuts.length || edge - cuts[cuts.length - 1] > APART) cuts.push(edge);
  return cuts;
}

export const OsdTimeline = memo(function OsdTimeline({ position, duration, buffered, segments, focused = false }: {
  position: number;
  duration: number;
  buffered: number;
  segments?: readonly TimelineSegment[];
  focused?: boolean;
}) {
  const played = fractionOf(position, duration) * TIMELINE_WIDTH;
  // Le chargé se compte du BORD du rond, jamais dessous : sur un film de 2 h,
  // 30 s d'avance tiennent en 7 points, et le rond les cachait.
  const ahead = fractionOf(buffered, duration) * TIMELINE_WIDTH - played;
  const loaded = ahead > 0 ? Math.min(TIMELINE_WIDTH, played + ahead + KNOB.rest / 2) : 0;
  const height = focused ? BAR.focused : BAR.rest;
  const knob = focused ? KNOB.focused : KNOB.rest;
  return (
    <View style={styles.frame}>
      <View style={[styles.bar, { height, top: (BAR_ROW - height) / 2 }]}>
        <View style={[styles.loaded, { width: loaded, height }]} />
        <View style={[styles.played, { width: played, height }]}>
          <BrandGradient />
        </View>
      </View>
      {timelineCuts(segments, duration).map((cut) => (
        <View key={cut} style={[styles.cut, { transform: [{ translateX: cut * TIMELINE_WIDTH }] }]} />
      ))}
      <View
        style={[styles.knob, {
          width: knob, height: knob, borderRadius: knob / 2, top: (BAR_ROW - knob) / 2,
          transform: [{ translateX: played - knob / 2 }],
        }]}
      />
    </View>
  );
});

/** Les durées sous la barre : l'écoulé à gauche, le restant qui décompte à droite (« −8:56 »). */
export const OsdClocks = memo(function OsdClocks({ position, duration }: { position: number; duration: number }) {
  return (
    <View style={styles.clocks} pointerEvents="none">
      <Text style={styles.clock}>{formatClock(position)}</Text>
      <Text style={[styles.clock, styles.left]}>{formatRemaining(position, duration)}</Text>
    </View>
  );
});

const RADIUS = 4;

const styles = StyleSheet.create({
  frame: { width: TIMELINE_WIDTH, height: BAR_ROW },
  bar: { position: "absolute", left: 0, width: TIMELINE_WIDTH, borderRadius: RADIUS, backgroundColor: white(0.26) },
  loaded: { position: "absolute", left: 0, top: 0, borderRadius: RADIUS, backgroundColor: white(0.24) },
  played: { position: "absolute", left: 0, top: 0, borderRadius: RADIUS, overflow: "hidden" },
  cut: { position: "absolute", left: 0, top: (BAR_ROW - CUT.height) / 2, width: CUT.width, height: CUT.height, backgroundColor: "#101012" },
  knob: { position: "absolute", left: 0, backgroundColor: FOCUS_WHITE },
  clocks: { width: TIMELINE_WIDTH, height: CLOCK_ROW, flexDirection: "row", alignItems: "center", justifyContent: "space-between" },
  clock: { ...fonts.text[500], fontSize: 25, lineHeight: CLOCK_ROW, color: PLAYER.ink3, fontVariant: ["tabular-nums"] },
  left: { textAlign: "right" },
});
