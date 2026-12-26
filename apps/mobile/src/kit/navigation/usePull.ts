/**
 * Tirer un écran pour le refermer : vers le bas quand la page est en haut, ou depuis le bord gauche. Un
 * seul geste par écran, entièrement sur le fil d'interface. Il se décide au premier mouvement, avant que
 * la liste de dessous ne parte ; sinon il s'efface tout de suite et le défilement reste natif.
 */
import { useMemo } from "react";
import { Gesture, type PanGesture } from "react-native-gesture-handler";
import { runOnJS, useSharedValue } from "react-native-reanimated";
import { releaseVelocity } from "../motion/release";
import { springTo } from "../motion/springs";
import { NO_SCROLL, type MotionEntry } from "./motionEntry";
import type { ResolvedMotion } from "./motionTypes";
import { pullCloses, pullFrame, type Stage } from "./zoomGeometry";

/** Le bord qui referme. */
const EDGE_WIDTH = 30;
/** En deçà, on ne sait pas encore ce que veut le doigt. */
const DECIDE_AT = 5;

export interface PullCallbacks {
  /** Le doigt a pris l'écran : on remesure la carte où il pourrait retourner. */
  onGrab: () => void;
  /** Lâché pour de bon : l'écran s'en va, l'état d'expo-router suit. */
  onThrow: () => void;
  /** Son retour est fini. */
  onAway: () => void;
}

export function usePull(entry: MotionEntry, motion: ResolvedMotion, stage: Stage, enabled: boolean, callbacks: PullCallbacks): PanGesture {
  const from = useSharedValue({ x: 0, y: 0, decided: false, sideways: false });
  const start = useSharedValue({ p: 1, driftX: 0, driftY: 0 });
  const travel = useSharedValue({ downAt: 0, movedAt: 0 });
  const { onGrab, onThrow, onAway } = callbacks;
  const { mode, edge, pull } = motion;

  return useMemo(() => {
    const { p, driftX, driftY, settled, how, scrollTop, held, hold, cover: { leaving } } = entry;
    return Gesture.Pan()
      .enabled(enabled && (edge || pull))
      .manualActivation(true)
      .maxPointers(1)
      .onTouchesDown((event, manager) => {
        const touch = event.allTouches[0];
        if (event.numberOfTouches !== 1 || !touch) {
          manager.fail();
          return;
        }
        from.value = { x: touch.absoluteX, y: touch.absoluteY, decided: false, sideways: false };
        travel.value = { downAt: Date.now(), movedAt: Date.now() };
      })
      .onTouchesMove((event, manager) => {
        const touch = event.allTouches[0];
        if (from.value.decided || !touch) return;
        const dx = touch.absoluteX - from.value.x;
        const dy = touch.absoluteY - from.value.y;
        if (Math.hypot(dx, dy) < DECIDE_AT) return;
        const sideways = Math.abs(dx) > Math.abs(dy);
        const takes = sideways
          ? edge && dx > 0 && from.value.x < EDGE_WIDTH
          // Pas encore de contenu (l'image grandit) : rien ne défile, la page se rattrape en plein vol.
          : pull && dy > 0 && !held.value && scrollTop.value <= 0 && (scrollTop.value > NO_SCROLL || hold.value > 0);
        from.value = { ...from.value, decided: true, sideways };
        if (takes) manager.activate();
        else manager.fail();
      })
      .onStart(() => {
        settled.value = 0;
        how.value = mode;
        start.value = { p: p.value, driftX: driftX.value, driftY: driftY.value };
        runOnJS(onGrab)();
      })
      .onUpdate((event) => {
        const next = pullFrame(mode, from.value.sideways, event.translationX, event.translationY, start.value, stage);
        p.value = next.p;
        driftX.value = next.driftX;
        driftY.value = next.driftY;
        travel.value = { downAt: travel.value.downAt, movedAt: Date.now() };
      })
      .onEnd((event, success) => {
        const sideways = from.value.sideways;
        const now = Date.now();
        const speedX = releaseVelocity(event.velocityX, event.absoluteX - from.value.x, travel.value, now);
        const speedY = releaseVelocity(event.velocityY, event.absoluteY - from.value.y, travel.value, now);
        const along = sideways ? speedX : speedY;
        const span = sideways ? stage.width : stage.height;
        const share = mode === "zoom" ? 0.62 : 1;
        const velocity = (-along / span) * share;
        const closes = success && pullCloses(p.value, along);
        driftX.value = springTo(0, closes ? "drift" : "settle", { velocity: mode === "zoom" ? speedX * (sideways ? 0.34 : 0.8) : 0, precision: 0.3 });
        driftY.value = springTo(0, closes ? "drift" : "settle", { velocity: mode === "zoom" ? speedY * (sideways ? 0.8 : 0.34) : 0, precision: 0.3 });
        if (closes) {
          leaving.value = true;
          p.value = springTo(0, mode === "slide" ? "slideClose" : "close", {
            velocity,
            precision: 0.002,
            onDone: (finished) => { if (finished) runOnJS(onAway)(); },
          });
          runOnJS(onThrow)();
          return;
        }
        p.value = springTo(1, "settle", { velocity, onDone: (finished) => { if (finished) settled.value = 1; } });
      });
  }, [entry, enabled, edge, pull, mode, stage, from, start, travel, onGrab, onThrow, onAway]);
}
