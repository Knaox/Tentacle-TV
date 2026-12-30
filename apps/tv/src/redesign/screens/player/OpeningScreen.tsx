import { memo, useLayoutEffect, type ReactNode } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withSpring, type SharedValue } from "react-native-reanimated";
import { useCalm } from "../../motion/calm";
import { Presented } from "../../motion/Presented";
import { MOTION_ENABLED, springOf } from "../../motion/motion";
import { RENDER } from "../../render/renderProfile";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { ACTIONS_GAP, PLAYER_EDGE } from "./playerLayout";
import { RingSpinner } from "./RingSpinner";
import { PLAYER, shade } from "./surfaces";

/**
 * L'écran d'une vidéo qui s'ouvre — un film, une bande-annonce — : l'image de
 * l'œuvre sous un voile ; en bas à gauche, son titre en très grand, ce qui se
 * passe (`OpeningWait`, un échec), et les gestes. Il ne se tait que quand la
 * première image est là. Aucune décision ici : ni phase, ni clé de focus.
 */

const TITLE_WIDTH = 1200;
/** L'image part un peu plus près, et recule à sa place en 1,1 seconde (Apple TV). */
const NEAR = 1.07;
const SETTLE = springOf({ response: 1.05, dampingFraction: 0.94 });

const Art = memo(function Art({ uri }: { uri?: string }) {
  const still = useCalm() || !MOTION_ENABLED || !RENDER.travel;
  const scale = useSharedValue(still ? 1 : NEAR);
  useLayoutEffect(() => {
    if (!still) scale.value = withSpring(1, SETTLE);
  }, [still, scale]);
  const settle = useAnimatedStyle(() => ({ transform: [{ scale: scale.value }] }));
  return (
    <View style={[StyleSheet.absoluteFill, styles.art]} pointerEvents="none">
      {uri ? (
        <Animated.View style={[StyleSheet.absoluteFill, settle]}>
          <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
        </Animated.View>
      ) : null}
      <View style={[StyleSheet.absoluteFill, styles.veil]} />
    </View>
  );
});

export const OpeningScreen = memo(function OpeningScreen({ backdropUri, kicker, title, actions, children }: {
  backdropUri?: string;
  /** Au-dessus du titre : l'épisode, « Bande-annonce ». */
  kicker?: string;
  title: string;
  /** Les boutons. */
  actions: ReactNode;
  /** Ce qui se passe. */
  children: ReactNode;
}) {
  return (
    <View style={styles.root}>
      <Art uri={backdropUri} />
      <View style={styles.block} pointerEvents="box-none">
        {kicker ? <Text style={styles.kicker} numberOfLines={1}>{kicker}</Text> : null}
        <DisplayTitle width={TITLE_WIDTH}>{title}</DisplayTitle>
        <View style={styles.status}>{children}</View>
        <View style={styles.actions} pointerEvents="box-none">{actions}</View>
      </View>
    </View>
  );
});

/** La ligne d'une ouverture qui se fait attendre : jamais focalisable. */
function Hint({ text, appear }: { text: string; appear: SharedValue<number> }) {
  const fade = useAnimatedStyle(() => ({ opacity: appear.value }));
  return <Animated.Text style={[OPENING_TEXT.say, fade]} numberOfLines={1}>{text}</Animated.Text>;
}

/** L'attente : l'anneau, ce qui se fait, ou pourquoi c'est long (`hint`, en fondu). */
export function OpeningWait({ text, hint }: { text: string; hint?: string | null }) {
  return (
    <View style={OPENING_TEXT.line}>
      <RingSpinner />
      {hint ? null : <Text style={OPENING_TEXT.say} numberOfLines={1}>{text}</Text>}
      <Presented value={hint ?? null} motion="reveal">{(value, appear) => <Hint text={value} appear={appear} />}</Presented>
    </View>
  );
}

export const OPENING_TEXT = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 26 },
  say: { ...fonts.text[500], fontSize: 30, lineHeight: 42, color: PLAYER.ink2 },
});

const styles = StyleSheet.create({
  root: { ...StyleSheet.absoluteFillObject, backgroundColor: "#000" },
  art: { overflow: "hidden" },
  veil: { backgroundColor: shade(0.72) },
  block: { position: "absolute", left: PLAYER_EDGE, bottom: 96, width: TITLE_WIDTH },
  kicker: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginBottom: 14, color: PLAYER.ink2 },
  status: { marginTop: 44 },
  actions: { flexDirection: "row", gap: ACTIONS_GAP, marginTop: 50 },
});
