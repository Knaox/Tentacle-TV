/**
 * Un geste de la Famille demandé au moteur HORS d'un composant ou dans un enchaînement (« Qui regarde ? », le pavé, le
 * premier lancement). Au retour, l'app est déjà au pas de la session (`askSession`). Un écran qui montre une vue passe
 * par `useCoreQuery`, un réglage par `useFamilyGesture`.
 */
import type { AnswerOf, CoreResult, Intent } from "@tentacle-tv/core";
import { askSession } from "@/session/engineSession";

export type FamilyIntent = Extract<Intent, { domain: "family" }>;

export function askFamily<I extends FamilyIntent>(intent: I): Promise<CoreResult<AnswerOf<I>>> {
  return askSession(intent);
}
