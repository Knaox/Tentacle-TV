/**
 * Où en est le titre, et comment s'y déplacer : la vague est le curseur. Le doigt glisse n'importe où dessus, l'heure visée
 * se lit pendant le geste, et le saut part quand il se lève. Au repos elle n'avance que d'une barre à la fois, à la position
 * que dit le son ; app derrière, plus rien ne bouge.
 */
import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet, View, type AccessibilityActionEvent } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Txt } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { useAppActive } from "../ambient/useAppActive";
import { clock } from "../clock";
import { music, musicPosition } from "../music";
import { positionNow, useMusicKey, useMusicPosition } from "../useMusic";
import { WaveBars } from "./WaveBars";
import { barsPlayed } from "./waveShape";

/** « Avancer » et « Reculer » du lecteur d'écran. */
const NUDGE_MS = 10_000;

interface TimelineProps {
  bars: number;
  height: number;
  /** Les heures de part et d'autre (le pied d'Octave) ; sinon dessous. */
  inline?: boolean;
  /** Ce que le son ajoute à la vague (`useBreath`) ; absent, elle est immobile. */
  breath?: SharedValue<number>;
}

export const Timeline = memo(function Timeline({ bars, height, inline = false, breath }: TimelineProps) {
  const { t } = useTranslation("music");
  const seed = useMusicKey() ?? "";
  const shown = useAppActive();
  const duration = useMusicPosition(shown, (position) => position.durationMs);
  const second = useMusicPosition(shown, (position) => Math.floor(position.positionMs / 1000));
  const reached = useMusicPosition(shown, (position) => barsPlayed(position.positionMs, position.durationMs, bars));
  /** La part visée par le doigt ; `null` : il n'y est pas. */
  const [aimed, setAimed] = useState<number | null>(null);
  const [width, setWidth] = useState(0);
  const played = useSharedValue(reached);
  const held = useSharedValue(false);
  useEffect(() => { if (!held.value) played.value = reached; }, [reached, played, held]);

  const aim = useCallback((part: number) => setAimed(part), []);
  const leave = useCallback((part: number | null) => {
    const { durationMs } = musicPosition.get();
    if (part !== null && durationMs) music.seek(part * durationMs);
    setAimed(null);
  }, []);
  const gesture = useMemo(() => {
    const partOf = (x: number) => {
      "worklet";
      return Math.min(1, Math.max(0, x / Math.max(1, width)));
    };
    const follow = (x: number) => {
      "worklet";
      const part = partOf(x);
      played.value = Math.round(part * bars);
      return part;
    };
    const pan = Gesture.Pan()
      .enabled(duration !== null)
      .activeOffsetX([-3, 3])
      .failOffsetY([-14, 14])
      .onStart((event) => { held.value = true; runOnJS(aim)(follow(event.x)); })
      .onUpdate((event) => { runOnJS(aim)(follow(event.x)); })
      .onEnd((event, success) => { runOnJS(leave)(success ? follow(event.x) : null); })
      .onFinalize(() => { held.value = false; });
    const tap = Gesture.Tap().enabled(duration !== null).onEnd((event) => { runOnJS(leave)(follow(event.x)); });
    return Gesture.Exclusive(pan, tap);
  }, [bars, width, duration, aim, leave, played, held]);

  const nudge = useCallback((event: AccessibilityActionEvent) => {
    music.seek(Math.max(0, positionNow(musicPosition.get()) + (event.nativeEvent.actionName === "increment" ? NUDGE_MS : -NUDGE_MS)));
  }, []);
  const swell = useAnimatedStyle(() => ({ transform: [{ scaleY: breath ? breath.value : 1 }] }), [breath]);

  const elapsed = clock(aimed !== null && duration !== null ? aimed * duration : second * 1000);
  const total = duration === null ? "" : clock(duration);
  const at = <Txt kind="note" tone={aimed === null ? "ink3" : "key"} num accessible={false}>{elapsed}</Txt>;
  const end = <Txt kind="note" tone="ink3" num accessible={false}>{total}</Txt>;
  const wave = (
    <NoPull style={inline ? st.grow : undefined}>
      <GestureDetector gesture={gesture}>
        <View
          accessible accessibilityRole="adjustable" accessibilityLabel={t("player.seek")}
          accessibilityValue={{ text: total ? t("listening.progress", { elapsed, total }) : elapsed }}
          accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
          onLayout={(event) => setWidth(event.nativeEvent.layout.width)}
          style={[st.touch, { height: Math.max(44, height) }]}
        >
          <Animated.View style={swell}>
            {width > 0 ? <WaveBars seed={seed} bars={bars} width={width} height={height} played={played} /> : null}
          </Animated.View>
        </View>
      </GestureDetector>
    </NoPull>
  );
  if (inline) return <View style={st.inline}>{at}{wave}{end}</View>;
  return <View>{wave}<View style={st.times}>{at}{end}</View></View>;
});

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];

const st = StyleSheet.create({
  grow: { flex: 1 },
  touch: { justifyContent: "center" },
  times: { flexDirection: "row", justifyContent: "space-between", marginTop: 4 },
  inline: { flex: 1, flexDirection: "row", alignItems: "center", gap: 14 },
});
