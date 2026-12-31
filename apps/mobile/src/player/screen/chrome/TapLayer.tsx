import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue, withSequence } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Txt } from "@/kit";
import { fadeTo } from "@/kit/motion";
import { STEP } from "../steps";

/** Deux appuis plus proches que ceci n'en font qu'un, double. */
const DOUBLE_MS = 300;
/** Le double appui fait, chaque appui de plus au même endroit continue. */
const CHAIN_MS = 700;
/** Les deux bords où l'appui double déplace ; au milieu, il ne fait rien de plus. */
const LEFT_EDGE = 0.36;
const RIGHT_EDGE = 0.64;
const MOVE = { left: -STEP.back, right: STEP.forward } as const;
type Side = keyof typeof MOVE;

interface Props {
  width: number;
  onTap: () => void;
  onSeekBy: (delta: number) => void;
}

/**
 * Sous les commandes, toute l'image : un appui les montre ou les cache TOUT DE SUITE, sans attendre de savoir s'il est double ;
 * un deuxième, sur un bord, déplace le film. Le halo dit de combien.
 */
export const TapLayer = memo(function TapLayer({ width, onTap, onSeekBy }: Props) {
  const last = useRef({ at: 0, side: null as Side | null, chained: false });
  const [moved, setMoved] = useState<{ side: Side; seconds: number; beat: number } | null>(null);

  const tapped = useCallback((x: number) => {
    const now = Date.now();
    const { at, side: before, chained } = last.current;
    const share = width > 0 ? x / width : 0.5;
    const side: Side | null = share < LEFT_EDGE ? "left" : share > RIGHT_EDGE ? "right" : null;
    const again = side !== null && side === before && now - at < (chained ? CHAIN_MS : DOUBLE_MS);
    last.current = { at: now, side, chained: again };
    if (!again) return onTap();
    onSeekBy(MOVE[side]);
    setMoved((was) => ({ side, seconds: (chained && was?.side === side ? was.seconds : 0) + Math.abs(MOVE[side]), beat: (was?.beat ?? 0) + 1 }));
  }, [width, onTap, onSeekBy]);
  const tap = useMemo(() => Gesture.Tap().maxDuration(260).onEnd((event, success) => { if (success) runOnJS(tapped)(event.x); }), [tapped]);

  return (
    <>
      <GestureDetector gesture={tap}><View collapsable={false} accessible={false} style={StyleSheet.absoluteFill} /></GestureDetector>
      {moved ? <Halo {...moved} /> : null}
    </>
  );
});

function Halo({ side, seconds, beat }: { side: Side; seconds: number; beat: number }) {
  const { t } = useTranslation("player");
  const opacity = useSharedValue(0);
  useEffect(() => { opacity.value = withSequence(fadeTo(1, 90), fadeTo(1, 220), fadeTo(0, 240)); }, [beat, side, opacity]);
  const style = useAnimatedStyle(() => ({ opacity: opacity.value }));
  return (
    <Animated.View pointerEvents="none" style={[st.halo, side === "left" ? st.left : st.right, style]}>
      <Txt kind="strong" num color="#ffffff">{t(side === "left" ? "seekFlashBack" : "seekFlashForward", { seconds })}</Txt>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  halo: { position: "absolute", top: 0, bottom: 0, width: "38%", alignItems: "center", justifyContent: "center", backgroundColor: "rgba(255, 255, 255, 0.08)" },
  left: { left: 0, borderTopRightRadius: 400, borderBottomRightRadius: 400 },
  right: { right: 0, borderTopLeftRadius: 400, borderBottomLeftRadius: 400 },
});
