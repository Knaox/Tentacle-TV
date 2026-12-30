import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { FOCUS_WHITE } from "../../skin/skin";
import { fonts, text } from "../../theme/tokens";
import { formatClock, fractionOf } from "./formatClock";
import { FrameView } from "./FrameView";
import { OsdStill, type OsdStillProps } from "./OsdStill";
import { PLAYER_EDGE, TIMELINE_WIDTH, TITLE_BOTTOM } from "./playerLayout";
import type { ScrubModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Avancer, reculer : l'habillage reste là, la barre va OÙ L'ON VISE — son
 * dégradé, son rond, les durées, l'heure de fin. Au-dessus du rond, et qui le
 * suit : la vignette de l'image visée (trickplay), cernée de blanc, l'heure
 * visée en condensé, et ce qui va se passer — « Lecture dans 5 s · OK : lire
 * ici ». Près d'un bout de la barre, ce qu'elle recouvrirait — le titre,
 * l'heure de fin — s'efface devant elle.
 *
 * Rien n'y est focalisable : les entrées restent au lecteur. La vue paraît et
 * s'efface en fondu (`appear`) ; elle suit la cible sans délai (un
 * `transform`) — le doigt mène.
 */

const PEEK = { width: 420, height: 236, radius: 18, line: 4 };
/** La vignette ne dépasse pas ces parts de la barre : elle reste entière à l'écran. */
const REACH = { from: 0.13, to: 0.87 };
/** Une phrase longue (« Retour à 1:12:34 dans 5 s · OK : lire ici ») déborde de la vignette sans se couper. */
const SAY_WIDTH = PEEK.width + 220;
/** Ce qu'on garde libre de chaque côté de la vignette. */
const ROOM = 24;

/** Le bord gauche de la vignette : centrée sur la cible, gardée entre les deux bouts de la barre. */
export function bubbleLeft(aim: number): number {
  return PLAYER_EDGE + Math.min(REACH.to, Math.max(REACH.from, aim)) * TIMELINE_WIDTH - PEEK.width / 2;
}

export interface ScrubOverlayProps extends Omit<OsdStillProps, "aim" | "clear"> {
  scrub: ScrubModel;
}

export const ScrubOverlay = memo(function ScrubOverlay({ scrub, appear, ...osd }: ScrubOverlayProps) {
  const fade = useAnimatedStyle(() => ({ opacity: appear ? appear.value : 1 }));
  const left = bubbleLeft(fractionOf(scrub.target, osd.timeline.duration));
  const clear = useMemo(() => ({ from: left - PLAYER_EDGE - ROOM, to: left - PLAYER_EDGE + PEEK.width + ROOM }), [left]);
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="none">
      <OsdStill {...osd} aim={scrub.target} clear={clear} appear={appear} />
      <Animated.View style={[styles.peek, { transform: [{ translateX: left }] }, fade]}>
        {scrub.frame ? (
          <View style={styles.frame}>
            <FrameView frame={scrub.frame} width={PEEK.width} height={PEEK.height} />
          </View>
        ) : null}
        <Text style={[text.d2, styles.time]}>{formatClock(scrub.target)}</Text>
        <Text style={styles.say} numberOfLines={1}>{scrub.say}</Text>
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  peek: { position: "absolute", left: 0, bottom: 1079 - TITLE_BOTTOM, width: PEEK.width, alignItems: "center" },
  // Le cerne blanc tient AUTOUR de l'image : sa largeur ne lui prend rien, et ne pousse rien.
  frame: {
    width: PEEK.width + 2 * PEEK.line,
    height: PEEK.height + 2 * PEEK.line,
    margin: -PEEK.line,
    borderRadius: PEEK.radius + PEEK.line, borderCurve: "circular",
    borderWidth: PEEK.line,
    borderColor: FOCUS_WHITE,
    overflow: "hidden",
  },
  time: { marginTop: 15 + (text.d2.marginVertical as number), fontVariant: ["tabular-nums"], color: PLAYER.ink },
  say: { ...fonts.text[500], width: SAY_WIDTH, marginTop: 2, fontSize: 24, lineHeight: 40, color: PLAYER.ink2, textAlign: "center", fontVariant: ["tabular-nums"] },
});
