import { memo, useLayoutEffect, useRef, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withSpring, withTiming } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { useCalm } from "../../motion/calm";
import { useLayerPool } from "../../motion/LayerStack";
import { EASE, MOTION_ENABLED, springOf } from "../../motion/motion";
import { useStill } from "../../motion/stillness";
import { RENDER } from "../../render/renderProfile";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Le portrait plein cadre de droite, fondu dans la page par sa gauche. Il suit
 * ce que le focus désigne : le nouveau se pose par-dessus l'ancien, d'un peu
 * plus près. À l'arrivée de la page, il recule à sa place — ou il vient de là
 * où l'on regardait (`from` : la feuille que tenait la mascotte).
 */
export const PORTRAIT_WIDTH = 900;
const PORTRAIT_LEFT = STAGE_SIZE.width - PORTRAIT_WIDTH;

/** Un cadre de l'écran, en points. */
export interface StageRect { x: number; y: number; width: number; height: number }

const PAGE = springOf(TV_MOTION.spring.page);
const FLY = springOf(TV_MOTION.spring.fly);
const SETTLE_MS = 1100;

/** Animations réduites, Android TV, ou page posée sous l'ouverture de l'app : chaque portrait est à sa place d'emblée. */
function useInstant(): boolean {
  const covered = useStill();
  return useCalm() || !MOTION_ENABLED || !RENDER.travel || covered;
}

function PortraitFrameView<T>({ layerKey, item, render, from, children }: {
  /** L'identité de ce qui est peint : elle change, le nouveau passe par-dessus. */
  layerKey: string;
  item: T;
  render: (item: T) => ReactNode;
  from?: StageRect;
  children?: ReactNode;
}) {
  const skin = useSkin();
  const layers = useLayerPool(layerKey, item, 2);
  return (
    <View pointerEvents="box-none" style={styles.pane}>
      <Arrival from={from}>
        {layers.map((layer) => <Layer key={layer.slot} still={layer.slot === 0} present={layer.present}>{render(layer.item)}</Layer>)}
      </Arrival>
      <SoftGradient
        width={PORTRAIT_WIDTH}
        height={STAGE_SIZE.height}
        colors={[skin.bg, alpha(skin.bg, 0.35), alpha(skin.bg, 0)]}
        locations={[0, 0.3, 0.52]}
        start={{ x: 0, y: 0.5 }}
        end={{ x: 1, y: 0.5 }}
      />
      {children}
    </View>
  );
}
export const PortraitFrame = memo(PortraitFrameView) as typeof PortraitFrameView;

function Arrival({ from, children }: { from?: StageRect; children: ReactNode }) {
  const instant = useInstant();
  const flown = useSharedValue(instant ? 1 : 0);
  useLayoutEffect(() => {
    if (!instant) flown.value = from ? withSpring(1, FLY) : withTiming(1, { duration: SETTLE_MS, easing: EASE.out });
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const start = from ? {
    x: from.x + from.width / 2 - PORTRAIT_LEFT - PORTRAIT_WIDTH / 2,
    y: from.y + from.height / 2 - STAGE_SIZE.height / 2,
    scale: Math.max(from.width / PORTRAIT_WIDTH, from.height / STAGE_SIZE.height),
  } : null;
  const place = useAnimatedStyle(() => {
    const left = 1 - flown.value;
    if (!start) return { transform: [{ scale: 1 + 0.07 * left }] };
    return { transform: [{ translateX: start.x * left }, { translateY: start.y * left }, { scale: 1 + (start.scale - 1) * left }] };
  });
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, place]}>{children}</Animated.View>;
}

/** Un calque de la réserve : le présent est le dernier, donc dessus ; l'ancien reste dessous tant qu'il n'est pas couvert. */
function Layer({ present, still, children }: {
  present: boolean;
  /** Le premier portrait de la page : il arrive avec elle (`Arrival`), pas par-dessus un autre. */
  still: boolean;
  children: ReactNode;
}) {
  // Lu au moment où un portrait passe devant, jamais suivi : l'ouverture qui se retire ne rejoue rien.
  const instant = useRef(false);
  instant.current = useInstant();
  const waits = useRef(still);
  const p = useSharedValue(1);
  useLayoutEffect(() => {
    const skip = waits.current || instant.current;
    waits.current = false;
    if (skip || !present) return;
    p.value = 0;
    p.value = withSpring(1, PAGE);
  }, [present, p]);
  const style = useAnimatedStyle(() => ({ opacity: Math.min(1, 0.2 + 0.8 * p.value), transform: [{ scale: 1.09 - 0.09 * p.value }] }));
  return <Animated.View pointerEvents="none" needsOffscreenAlphaCompositing={false} style={[StyleSheet.absoluteFill, style]}>{children}</Animated.View>;
}

const styles = StyleSheet.create({
  pane: { position: "absolute", right: 0, top: 0, width: PORTRAIT_WIDTH, height: STAGE_SIZE.height, overflow: "hidden" },
});
