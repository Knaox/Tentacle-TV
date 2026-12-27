import { memo, useEffect } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Image } from "expo-image";
import Animated, { cancelAnimation, useAnimatedStyle, useSharedValue, withDelay, withSequence, withTiming } from "react-native-reanimated";
import type { WtReactionBurst } from "@tentacle-tv/core/generated/WtReactionBurst";
import { Txt } from "@/kit";
import { springTo, timeTo, useCalm } from "@/kit/motion";
import { useRoomChat } from "../session/roomStore";

/** Après la dernière réaction d'une rafale : tenue, puis fondu, avant que le moteur ne la retire. */
const HOLD_MS = 1_600;
const FADE_MS = 600;
const RISE = 60;
const LANE = 66;

/**
 * LES RÉACTIONS du groupe, en bas à droite. Le moteur regroupe celles d'un même membre en UNE bulle comptée (« 🔥 ×10 »), dans sa
 * voie : une rafale pulse, elle n'empile pas. Rien n'est monté quand personne ne réagit ; le doigt passe au travers.
 */
export const ReactionBubbles = memo(function ReactionBubbles({ bottom, right = 16 }: { bottom: number; right?: number }) {
  const bursts = useRoomChat()?.bursts ?? [];
  if (bursts.length === 0) return null;
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      {bursts.map((burst) => <Bubble key={burst.id} burst={burst} bottom={bottom} right={right + burst.lane * LANE} />)}
    </View>
  );
});

const Bubble = memo(function Bubble({ burst, bottom, right }: { burst: WtReactionBurst; bottom: number; right: number }) {
  const calm = useCalm();
  const rise = useSharedValue(0);
  const pulse = useSharedValue(1);
  const light = useSharedValue(1);
  useEffect(() => { rise.value = springTo(1, "card", { precision: 0.01 }); }, [rise]);
  // Une réaction de plus : elle pulse, et son départ se remet à zéro.
  useEffect(() => {
    if (!calm) pulse.value = withSequence(withTiming(1.24, { duration: 90 }), withTiming(1, { duration: 220 }));
    cancelAnimation(light);
    light.value = 1;
    light.value = withDelay(HOLD_MS, timeTo(0, FADE_MS));
  }, [burst.lastKey, calm, pulse, light]);
  const style = useAnimatedStyle(() => ({
    opacity: Math.min(1, rise.value) * light.value,
    transform: [{ translateY: calm ? 0 : -rise.value * RISE }, { scale: pulse.value }],
  }));
  return (
    <Animated.View style={[st.bubble, { bottom, right }, style]}>
      {burst.gif ? <Image source={{ uri: burst.gif.url }} style={st.gif} contentFit="cover" accessible={false} /> : <Text allowFontScaling={false} style={st.emoji}>{burst.emoji}</Text>}
      <View style={st.plate}><Txt kind="tag" color="#ffffff" num lines={1}>{burst.count > 1 ? `${burst.username} ×${burst.count}` : burst.username}</Txt></View>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  bubble: { position: "absolute", alignItems: "center" },
  emoji: { fontSize: 40, lineHeight: 50 },
  gif: { width: 124, height: 124, borderRadius: 18 },
  plate: { marginTop: 3, maxWidth: 120, paddingHorizontal: 8, paddingVertical: 2, borderRadius: 10, backgroundColor: "rgba(20, 20, 22, 0.72)" },
});
