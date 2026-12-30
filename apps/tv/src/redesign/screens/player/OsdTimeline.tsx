import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { BrandGradient } from "../../brand/BrandGradient";
import { useMotion } from "../../motion/useMotion";
import { colors, fonts, white } from "../../theme/tokens";
import { formatClock, formatRemaining, fractionOf } from "./formatClock";
import { BAR_ROW, CLOCK_ROW, TIMELINE_ROW, TIMELINE_WIDTH } from "./playerLayout";
import type { TimelineSegment } from "./playerTypes";

export { TIMELINE_ROW, TIMELINE_WIDTH } from "./playerLayout";

/**
 * La barre du lecteur : fine, d'un bord à l'autre, le temps écoulé et le temps
 * restant dessous (« −12:34 »). Trois teintes, une par sens : le dégradé
 * violet → rose pour ce qui est LU (le rose arrive toujours à la tête de
 * lecture), un blanc voilé pour ce qui est chargé, un voile pour le reste ; le
 * rond blanc est la position.
 *
 * `focused` : elle tient le focus (la bande-annonce) — elle s'épaissit et son
 * rond grandit, en `transform`. Dans le grand lecteur elle est passive : le
 * déplacement se pilote aux flèches et au pavé.
 *
 * `ghost` : où l'on vise pendant un déplacement. Le rond blanc y va, grand ;
 * un trait blanc relie la position réelle, où le dégradé s'arrête toujours.
 * Le restant est alors celui de la cible.
 *
 * `segments` : les passages connus (intro, résumé, générique) COUPENT la barre
 * à leurs bords, comme des chapitres — une forme, pas une couleur.
 */

/** La barre épaissie ; au repos, ramenée à 8 points par l'échelle. */
const BAR = 12;
const BAR_REST = 8 / BAR;
/** Le rond de la position, au focus ; au repos, 22 points. */
const KNOB = 36;
const KNOB_REST = 22 / KNOB;
/** La coupure entre deux morceaux de barre. */
const CUT = 4;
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

/** Un morceau de barre, entre deux coupures : son fond, et ce qui en est en mémoire, lu, visé. */
function Piece({ from, to, loaded, played, span }: {
  from: number;
  to: number;
  loaded: number;
  played: number;
  span: [number, number] | null;
}) {
  const left = from * TIMELINE_WIDTH + (from > 0 ? CUT / 2 : 0);
  const width = to * TIMELINE_WIDTH - (to < 1 ? CUT / 2 : 0) - left;
  const extent = (fraction: number) => Math.min(width, Math.max(0, fraction * TIMELINE_WIDTH - left));
  const spanStart = span ? extent(span[0]) : 0;
  const spanEnd = span ? extent(span[1]) : 0;
  return (
    <View style={[styles.piece, { left, width }]}>
      <View style={[styles.fill, styles.buffer, { width: extent(loaded) }]} />
      <View style={[styles.fill, styles.played, { width: extent(played) }]}>
        {/* Le dégradé court sur tout le LU (et non sur toute la barre, qui
            restait violette sur la première moitié d'un film) : chaque morceau
            n'en montre que sa part. */}
        <BrandGradient style={{ left: -left, width: Math.max(1, played * TIMELINE_WIDTH), right: undefined }} />
      </View>
      {spanEnd > spanStart ? <View style={[styles.fill, styles.span, { left: spanStart, width: spanEnd - spanStart }]} /> : null}
    </View>
  );
}

export const OsdTimeline = memo(function OsdTimeline({
  position,
  duration,
  buffered,
  ghost,
  segments,
  focused = false,
}: {
  position: number;
  duration: number;
  buffered: number;
  ghost?: number | null;
  segments?: readonly TimelineSegment[];
  focused?: boolean;
}) {
  const played = fractionOf(position, duration);
  // Le chargé se compte du BORD du rond, jamais dessous : sur un film de 2 h,
  // 30 s d'avance tiennent en 7 points, et le rond les cachait.
  const ahead = fractionOf(buffered, duration) - played;
  const loaded = ahead > 0 ? Math.min(1, played + ahead + (KNOB * KNOB_REST) / 2 / TIMELINE_WIDTH) : played;
  const aim = ghost != null ? fractionOf(ghost, duration) : null;
  // L'écart visé, entre la position réelle et la cible.
  const span: [number, number] | null = aim !== null ? [Math.min(played, aim), Math.max(played, aim)] : null;
  const bounds = [0, ...timelineCuts(segments, duration), 1];
  const grown = useMotion(focused || aim !== null, "focus");
  const bar = useAnimatedStyle(() => ({ transform: [{ scaleY: BAR_REST + (1 - BAR_REST) * grown.value }] }));
  const knob = useAnimatedStyle(() => ({ transform: [{ scale: KNOB_REST + (1 - KNOB_REST) * grown.value }] }));
  return (
    <View style={styles.frame}>
      <Animated.View style={[styles.bar, bar]}>
        {bounds.slice(1).map((to, index) => (
          <Piece key={index} from={bounds[index]} to={to} loaded={loaded} played={played} span={span} />
        ))}
      </Animated.View>
      <View style={[styles.head, { transform: [{ translateX: (aim ?? played) * TIMELINE_WIDTH }] }]}>
        <Animated.View style={[styles.knob, knob]} />
      </View>
      <View style={styles.times}>
        <Text style={styles.time}>{formatClock(position)}</Text>
        {/* Le restant, qui décompte ; en défilement, celui de la cible visée. */}
        <Text style={styles.time}>{formatRemaining(ghost ?? position, duration)}</Text>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  frame: { width: TIMELINE_WIDTH, height: TIMELINE_ROW },
  bar: { position: "absolute", left: 0, top: (BAR_ROW - BAR) / 2, width: TIMELINE_WIDTH, height: BAR },
  piece: { position: "absolute", top: 0, height: BAR, borderRadius: BAR / 2, backgroundColor: white(0.26) },
  fill: { position: "absolute", left: 0, top: 0, height: BAR, borderRadius: BAR / 2 },
  // Ce qui est déjà chargé, où la recherche est instantanée.
  buffer: { backgroundColor: white(0.32) },
  played: { overflow: "hidden" },
  // L'écart visé d'un défilement, au-dessus du chargé.
  span: { backgroundColor: white(0.85) },
  // Un point sans largeur, que l'échelle du rond ne déplace pas.
  head: { position: "absolute", left: -KNOB / 2, top: (BAR_ROW - KNOB) / 2, width: KNOB, height: KNOB },
  knob: { width: KNOB, height: KNOB, borderRadius: KNOB / 2, backgroundColor: colors.text },
  times: {
    position: "absolute", left: 0, right: 0, top: BAR_ROW, height: CLOCK_ROW,
    flexDirection: "row", alignItems: "center", justifyContent: "space-between",
  },
  time: { ...fonts.medium, fontSize: 25, lineHeight: CLOCK_ROW, color: white(0.72), fontVariant: ["tabular-nums"] },
});
