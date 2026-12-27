/**
 * Un écran de la pile. Deux rôles à la fois : celui qui arrive (il part de l'image, monte ou glisse) et
 * celui du dessous (il recule et s'assombrit sous ce qui le couvre). Tout est transformation, opacité et
 * arrondi ; posé, il n'a plus ni découpe ni échelle, et ce qu'il cache ne se peint plus.
 */
import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { Screen, type ScreenProps } from "react-native-screens";
import { CoreScreenActive } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import { clamp, HARDLY } from "../motion/springConfig";
import { Ground } from "./Ground";
import { Lens } from "./Lens";
import type { Cover, MotionEntry } from "./motionEntry";
import type { ResolvedMotion } from "./motionTypes";
import { ScreenHandleContext, type ScreenHandle } from "./screenContext";
import { ONE_EACH, ScreenSlot } from "./ScreenSlot";
import { useDeferredContent } from "./useDeferredContent";
import { usePull, type PullCallbacks } from "./usePull";
import { RISE_RADIUS, riseOffset, underFrame, zoomFrame, type Stage } from "./zoomGeometry";

interface ScreenCardProps {
  entry: MotionEntry;
  /** Ce qui le couvre, du plus proche au plus haut. */
  above: readonly Cover[];
  /** L'écran qu'on regarde : lui seul prend le doigt et la lecture d'écran. */
  active: boolean;
  root: boolean;
  stage: Stage;
  motion: ResolvedMotion;
  orientation: ScreenProps["screenOrientation"];
  contentStyle: StyleProp<ViewStyle>;
  callbacks: PullCallbacks;
  back: () => void;
  children: ReactNode;
}

export const ScreenCard = memo(function ScreenCard({
  entry, above, active, root, stage, motion, orientation, contentStyle, callbacks, back, children,
}: ScreenCardProps) {
  const pull = usePull(entry, motion, stage, active && !root, callbacks);
  const contentReady = useDeferredContent(entry, stage);
  const handle = useMemo<ScreenHandle>(() => ({ entry, root, back, pull }), [entry, root, back, pull]);
  const cutting = entry.mode === "zoom";

  const { leaving } = entry.cover;
  const underStyle = useAnimatedStyle(() => {
    // Qui prend le doigt se décide ici aussi : la page de dessous se touche dès que l'autre s'en va.
    let blocked = leaving.value;
    let x = 0;
    let scale = 1;
    let covered = false;
    for (const other of above) {
      const frame = underFrame(other.p.value, other.how.value, stage);
      x += frame.x;
      scale *= frame.scale;
      if (other.settled.value === 1) covered = true;
      if (!other.leaving.value) blocked = true;
    }
    return { pointerEvents: blocked ? "none" as const : "auto" as const, opacity: covered ? 0 : 1, transform: [{ translateX: covered ? 0 : x }, { scale: covered ? 1 : scale }] };
  }, [above, stage]);

  const shadeStyle = useAnimatedStyle(() => {
    let light = 1;
    for (const other of above) light *= 1 - underFrame(other.p.value, other.how.value, stage).shade;
    return { opacity: 1 - light };
  }, [above, stage]);

  const { p, driftX, driftY, how, settled, rect, radius, lit } = entry;

  const frameStyle = useAnimatedStyle(() => {
    if (settled.value === 1) return { opacity: 1, borderRadius: 0, transform: [{ translateX: 0 }, { translateY: 0 }, { scale: 1 }] };
    if (how.value === "zoom") {
      const f = zoomFrame(p.value, rect.value, radius, driftX.value, driftY.value, stage);
      return { opacity: lit.value, borderRadius: f.radius, transform: [{ translateX: f.x }, { translateY: f.y }, { scale: f.scale }] };
    }
    if (how.value === "rise") {
      return { opacity: 1, borderRadius: p.value < 1 ? RISE_RADIUS : 0, transform: [{ translateX: 0 }, { translateY: riseOffset(p.value, stage) }, { scale: 1 }] };
    }
    if (how.value === "slide") {
      return { opacity: 1, borderRadius: 0, transform: [{ translateX: (1 - p.value) * stage.width }, { translateY: 0 }, { scale: 1 }] };
    }
    return { opacity: how.value === "fade" ? Math.max(HARDLY, clamp(p.value)) : 1, borderRadius: 0, transform: [{ translateX: 0 }, { translateY: 0 }, { scale: 1 }] };
  }, [stage, radius]);

  // Les bords de la page suivent ceux de l'image : une fenêtre décalée, et la page ramenée d'autant dedans.
  // Des translations là où une hauteur ou une largeur animées referaient la mise en page à chaque image.
  const cutStyle = useAnimatedStyle(() => {
    if (!cutting || settled.value === 1 || how.value !== "zoom") return { borderRadius: 0, transform: [{ translateX: 0 }, { translateY: 0 }] };
    const f = zoomFrame(p.value, rect.value, radius, 0, 0, stage);
    return { borderRadius: f.radius, transform: [{ translateX: -f.trim }, { translateY: -f.cut }] };
  }, [cutting, stage, radius]);

  const uncutStyle = useAnimatedStyle(() => {
    if (!cutting || settled.value === 1 || how.value !== "zoom") return { transform: [{ translateX: 0 }, { translateY: 0 }] };
    const f = zoomFrame(p.value, rect.value, radius, 0, 0, stage);
    return { transform: [{ translateX: f.trim / 2 }, { translateY: f.cut }] };
  }, [cutting, stage, radius]);

  const content = (
    <ScreenHandleContext.Provider value={handle}>
      {contentReady ? <Seen active={active}>{children}</Seen> : null}
    </ScreenHandleContext.Provider>
  );

  return (
    <ScreenSlot leaving={leaving} active={active}>
      <Screen
        enabled
        activityState={active || ONE_EACH ? 2 : 1}
        screenOrientation={orientation}
        style={StyleSheet.absoluteFill}
        pointerEvents="box-none"
        accessibilityElementsHidden={!active}
        importantForAccessibility={active ? "auto" : "no-hide-descendants"}
      >
        <GestureDetector gesture={pull}>
          {/* Le geste « revenir » de VoiceOver (un Z à deux doigts) : le doigt qui tire n'y est pas possible. */}
          <Animated.View style={[styles.fill, styles.under, underStyle]} collapsable={false} onAccessibilityEscape={root ? undefined : back}>
            <Animated.View style={[styles.fill, styles.frame, frameStyle]}>
              {cutting ? (
                <Animated.View style={[styles.fill, styles.cut, cutStyle]}>
                  <Animated.View style={[styles.fill, contentStyle, uncutStyle]}>
                    <Ground entry={entry} />
                    {content}
                    <Lens entry={entry} stage={stage} />
                  </Animated.View>
                </Animated.View>
              ) : (
                <Animated.View style={[styles.fill, contentStyle]}>{content}</Animated.View>
              )}
            </Animated.View>
            <Animated.View pointerEvents="none" style={[styles.fill, styles.shade, shadeStyle]} />
          </Animated.View>
        </GestureDetector>
      </Screen>
    </ScreenSlot>
  );
});

/**
 * Un écran recouvert ne redemande rien au moteur ; il se relit en revenant devant, si quelque chose l'a périmé. App derrière,
 * c'est vrai de tous : la musique joue, un transfert avance, et aucune page ne se redessine pour personne.
 */
function Seen({ active, children }: { active: boolean; children: ReactNode }) {
  const front = useAppInFront();
  return <CoreScreenActive active={active && front}>{children}</CoreScreenActive>;
}

const styles = StyleSheet.create({
  fill: { ...StyleSheet.absoluteFillObject },
  under: { transformOrigin: "50% 45%" },
  frame: { overflow: "hidden", transformOrigin: "0% 0%" },
  cut: { overflow: "hidden" },
  shade: { backgroundColor: "#000" },
});
