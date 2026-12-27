import { memo, useMemo, useState } from "react";
import { StyleSheet, View, type AccessibilityActionEvent } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useClockTexts } from "@tentacle-tv/api-client";
import { Txt } from "@/kit";
import { NoPull } from "@/kit/navigation";

interface TrailerScrubProps {
  /** De 0 à 1. */
  progress: SharedValue<number>;
  /** En secondes ; 0 : pas encore connue. */
  length: number;
  onSeek: (seconds: number) => void;
}

const STEP_S = 10;

/** La barre d'une bande-annonce : elle avance seule, se tire au doigt, et ne redessine rien en avançant. */
export const TrailerScrub = memo(function TrailerScrub({ progress, length, onSeek }: TrailerScrubProps) {
  const { t } = useTranslation("common");
  const width = useSharedValue(1);
  const held = useSharedValue(-1);
  const [end] = useClockTexts(useMemo(() => (length > 0 ? [Math.round(length)] : []), [length]));
  const [room, setRoom] = useState(0);
  const pan = useMemo(() => Gesture.Pan().enabled(length > 0).minDistance(0)
    .onBegin((event) => { held.value = Math.min(1, Math.max(0, event.x / width.value)); })
    .onUpdate((event) => { held.value = Math.min(1, Math.max(0, event.x / width.value)); })
    .onEnd(() => { progress.value = held.value; runOnJS(onSeek)(held.value * length); })
    .onFinalize(() => { held.value = -1; }), [length, onSeek, held, progress, width]);
  const track = useAnimatedStyle(() => ({ transform: [{ scaleY: held.value >= 0 ? 1.8 : 1 }] }));
  const nudge = (event: AccessibilityActionEvent) => {
    const to = progress.value * length + (event.nativeEvent.actionName === "increment" ? STEP_S : -STEP_S);
    onSeek(Math.min(length, Math.max(0, to)));
  };
  return (
    <NoPull>
      <GestureDetector gesture={pan}>
        <View
          accessible accessibilityRole="adjustable" accessibilityLabel={t("trailerTimeline")} accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
          style={st.zone} onLayout={(event) => { width.value = event.nativeEvent.layout.width; setRoom(event.nativeEvent.layout.width); }}
        >
          <Animated.View style={[st.track, track]}>{room > 0 ? <Fill progress={progress} held={held} width={room} /> : null}</Animated.View>
        </View>
      </GestureDetector>
      {/* Sa ligne est là avant elle : la barre ne remonte pas quand la durée arrive. */}
      <Txt kind="note" tone="ink2" num style={st.end}>{end ?? "\u00a0"}</Txt>
    </NoPull>
  );
});

/** La part jouée. À part, et montée une fois la largeur connue : un style animé né avant elle resterait celui d'une barre pleine. */
const Fill = memo(function Fill({ progress, held, width }: { progress: SharedValue<number>; held: SharedValue<number>; width: number }) {
  const fill = useAnimatedStyle(() => ({ transform: [{ translateX: ((held.value >= 0 ? held.value : progress.value) - 1) * width }] }), [width]);
  return <Animated.View style={[st.fill, fill]} />;
});

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];
const st = StyleSheet.create({
  zone: { height: 44, justifyContent: "center" },
  track: { height: 5, borderRadius: 3, overflow: "hidden", backgroundColor: "rgba(255, 255, 255, 0.28)" },
  fill: { ...StyleSheet.absoluteFillObject, borderRadius: 3, backgroundColor: "#ffffff" },
  end: { alignSelf: "flex-end", marginTop: -10 },
});
