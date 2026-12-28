/**
 * Les gestes du mini-lecteur, sur le fil d'interface : le contenu suit le doigt de côté, la pièce entière de haut en bas.
 * Règles : `miniRules.ts`.
 */
import { useCallback, useMemo } from "react";
import { useWindowDimensions } from "react-native";
import { Gesture } from "react-native-gesture-handler";
import { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { haptic } from "@/utils/haptics";
import { springTo, timeTo } from "@/kit/motion";
import { liftOutcome, turnOffset, turnOutcome } from "./miniRules";
import { music } from "./music";
import { openListening } from "./openListening";
import { stopMusic } from "./stopMusic";

/** Elle s'en va par le bas, sous la barre (points). */
const GONE = 130;
/** D'où le titre suivant entre, du côté opposé (points). */
const ENTER = 50;

const turn = (outcome: "next" | "previous"): void => {
  haptic("select");
  if (outcome === "next") music.next();
  else music.previous();
};

/** `lifts` : il se pousse aussi vers le bas (arrêter) et vers le haut (ouvrir) ; dans la colonne d'une tablette, non. */
export function useMiniGestures({ hasNext, lifts }: { hasNext: boolean; lifts: boolean }) {
  const { width } = useWindowDimensions();
  const x = useSharedValue(0);
  const y = useSharedValue(0);
  const sideways = useSharedValue(true);

  const gesture = useMemo(() => {
    const pan = Gesture.Pan()
      .activeOffsetX([-10, 10])
      .onStart((event) => { sideways.value = !lifts || Math.abs(event.translationX) >= Math.abs(event.translationY); })
      .onUpdate((event) => {
        if (sideways.value) x.value = turnOffset(event.translationX, hasNext);
        else y.value = Math.max(0, event.translationY);
      })
      .onEnd((event, success) => {
        if (!sideways.value) {
          const outcome = success ? liftOutcome(event.translationY, event.velocityY) : "stay";
          if (outcome === "stop") {
            // La coquille la démonte quand la musique est arrêtée.
            y.value = timeTo(GONE, 180, () => { runOnJS(stopMusic)(); });
            return;
          }
          y.value = springTo(0, "settle", { velocity: event.velocityY, precision: 0.3 });
          if (outcome === "open") runOnJS(openListening)();
          return;
        }
        const outcome = success ? turnOutcome(x.value, event.velocityX, hasNext) : "stay";
        if (outcome === "stay") {
          x.value = springTo(0, "row", { velocity: event.velocityX, precision: 0.3 });
          return;
        }
        const side = outcome === "next" ? -1 : 1;
        x.value = timeTo(side * width * 0.5, 130, () => {
          runOnJS(turn)(outcome);
          x.value = -side * ENTER;
          x.value = springTo(0, "row", { precision: 0.3 });
        });
      });
    return lifts ? pan.activeOffsetY([-10, 10]) : pan.failOffsetY([-14, 14]);
  }, [hasNext, lifts, width, x, y, sideways]);

  const content = useAnimatedStyle(() => ({ transform: [{ translateX: x.value }], opacity: 1 - Math.min(0.7, Math.abs(x.value) / 220) }));
  const whole = useAnimatedStyle(() => ({ transform: [{ translateY: y.value }], opacity: 1 - Math.min(0.8, y.value / 110) }));
  /** La croix : le même départ que le geste. Dans une colonne, rien ne glisse par-dessus ce qui l'entoure. */
  const leave = useCallback(() => {
    if (!lifts) return stopMusic();
    // Lancé d'un appui, hors du geste : sans « worklet », la fin du mouvement ferait tomber l'app.
    y.value = timeTo(GONE, 180, () => {
      "worklet";
      runOnJS(stopMusic)();
    });
    return undefined;
  }, [lifts, y]);
  return { gesture, content, whole, leave };
}
