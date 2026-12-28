/**
 * Une ligne qui se glisse. Le geste, le mouvement de la ligne, ce qui paraît de chaque côté ; le dessin est à
 * `SwipeRow` du kit. Il double toujours un bouton ou une feuille : personne n'est obligé de le deviner.
 */
import { useMemo } from "react";
import { useWindowDimensions } from "react-native";
import { Gesture, type PanGesture } from "react-native-gesture-handler";
import { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { haptic } from "@/utils/haptics";
import { clamp } from "./springConfig";
import { releaseVelocity } from "./release";
import { ROW_COMMIT, rowFar, rowOffset, rowOutcome, type RowOutcome } from "./rowRules";
import { springTo, timeTo } from "./springs";

/** Le bord gauche appartient à l'écran : c'est lui qui referme. */
const EDGE_WIDTH = 30;

export interface SwipeRowOptions {
  /** Glissée vers la GAUCHE (retirer). */
  onLeft?: () => void;
  /** Glissée vers la DROITE (reprendre). */
  onRight?: () => void;
  /** Glissée vers la droite PLUS LOIN : un second geste, que la ligne annonce en passant (`rowFar`). */
  onRightFar?: () => void;
  /** Le geste retire la ligne : elle part jusqu'au bout, puis on l'annonce. Sinon elle revient. */
  removesLeft?: boolean;
  removesRight?: boolean;
  enabled?: boolean;
  /** Le doigt a pris la ligne, puis l'a rendue : la liste peut l'attendre avant de changer. */
  onHold?: (held: boolean) => void;
}

export function useSwipeRow({ onLeft, onRight, onRightFar, removesLeft = false, removesRight = false, enabled = true, onHold }: SwipeRowOptions) {
  const { width } = useWindowDimensions();
  const x = useSharedValue(0);
  const from = useSharedValue(0);
  /** Ce que vaudrait le lâcher : 0 rien, 1 le premier geste, 2 le second. */
  const armed = useSharedValue(0);
  /** 0 → 1 : le second geste prend la place du premier. Il la garde pendant que la ligne revient : c'est lui qu'on a fait. */
  const second = useSharedValue(0);
  const travel = useSharedValue({ downAt: 0, movedAt: 0 });
  const left = onLeft !== undefined;
  const right = onRight !== undefined;
  const far = right && onRightFar ? rowFar(width) : Infinity;

  const gesture = useMemo<PanGesture>(() => {
    const act = (outcome: RowOutcome) => {
      haptic("commit");
      if (outcome === "left") onLeft?.();
      else if (outcome === "rightFar") onRightFar?.();
      else onRight?.();
    };
    const tick = () => haptic("select");
    return Gesture.Pan()
      .enabled(enabled && (left || right))
      .activeOffsetX([-10, 10])
      .failOffsetY([-8, 8])
      // Parti du bord, le doigt veut refermer l'écran.
      .hitSlop({ left: -EDGE_WIDTH })
      .onBegin(() => { travel.value = { downAt: Date.now(), movedAt: Date.now() }; })
      .onStart(() => {
        from.value = x.value;
        second.value = 0;
        if (onHold) runOnJS(onHold)(true);
      })
      .onUpdate((event) => {
        x.value = rowOffset(from.value + event.translationX, left, right);
        travel.value = { downAt: travel.value.downAt, movedAt: Date.now() };
        const step = x.value >= far ? 2 : Math.abs(x.value) > ROW_COMMIT ? 1 : 0;
        if (step !== armed.value) {
          if ((step === 2) !== (armed.value === 2)) second.value = timeTo(step === 2 ? 1 : 0, 120);
          // Un petit choc à chaque palier, et au retour du second au premier : ce que fera le lâcher vient de changer.
          if (step > armed.value || step === 1) runOnJS(tick)();
          armed.value = step;
        }
      })
      .onEnd((event, success) => {
        armed.value = 0;
        const velocity = releaseVelocity(event.velocityX, event.translationX, travel.value, Date.now());
        const outcome = success ? rowOutcome(x.value, velocity, left, right, far) : "stay";
        const removes = outcome === "left" ? removesLeft : outcome === "right" && removesRight;
        if (outcome === "stay") {
          x.value = springTo(0, "row", { velocity, precision: 0.3 });
          return;
        }
        if (!removes) {
          runOnJS(act)(outcome);
          x.value = springTo(0, "row", { velocity, precision: 0.3 });
          return;
        }
        x.value = springTo(outcome === "right" ? width + 30 : -width - 30, "sheetClose", {
          velocity, precision: 1, onDone: (finished) => { if (finished) runOnJS(act)(outcome); },
        });
      })
      .onFinalize(() => { if (onHold) runOnJS(onHold)(false); });
  }, [enabled, left, right, far, onLeft, onRight, onRightFar, removesLeft, removesRight, onHold, width, x, from, armed, second, travel]);

  const style = useAnimatedStyle(() => ({ transform: [{ translateX: x.value }] }));
  const leftStyle = useAnimatedStyle(() => ({ opacity: clamp(x.value / 40) }));
  const rightStyle = useAnimatedStyle(() => ({ opacity: clamp(-x.value / 40) }));
  const secondStyle = useAnimatedStyle(() => ({ opacity: second.value }));
  return { gesture, style, leftStyle, rightStyle, secondStyle };
}
