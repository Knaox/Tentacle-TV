import { memo, useCallback, useEffect, useRef, type ReactNode, type Ref } from "react";
import { Pressable, type StyleProp, type View, type ViewStyle } from "react-native";
import { useReducedMotion, useSharedValue, type SharedValue } from "react-native-reanimated";
import { LONG_PRESS_THRESHOLD_MS } from "@tentacle-tv/tv-core";
import { usePressGuard } from "../cards/usePressGuard";
import { noteTakeoff, type FlightSource } from "../motion/flight";
import { motionTo } from "../motion/motion";
import { PressProgressContext } from "../motion/pressProgress";
import { useFocusBinding, type FocusForm } from "./focusBinding";
import { useFocusVisual } from "./focusPreview";

export interface FocusTargetProps {
  /** La clé que le banc sait figer (`useFocusVisual`) et que l'intégration
   *  lie par le port du focus (`focusBinding`). */
  focusKey?: string;
  onPress?: () => void;
  /** L'appui long (la feuille d'actions d'une carte). */
  onLongPress?: () => void;
  /** Prévient la vue parente : rangée qui recule, fond qui se teinte. */
  onFocusChange?: (focused: boolean) => void;
  /** Ce qu'est l'élément — `card` (une image), `row` (une ligne large) ;
   *  sans forme, un contrôle. L'intégration en tire les effets natifs du
   *  focus (la parallaxe au pouce sur Apple TV) : la cible ne porte alors
   *  que ce qui doit bouger avec le doigt (`focusBinding`, `FocusForm`). */
  form?: FocusForm;
  accessibilityLabel?: string;
  disabled?: boolean;
  style?: StyleProp<ViewStyle>;
  /** L'appui (0 → 1, OK enfoncé), quand il se lit HORS de la cible — l'image
   *  d'une carte, sœur de sa cible. Ce que la cible rend le lit, lui, par
   *  `usePressProgress`. */
  pressProgress?: SharedValue<number>;
  /** L'image que cette carte prête à la page qu'elle ouvre : elle s'y envole
   *  (`motion/ArrivalPage`). Notée quand OK s'enfonce ; Apple TV seulement. */
  flight?: FlightSource;
  children: (focused: boolean) => ReactNode;
}

const assign = (ref: Ref<View> | undefined, view: View | null) => {
  if (typeof ref === "function") ref(view);
  else if (ref) ref.current = view;
};

/**
 * La seule façon, dans la refonte, de rendre un élément focalisable : un
 * Pressable qui dit à ses enfants s'il porte le focus. Aucune décision de
 * focus ici — ni entrée, ni destination, ni Retour : l'intégration les pose
 * par le port du focus (`useFocusBinding(focusKey)` : ref, props natives,
 * garde anti-clic fantôme, observation).
 *
 * Démonté pendant qu'il porte le focus, il annonce sa perte : tvOS n'envoie
 * le flou qu'après coup, à une vue que React a déjà retirée — l'événement se
 * perd. Le plateau d'une carte se démonte ainsi quand le focus part de l'un
 * de ses boutons vers la carte voisine : sans cet avis, la carte restait
 * « ouverte » et ne se rouvrait plus.
 *
 * Il tient aussi l'APPUI (Apple TV) : OK enfoncé, la valeur va vers 1 ;
 * relâché, elle revient sur un ressort (préréglage `press`) —
 * `motion/pressProgress`. Sur le fil d'interface : aucun rendu n'en dépend.
 */
export const FocusTarget = memo(function FocusTarget({
  focusKey,
  onPress,
  onLongPress,
  onFocusChange,
  form,
  accessibilityLabel,
  disabled,
  style,
  pressProgress,
  flight,
  children,
}: FocusTargetProps) {
  const reduced = useReducedMotion();
  const ownPress = useSharedValue(0);
  const press = pressProgress ?? ownPress;
  const { focused, onFocus, onBlur } = useFocusVisual(focusKey);
  const binding = useFocusBinding(focusKey, form);
  const bindingFocus = binding?.onFocus;
  const bindingBlur = binding?.onBlur;
  const guarded = binding?.phantomPressGuard === true;
  const guard = usePressGuard();
  const holding = useRef(false);
  const blurred = useRef({ bindingBlur, onFocusChange });
  blurred.current = { bindingBlur, onFocusChange };

  const handleFocus = useCallback(() => {
    holding.current = true;
    onFocus();
    bindingFocus?.();
    onFocusChange?.(true);
  }, [onFocus, bindingFocus, onFocusChange]);
  const handleBlur = useCallback(() => {
    holding.current = false;
    onBlur();
    // Un appui commencé ici puis emporté ailleurs ne doit pas valider plus
    // tard — et l'élément ne reste pas enfoncé.
    if (guard.blur()) press.value = motionTo(0, "press", reduced);
    bindingBlur?.();
    onFocusChange?.(false);
  }, [onBlur, bindingBlur, onFocusChange, press, reduced, guard]);
  useEffect(
    () => () => {
      if (!holding.current) return;
      holding.current = false;
      blurred.current.bindingBlur?.();
      blurred.current.onFocusChange?.(false);
    },
    [],
  );
  // La vue de la carte, pour savoir d'où part son image.
  const view = useRef<View | null>(null);
  const bindingRef = binding?.ref;
  const setView = useCallback((node: View | null) => {
    view.current = node;
    assign(bindingRef, node);
  }, [bindingRef]);
  const flightRef = useRef(flight);
  flightRef.current = flight;
  const handlePressIn = useCallback(() => {
    guard.pressIn();
    noteTakeoff(view.current, flightRef.current);
    press.value = motionTo(1, "press", reduced);
  }, [press, reduced, guard]);
  const handlePressOut = useCallback(() => {
    press.value = motionTo(0, "press", reduced);
  }, [press, reduced]);
  const handlePress = useCallback(() => {
    if (!guard.press(guarded)) return; // clic fantôme : ignoré
    onPress?.();
  }, [guarded, onPress, guard]);

  return (
    <Pressable
      // Les props natives de l'intégration d'abord : elles ne remplacent
      // jamais les gestionnaires de la vue.
      {...binding?.native}
      // Désactivée, la cible se verrouille (Android : `tvFocusable: false`) —
      // jamais sous le focus : la vue focalisée qu'on verrouille fait boucler
      // react-native-tvos dans un guide qui la vise (`focusLockWaitsForBlur`,
      // tv-core). Le verrou suit la perte du focus.
      {...(disabled && !focused ? binding?.disabledNative : undefined)}
      ref={flight ? setView : bindingRef}
      onPressIn={handlePressIn}
      onPressOut={handlePressOut}
      onPress={onPress ? handlePress : undefined}
      onLongPress={onLongPress}
      delayLongPress={LONG_PRESS_THRESHOLD_MS}
      onFocus={handleFocus}
      onBlur={handleBlur}
      disabled={disabled}
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel}
      style={style}
    >
      <PressProgressContext.Provider value={press}>{children(focused)}</PressProgressContext.Provider>
    </Pressable>
  );
});
