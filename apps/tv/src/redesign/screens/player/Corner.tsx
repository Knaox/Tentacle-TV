import { memo, useRef, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { useOverlayArrival } from "../../motion/useOverlayArrival";
import { fonts, text } from "../../theme/tokens";
import { CORNER } from "./playerLayout";
import { PLAYER } from "./surfaces";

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
  return (
    <Animated.View style={[styles.corner, rise]} pointerEvents="box-none">
      {children}
    </Animated.View>
  );
});

/**
 * L'encart du coin : un titre en condensé, ce qui se passe, une précision, et
 * les gestes. Il entre en glissant depuis le bord droit (Apple TV). `lead` :
 * ce qui se voit avant le titre — l'image de l'épisode suivant.
 */
export const CornerBox = memo(function CornerBox({ title, over, body, status, lead, lift, children }: {
  title: string;
  /** La ligne au-dessus du titre (« À suivre · S1 · E4 »). */
  over?: string;
  body?: string;
  status?: string;
  lead?: ReactNode;
  lift?: number;
  /** Les gestes, et ce qui les mesure (la barre d'un décompte). */
  children: ReactNode;
}) {
  const { body: arrival } = useOverlayArrival("x", TV_MOTION.player.panelSlide);
  return (
    <Corner lift={lift}>
      <Animated.View style={[styles.box, arrival]} pointerEvents="box-none">
        <View style={styles.head}>
          {lead}
          <View style={styles.texts} accessible accessibilityLiveRegion="polite">
            {over ? <Text style={styles.over} numberOfLines={1}>{over}</Text> : null}
            <Text style={[text.d2, styles.title]} numberOfLines={2}>{title}</Text>
            {body ? <Text style={styles.body} numberOfLines={3}>{body}</Text> : null}
            {status ? <Text style={styles.status} numberOfLines={1}>{status}</Text> : null}
          </View>
        </View>
        {children}
      </Animated.View>
    </Corner>
  );
});

export const CORNER_BOX_WIDTH = 800;

const styles = StyleSheet.create({
  corner: { position: "absolute", ...CORNER },
  box: { width: CORNER_BOX_WIDTH, padding: 36, borderRadius: 40, gap: 28, backgroundColor: PLAYER.bg1 },
  head: { flexDirection: "row", alignItems: "center", gap: 24 },
  texts: { flex: 1 },
  over: { ...fonts.text[500], fontSize: 28, lineHeight: 40, color: PLAYER.ink3 },
  // Deux lignes possibles : l'interligne de la condensée, sans la marge négative d'une ligne seule.
  title: { lineHeight: 66, marginVertical: 0 },
  body: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 8, color: PLAYER.ink2 },
  status: { ...fonts.text[500], fontSize: 25, lineHeight: 36, marginTop: 6, color: PLAYER.ink3, fontVariant: ["tabular-nums"] },
});
