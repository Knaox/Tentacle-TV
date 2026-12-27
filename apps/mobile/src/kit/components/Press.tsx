import { forwardRef, useCallback, useMemo, type ReactNode } from "react";
import { Pressable, type AccessibilityActionEvent, type AccessibilityRole, type AccessibilityState, type Insets, type StyleProp, type View, type ViewStyle } from "react-native";
import Animated, { Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withSequence, withTiming } from "react-native-reanimated";

import { handOver } from "../motion/handOver";
import { OFF } from "./measures";

const AnimatedPressable = Animated.createAnimatedComponent(Pressable);
const EASE = Easing.bezier(0.23, 1, 0.32, 1);
/** Le temps d'un appui long, et ce que met la pièce à s'enfoncer sous un doigt qui se pose. */
const HOLD = 460;
const DOWN = 110;
/** Où elle est arrivée quand l'appui long part, en parts de son enfoncement ordinaire. */
const DEEP = 1.8;

export interface PressProps {
  onPress?: () => void;
  /** Le doigt se pose : préparer ce que l'appui ouvrira (un film, une fiche). Rien ne doit s'y voir. */
  onPressIn?: () => void;
  onLongPress?: () => void;
  /** Le nom de l'appui long (« Plus de gestes ») : VoiceOver et TalkBack le proposent en action, personne n'a à le deviner. */
  holdLabel?: string;
  /** Ce que lit VoiceOver. Obligatoire quand rien d'écrit ne le dit (une icône seule). */
  label?: string;
  hint?: string;
  role?: AccessibilityRole;
  state?: AccessibilityState;
  /** Ne s'appuie plus, et pâlit. */
  disabled?: boolean;
  /** Faux : la pièce dit elle-même qu'elle est éteinte, morceau par morceau (`Fade`). Vrai d'office : tout pâlit, un peu. */
  pales?: boolean;
  /** Un geste en cours : ne s'appuie plus, garde son éclat, et le dit. */
  busy?: boolean;
  /** Jusqu'où la pièce se tasse sous le doigt. */
  scale?: number;
  hitSlop?: number | Insets;
  style?: StyleProp<ViewStyle>;
  children?: ReactNode;
  testID?: string;
}

/**
 * Tout ce qui s'appuie : la pièce se tasse DÈS que le doigt la touche, et revient plus lentement qu'elle n'est partie.
 * En mouvement réduit, elle pâlit au lieu de bouger.
 *
 * L'appui long est UN mouvement : sous un doigt qui reste, elle continue de s'enfoncer, et elle se relève à l'instant où la
 * feuille part (`handOver`) : ni avant, ni toute seule après coup, derrière elle.
 */
export const Press = forwardRef<View, PressProps>(function Press(
  { onPress, onPressIn, onLongPress, holdLabel, label, hint, role = "button", state, disabled, pales = true, busy, scale = 0.965, hitSlop, style, children, testID },
  ref,
) {
  const held = useSharedValue(0);
  const holds = onLongPress !== undefined;
  const still = useReducedMotion();
  const motion = useAnimatedStyle(() => (
    still ? { opacity: 1 - held.value * 0.35 } : { transform: [{ scale: 1 - held.value * (1 - scale) }] }
  ));
  const down = useCallback(() => {
    const sink = withTiming(1, { duration: DOWN, easing: EASE });
    held.value = holds ? withSequence(sink, withTiming(still ? 1 : DEEP, { duration: HOLD - DOWN, easing: Easing.inOut(Easing.quad) })) : sink;
    onPressIn?.();
  }, [held, holds, still, onPressIn]);
  const actions = useMemo(() => (holdLabel && onLongPress ? [{ name: "hold", label: holdLabel }] : undefined), [holdLabel, onLongPress]);
  const act = useCallback((event: AccessibilityActionEvent) => { if (event.nativeEvent.actionName === "hold") onLongPress?.(); }, [onLongPress]);
  const up = useCallback(() => { held.value = withTiming(0, { duration: 200, easing: EASE }); }, [held]);
  const hold = useCallback(() => { handOver(up); onLongPress?.(); }, [up, onLongPress]);
  return (
    <AnimatedPressable
      ref={ref}
      testID={testID}
      accessible
      accessibilityRole={role}
      accessibilityLabel={label}
      accessibilityHint={hint}
      accessibilityState={{ disabled: !!disabled, busy: !!busy, ...state }}
      disabled={disabled || busy}
      accessibilityActions={actions}
      onAccessibilityAction={actions ? act : undefined}
      hitSlop={hitSlop}
      onPress={onPress}
      onLongPress={holds ? hold : undefined}
      delayLongPress={HOLD}
      onPressIn={down}
      onPressOut={up}
      style={[style, disabled && pales && DISABLED, motion]}
    >
      {children}
    </AnimatedPressable>
  );
});

const DISABLED: ViewStyle = { opacity: OFF.text };

/** Ce qu'il faut ajouter autour d'une pièce plus petite que 44 points pour que le doigt la trouve. */
export function reach(size: number): number | undefined {
  return size >= 44 ? undefined : Math.ceil((44 - size) / 2);
}
