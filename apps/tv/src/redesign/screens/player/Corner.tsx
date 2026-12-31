import { memo, useRef, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { ACTIONS_GAP, CORNER } from "./playerLayout";
import { useCornerArrival } from "./playerMotion";
import { PLAYER } from "./surfaces";
import { READABLE } from "../../text/readable";

/**
 * LE coin, en bas à droite : tout ce que le lecteur propose y tient — sauter
 * un passage, l'épisode suivant, « Vous regardez encore ? », un serveur qui ne
 * répond plus. `lift` : ce qu'il monte au-dessus de ses 96 points (l'habillage
 * est là, ou une autre proposition tient déjà la place), en `transform`,
 * jamais en position : le focus qu'il porte n'en sait rien.
 */
export const Corner = memo(function Corner({ lift = 0, children }: { lift?: number; children: ReactNode }) {
  // Redescendu, il part de la hauteur qu'il quitte.
  const last = useRef(lift);
  if (lift > 0) last.current = lift;
  const height = last.current;
  const raised = useFocusProgress(lift > 0, 200);
  const rise = useAnimatedStyle(() => ({ transform: [{ translateY: -height * raised.value }] }), [height]);
  const arrival = useCornerArrival();
  return (
    <Animated.View style={[styles.corner, rise]} pointerEvents="box-none">
      <Animated.View style={arrival} pointerEvents="box-none">{children}</Animated.View>
    </Animated.View>
  );
});

const PAD = 36;
export const CORNER_BOX_INNER = 800 - 2 * PAD;

/** L'encart du coin : un aplat de graphite, 800 points de large. */
export const CornerBox = memo(function CornerBox({ lift, children }: { lift?: number; children: ReactNode }) {
  return (
    <Corner lift={lift}>
      <View style={styles.box} pointerEvents="box-none">{children}</View>
    </Corner>
  );
});

/** Ce que dit un encart : un titre en condensé, ce qui se passe, une précision. */
export const CornerWords = memo(function CornerWords({ title, body, status }: { title: string; body: string; status?: string }) {
  return (
    <View {...READABLE} accessibilityLiveRegion="polite">
      <DisplayTitle max={62} lines={2} width={CORNER_BOX_INNER} style={status ? styles.title : undefined}>{title}</DisplayTitle>
      <Text style={styles.body} numberOfLines={4}>{body}</Text>
      {status ? <Text style={styles.status} numberOfLines={1}>{status}</Text> : null}
    </View>
  );
});

/** Les gestes d'un encart. */
export const CORNER_ACTIONS = { flexDirection: "row", gap: ACTIONS_GAP } as const;

const styles = StyleSheet.create({
  corner: { position: "absolute", ...CORNER },
  box: { width: CORNER_BOX_INNER + 2 * PAD, padding: PAD, borderRadius: 40, borderCurve: "circular", backgroundColor: PLAYER.bg1 },
  // Avec une ligne de plus dessous, l'arrondi des hauteurs le posait un point trop bas.
  title: { marginTop: -1, marginBottom: 1 },
  body: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 12, color: PLAYER.ink2 },
  status: { ...fonts.text[500], fontSize: 25, lineHeight: 35, marginTop: 8, color: PLAYER.ink3 },
});
