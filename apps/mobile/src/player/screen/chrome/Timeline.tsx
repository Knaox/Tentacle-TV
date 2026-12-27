import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View, type AccessibilityActionEvent, type LayoutChangeEvent } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { Txt } from "@/kit";
import { fadeTo, springTo } from "@/kit/motion";
import { NoPull } from "@/kit/navigation";
import { haptic } from "@/utils/haptics";
import type { FilmClock } from "../../session/clock";
import { chapterAt, clockText, shareOf } from "../filmTime";
import { useFilmDuration, useFilmSecond } from "../useFilmTime";
import { PREVIEW_WIDTH, Preview } from "./Preview";
import { useFrame } from "./useFrame";

interface Props {
  clock: FilmClock;
  item: PlaybackWatchItem | null;
  /** Où va le film, tant qu'un saut n'a pas atterri. */
  target: number | null;
  pad: boolean;
  onSeek: (seconds: number) => void;
  /** Un doigt tient la barre. */
  onHold: (held: boolean) => void;
}

const THIN = 4;
const THICK = 12;
/** Le temps que le moteur dise où va le film : jusque-là, la barre reste où le doigt l'a laissée. */
const AIM_MS = 700;
const NONE: PlaybackWatchItem["chapters"] = [];

/**
 * La barre du film : fine, blanche, elle s'épaissit sous le doigt. Le doigt la prend où qu'il se pose et la déplace d'autant ;
 * un appui y va tout droit. Elle suit l'horloge sans que rien ne se redessine.
 */
export const Timeline = memo(function Timeline({ clock, item, target, pad, onSeek, onHold }: Props) {
  const { t } = useTranslation("player");
  const duration = useFilmDuration(clock);
  const second = useFilmSecond(clock);
  const chapters = item?.chapters ?? NONE;
  const { frame, look } = useFrame(item);
  /** L'instant sous le doigt, à la seconde ; `null` : personne ne tient la barre. */
  const [scrub, setScrub] = useState<number | null>(null);
  /** L'instant qu'on vient de demander, tant que le moteur ne l'a pas repris (`target`). */
  const [aim, setAim] = useState<number | null>(null);
  const holding = useRef(false);
  useEffect(() => {
    if (aim === null) return;
    const timer = setTimeout(() => setAim(null), target === null ? AIM_MS : 0);
    return () => clearTimeout(timer);
  }, [aim, target]);

  const width = useSharedValue(1);
  const part = useSharedValue(0);
  const loaded = useSharedValue(0);
  const from = useSharedValue(0);
  const held = useSharedValue(false);
  const thick = useSharedValue(THIN);
  const seen = useSharedValue(0);
  const said = useSharedValue(-1);
  useEffect(() => clock.follow(({ position, buffered, duration: whole }) => {
    loaded.value = shareOf(buffered, whole);
    if (!holding.current) part.value = shareOf(target ?? aim ?? position, whole);
  }), [clock, target, aim, loaded, part]);

  const pick = useCallback((seconds: number) => { setScrub(seconds); look(seconds); }, [look]);
  const grab = useCallback(() => { holding.current = true; haptic("select"); onHold(true); }, [onHold]);
  const seek = useCallback((seconds: number) => { setAim(seconds); onSeek(seconds); }, [onSeek]);
  const drop = useCallback((seconds: number | null) => {
    holding.current = false;
    setScrub(null);
    onHold(false);
    if (seconds !== null) seek(seconds);
  }, [onHold, seek]);

  const pan = useMemo(() => Gesture.Pan()
    .enabled(duration > 0)
    .minDistance(3)
    .onStart(() => {
      held.value = true;
      from.value = part.value;
      said.value = -1;
      thick.value = springTo(THICK, "settle", { precision: 0.1 });
      seen.value = fadeTo(1, 160);
      runOnJS(grab)();
    })
    .onUpdate((event) => {
      part.value = Math.min(1, Math.max(0, from.value + event.translationX / width.value));
      const at = Math.floor(part.value * duration);
      if (at === said.value) return;
      said.value = at;
      runOnJS(pick)(at);
    })
    .onFinalize((_event, success) => {
      if (!held.value) return;
      held.value = false;
      thick.value = springTo(THIN, "settle", { precision: 0.1 });
      seen.value = fadeTo(0, 160);
      runOnJS(drop)(success && said.value >= 0 ? part.value * duration : null);
    }), [duration, held, from, part, said, thick, seen, width, grab, pick, drop]);
  const tap = useMemo(() => Gesture.Tap().enabled(duration > 0).onEnd((event, success) => {
    if (!success) return;
    part.value = Math.min(1, Math.max(0, event.x / width.value));
    runOnJS(seek)(part.value * duration);
  }), [duration, part, width, seek]);

  const track = useAnimatedStyle(() => ({ height: thick.value, borderRadius: thick.value / 2 }));
  const played = useAnimatedStyle(() => ({ transform: [{ scaleX: part.value }] }));
  const ready = useAnimatedStyle(() => ({ transform: [{ scaleX: loaded.value }] }));
  const above = PREVIEW_WIDTH[pad ? "pad" : "phone"];
  const preview = useAnimatedStyle(() => ({
    opacity: seen.value,
    transform: [
      { translateX: Math.min(Math.max(part.value * width.value - above / 2, 0), Math.max(0, width.value - above)) },
      { translateY: (1 - seen.value) * 8 },
      { scale: 0.94 + seen.value * 0.06 },
    ],
  }));
  const measure = useCallback((event: LayoutChangeEvent) => { width.value = Math.max(1, event.nativeEvent.layout.width); }, [width]);

  const shown = scrub ?? target ?? aim ?? second;
  const nudge = useCallback((event: AccessibilityActionEvent) => {
    onSeek(Math.max(0, shown + (event.nativeEvent.actionName === "increment" ? 30 : -10)));
  }, [shown, onSeek]);
  return (
    <NoPull>
      <View pointerEvents="none" style={st.times}>
        <Txt kind="chip" num color="#ffffff">{clockText(shown)}</Txt>
        <Txt kind="chip" num color="rgba(255, 255, 255, 0.75)">{duration > 0 ? `−${clockText(duration - shown)}` : ""}</Txt>
      </View>
      <GestureDetector gesture={Gesture.Race(pan, tap)}>
        <View
          collapsable={false} onLayout={measure} style={st.bar}
          accessible accessibilityRole="adjustable" accessibilityLabel={t("seekbar")}
          accessibilityValue={{ text: `${clockText(shown)} / ${clockText(duration)}` }}
          accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
        >
          <Animated.View style={[st.track, track]}>
            <Animated.View style={[st.fill, st.loaded, ready]} />
            <Animated.View style={[st.fill, st.played, played]} />
            {duration > 0 ? chapters.slice(1).map((chapter) => (
              <View key={chapter.rank} style={[st.notch, { left: `${shareOf(chapter.atSeconds, duration) * 100}%` }]} />
            )) : null}
          </Animated.View>
        </View>
      </GestureDetector>
      <Animated.View pointerEvents="none" style={[st.preview, preview]}>
        {scrub !== null ? <Preview frame={frame} seconds={scrub} chapter={chapterAt(chapters, scrub)} width={above} /> : null}
      </Animated.View>
    </NoPull>
  );
});

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];

const st = StyleSheet.create({
  times: { flexDirection: "row", justifyContent: "space-between", height: 20 },
  bar: { height: 44, justifyContent: "center" },
  track: { width: "100%", backgroundColor: "rgba(255, 255, 255, 0.26)", overflow: "hidden" },
  fill: { ...StyleSheet.absoluteFillObject, transformOrigin: "0% 50%" },
  loaded: { backgroundColor: "rgba(255, 255, 255, 0.24)" },
  played: { backgroundColor: "#ffffff" },
  notch: { position: "absolute", top: 0, bottom: 0, width: 2, backgroundColor: "rgba(0, 0, 0, 0.6)" },
  preview: { position: "absolute", left: 0, bottom: 42 },
});
