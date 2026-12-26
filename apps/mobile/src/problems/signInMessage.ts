import { describeProblem, type ProblemModel } from "@tentacle-tv/shared";
import { signInCauseOf } from "./signInCause";
import { recordProblem } from "./problemJournalStore";

/**
 * Le message d'un échec de connexion (connexion, inscription, code), dans le
 * modèle commun : identifiants, compte désactivé ou bloqué, heures d'accès,
 * trop d'appareils, trop d'essais, migration de la base, ou la cause du
 * réseau. Noté au journal local.
 */
export function signInProblem(error: unknown): ProblemModel {
  const model = describeProblem({ cause: signInCauseOf(error), context: "signIn" });
  recordProblem(model);
  return model;
}

/** La phrase affichée sous le formulaire : la cause, puis son aide. */
export function signInErrorText(error: unknown, t: (key: string, values?: Record<string, string | number>) => string): string {
  const model = signInProblem(error);
  return [t(model.reasonKey, model.values), model.hintKey ? t(model.hintKey, model.values) : null].filter(Boolean).join(" ");
}
