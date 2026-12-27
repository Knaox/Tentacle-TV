import { forwardRef, memo, useEffect, useImperativeHandle, useMemo } from "react";
import { StyleSheet, View, useWindowDimensions } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { cancelAnimation, runOnJS, useAnimatedStyle, useDerivedValue, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { DarkSkin, Picture, SkinFade, Title, Txt, useSkin } from "@/kit";
import { isCalm, releaseVelocity, springTo, timeTo } from "@/kit/motion";
import { haptic } from "@/utils/haptics";
import { exitOf, stampOf, verdictOf } from "./throwing";
import { useRefineDetails, type RefineCardData, type Verdict } from "./useRefineDeck";

export interface RefineCardHandle {
  /** Un bouton la lance, comme le ferait le doigt. */
  send: (verdict: Verdict) => void;
}

interface RefineCardProps {
  card: RefineCardData;
  /** Sa place dans la pile : 0, dessus. */
  depth: number;
  /** Elle est jugée, et finit de partir. */
  leaving: boolean;
  /** Elle revient d'un verdict annulé : elle rentre par où elle était sortie. */
  from: Verdict | null;
  open: boolean;
  onJudge: (card: RefineCardData, verdict: Verdict) => void;
  onGone: (key: string) => void;
  onTap: () => void;
  /** Deux verdicts seulement, à droite et à gauche : la pile d'un groupe. */
  binary?: boolean;
}

const VERDICTS: readonly Verdict[] = ["like", "dislike", "superlike", "skip"];
const SIDES: readonly Verdict[] = ["like", "dislike"];
const STAMP = { like: "swipe:stampLike", dislike: "swipe:stampNope", superlike: "swipe:stampSuper", skip: "swipe:stampSkip" } as const;

/**
 * Une carte de la pile. Le doigt la prend où elle est, même quand elle revient ; lâchée, elle part avec sa vitesse, ou
 * retrouve sa place. Tout se passe sur le fil d'interface : React n'apprend que le verdict.
 */
export const RefineCard = memo(forwardRef<RefineCardHandle, RefineCardProps>(function RefineCard(
  { card, depth, leaving, from, open, onJudge, onGone, onTap, binary = false }, ref,
) {
  const { t } = useTranslation();
  const { width, height } = useWindowDimensions();
  const start = from && !isCalm() ? exitOf(from, width, height) : { x: 0, y: 0 };
  const x = useSharedValue(start.x);
  const y = useSharedValue(start.y);
  const held = useSharedValue({ x: 0, y: 0, downAt: 0, movedAt: 0 });
  const place = useDerivedValue(() => springTo(depth, "row"), [depth]);
  const top = depth === 0 && !leaving;

  useEffect(() => {
    if (!from) return;
    x.value = springTo(0, "carry", { precision: 0.3 });
    y.value = springTo(0, "carry", { precision: 0.3 });
  // À son montage seulement : la carte rentre une fois.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const judge = useMemo(() => (verdict: Verdict) => { haptic("select"); onJudge(card, verdict); }, [card, onJudge]);
  const gone = useMemo(() => () => onGone(card.key), [card.key, onGone]);

  const pan = useMemo(() => {
    const leave = (verdict: Verdict, vx: number, vy: number) => {
      "worklet";
      const to = exitOf(verdict, width, height);
      const sideways = verdict === "like" || verdict === "dislike";
      runOnJS(judge)(verdict);
      // L'axe qui juge emporte la carte ; l'autre garde la pente du geste.
      x.value = springTo(sideways ? to.x : x.value + vx * 0.2, "card", { velocity: vx, precision: 1, onDone: sideways ? () => { "worklet"; runOnJS(gone)(); } : undefined });
      y.value = springTo(sideways ? y.value + to.y + vy * 0.2 : to.y, "card", { velocity: vy, precision: 1, onDone: sideways ? undefined : () => { "worklet"; runOnJS(gone)(); } });
    };
    return {
      leave,
      gesture: Gesture.Pan()
        .enabled(top && !open)
        .minDistance(6)
        .onBegin(() => {
          // Rattrapée en revenant : elle reste sous le doigt, là où elle est.
          cancelAnimation(x);
          cancelAnimation(y);
          const now = Date.now();
          held.value = { x: x.value, y: y.value, downAt: now, movedAt: now };
        })
        .onUpdate((event) => {
          x.value = held.value.x + event.translationX;
          y.value = held.value.y + event.translationY;
          held.value = { ...held.value, movedAt: Date.now() };
        })
        .onFinalize((event, done) => {
          const now = Date.now();
          const vx = done ? releaseVelocity(event.velocityX, event.translationX, held.value, now) : 0;
          const vy = done ? releaseVelocity(event.velocityY, event.translationY, held.value, now) : 0;
          const verdict = done ? verdictOf(x.value, y.value, vx, vy, binary) : null;
          if (verdict) leave(verdict, vx, vy);
          else {
            x.value = springTo(0, "card", { velocity: vx, precision: 0.3 });
            y.value = springTo(0, "card", { velocity: vy, precision: 0.3 });
          }
        }),
    };
  }, [top, open, width, height, x, y, held, judge, gone, binary]);
  useImperativeHandle(ref, () => ({ send: (verdict) => { pan.leave(verdict, 0, 0); } }), [pan]);

  const tap = useMemo(() => Gesture.Tap().enabled(top).maxDistance(8).onEnd(() => { runOnJS(onTap)(); }), [top, onTap]);
  const gesture = useMemo(() => Gesture.Exclusive(pan.gesture, tap), [pan, tap]);
  const pose = useAnimatedStyle(() => ({
    transform: [{ translateX: x.value }, { translateY: y.value + place.value * 13 }, { rotate: `${x.value / 18}deg` }, { scale: 1 - place.value * 0.055 }],
  }));
  const shade = useAnimatedStyle(() => ({ opacity: Math.min(0.6, Math.max(0, place.value) * 0.24) }));
  return (
    <GestureDetector gesture={gesture}>
      <Animated.View
        style={[StyleSheet.absoluteFill, pose, { zIndex: leaving ? 10 : 5 - depth }]} pointerEvents={top ? "auto" : "none"}
        accessible={top && !open} accessibilityLabel={t("swipe:cardLabel", { title: card.title, year: card.year ?? "" })}
        accessibilityElementsHidden={!top} importantForAccessibility={top ? "auto" : "no-hide-descendants"}
      >
        <DarkSkin>
          <Face card={card} open={open && top} near={depth < 2} />
          {top || leaving ? (binary ? SIDES : VERDICTS).map((verdict) => <Stamp key={verdict} verdict={verdict} x={x} y={y} text={t(STAMP[verdict])} />) : null}
        </DarkSkin>
        <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, st.shade, shade]} />
      </Animated.View>
    </GestureDetector>
  );
}));

function Stamp({ verdict, x, y, text }: { verdict: Verdict; x: SharedValue<number>; y: SharedValue<number>; text: string }) {
  const style = useAnimatedStyle(() => ({ opacity: stampOf(verdict, x.value, y.value) }));
  return <Animated.View pointerEvents="none" style={[st.stamp, verdict === "like" ? st.left : verdict === "dislike" ? st.right : st.middle, style]}><Title size="section">{text}</Title></Animated.View>;
}

/** L'affiche et son nom ; un appui la retourne : le synopsis. */
const Face = memo(function Face({ card, open, near }: { card: RefineCardData; open: boolean; near: boolean }) {
  const { t } = useTranslation();
  const { styles } = useSkin();
  const details = useRefineDetails(near ? card : undefined);
  const title = details?.title || card.title;
  const facts = [
    card.year, details?.runtimeMinutes ? t("swipe:runtime", { minutes: details.runtimeMinutes }) : details?.seasons ? t("swipe:seasons", { count: details.seasons }) : null, card.genres[0],
  ].filter(Boolean).join(", ");
  const back = useAnimatedStyle(() => ({ opacity: timeTo(open ? 1 : 0, 220) }), [open]);
  return (
    <Picture source={card.posterUrl} name={title} radius={26} style={st.picture} priority={near ? "high" : "normal"}>
      <SkinFade role="stage" at={FADE_AT} alphas={FADE} style={StyleSheet.absoluteFill} />
      <View style={st.words}>
        <Title size="card" lines={2}>{title}</Title>
        <Txt tone="ink2" num lines={1} style={st.facts}>{facts}</Txt>
        {card.reason ? <Txt kind="note" tone="ink2" lines={1} style={st.facts}>{t("swipe:reason", { title: card.reason })}</Txt> : null}
      </View>
      <Animated.View pointerEvents={open ? "auto" : "none"} style={[StyleSheet.absoluteFill, st.back, styles.fill.stage, back]}>
        <Title size="card" lines={3}>{title}</Title>
        <Txt tone="ink2" num style={st.facts}>{facts}</Txt>
        <Txt style={st.story} lines={14}>{details ? details.overview || t("swipe:noOverview") : "…"}</Txt>
      </Animated.View>
    </Picture>
  );
});

const FADE_AT = [0, 0.55, 0.78, 1] as const;
const FADE = [0, 0, 0.72, 0.96] as const;

const st = StyleSheet.create({
  picture: { flex: 1, aspectRatio: undefined },
  shade: { backgroundColor: "#000000", borderRadius: 26 },
  words: { position: "absolute", left: 20, right: 20, bottom: 20 },
  facts: { marginTop: 4 },
  back: { padding: 24 },
  story: { marginTop: 16 },
  stamp: { position: "absolute", top: 26, paddingHorizontal: 16, paddingVertical: 8, borderRadius: 14, backgroundColor: "rgba(12, 8, 18, 0.72)" },
  left: { left: 22 },
  right: { right: 22 },
  middle: { alignSelf: "center" },
});
