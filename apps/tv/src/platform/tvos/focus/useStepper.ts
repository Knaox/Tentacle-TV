import { useEffect, useRef } from "react";
import { STEPPER_REPEAT_MS, stepperAction } from "@tentacle-tv/tv-core";
import { REMOTE_BINDINGS, useRemoteIntents } from "../../input";
import type { FocusExtras, FocusStore } from "./focusStore";

/**
 * L'applicateur d'une GLISSIÈRE à la télécommande (tv-core `input/stepper.ts`) :
 * tant que `focusKey` a le focus, GAUCHE et DROITE appellent `onStep`, un cran à
 * la fois ; la flèche tenue répète. Sa section (`sectionKey`) retient le focus des
 * deux côtés : GAUCHE n'y ouvre pas la barre.
 *
 * Le piège est une prop native de la section, reliée par le port avant que la vue
 * ne se dessine ; la même sur Apple TV et Android TV.
 */
const TRAP_SIDES: FocusExtras = { native: { trapFocusLeft: true, trapFocusRight: true } };

export interface StepperOptions {
  focusKey: string;
  sectionKey: string;
  /** Faux quand l'écran n'est pas devant (les écrans d'une pile restent montés). */
  enabled: boolean;
  onStep: (by: 1 | -1) => void;
}

export function useStepper(focus: FocusStore, { focusKey, sectionKey, enabled, onStep }: StepperOptions): void {
  // Lié pendant le rendu de l'écran : la section, rendue après, lit la liaison à jour.
  const bound = useRef(false);
  if (!bound.current) {
    bound.current = true;
    focus.bind(sectionKey, TRAP_SIDES);
  }
  const step = useRef(onStep);
  step.current = onStep;
  const repeat = useRef<ReturnType<typeof setInterval> | null>(null);
  const stop = useRef(() => {
    if (repeat.current) clearInterval(repeat.current);
    repeat.current = null;
  }).current;
  // Le focus parti, ou l'écran quitté : la répétition s'arrête, même sans relâchement annoncé.
  useEffect(() => {
    const leave = focus.subscribe((key, focused) => {
      if (key === focusKey && !focused) stop();
    });
    return () => {
      leave();
      stop();
    };
  }, [focus, focusKey, stop, enabled]);
  useRemoteIntents((event) => {
    const action = stepperAction(event, REMOTE_BINDINGS.traits);
    if (!action) return;
    if (action.kind === "release") return stop();
    if (focus.focusedKey() !== focusKey) return;
    step.current(action.by);
    if (action.kind !== "hold") return;
    stop();
    repeat.current = setInterval(() => step.current(action.by), STEPPER_REPEAT_MS);
  }, enabled);
}
