import type { Direction } from "../remote/intents";
import type { IntentEvent } from "../remote/signals";
import { isGestureToward, type BeyondEdgeTraits } from "../focus/beyondEdge";

/**
 * Une GLISSIÈRE à la télécommande (« Combien de temps avez-vous ? ») : UNE
 * cible, dont GAUCHE et DROITE changent la valeur au lieu de déplacer le focus.
 * Elle les retient toutes les deux, même au bout : GAUCHE n'y mène jamais au
 * rail. HAUT et BAS en sortent.
 *
 * - un pas, un glisser : un cran ;
 * - la flèche tenue : un cran tous les `STEPPER_REPEAT_MS` jusqu'au relâchement
 *   — là où la plateforme ANNONCE le maintien (tvOS). Là où elle RÉPÈTE
 *   l'appui (Android TV), chaque répétition est un cran.
 *
 * Module pur : l'intégration tient le minuteur et le piège du focus.
 */
export const STEPPER_REPEAT_MS = 110;

export type StepperAction =
  | { kind: "step"; by: 1 | -1 }
  /** La flèche est tenue : un cran tout de suite, puis un par `STEPPER_REPEAT_MS`. */
  | { kind: "hold"; by: 1 | -1 }
  | { kind: "release" };

const SIDES: ReadonlyArray<readonly [Direction, 1 | -1]> = [["droite", 1], ["gauche", -1]];

/** Ce qu'un geste fait de la glissière qui a le focus ; `null` : rien. */
export function stepperAction(event: IntentEvent, traits: BeyondEdgeTraits): StepperAction | null {
  const { intent } = event;
  if (intent.type === "hold") {
    const side = SIDES.find(([direction]) => direction === intent.key);
    if (!side || intent.phase === "update") return null;
    return intent.phase === "start" ? { kind: "hold", by: side[1] } : { kind: "release" };
  }
  const side = SIDES.find(([direction]) => isGestureToward(event, direction, traits));
  return side ? { kind: "step", by: side[1] } : null;
}

/** Le cran d'après, sans jamais sortir de l'échelle. */
export function stepperNext(at: number, by: 1 | -1, stops: number): number {
  return Math.max(0, Math.min(stops - 1, at + by));
}
