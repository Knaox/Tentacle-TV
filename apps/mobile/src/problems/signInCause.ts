import { signInProblemCause, type ProblemCause } from "@tentacle-tv/shared";
import { EngineRefusal, SignInFailure } from "../auth/signInFailure";

const ENGINE_CAUSES: Readonly<Record<string, ProblemCause>> = {
  invalid_credentials: "wrongCredentials",
  account_refused: "notAllowed",
  unreachable: "serverUnreachable",
  timeout: "serverTimeout",
  tls: "certificate",
  jellyfin_unavailable: "jellyfinUnreachable",
  jellyfin_error: "jellyfinError",
  jellyfin_unreadable: "jellyfinError",
  server_error: "serverError",
  server_unavailable: "serverError",
  server_unreadable: "notTentacle",
};

/** La cause d'une connexion refusée, dans le modèle commun des erreurs. */
export function signInCauseOf(error: unknown): ProblemCause {
  if (error instanceof SignInFailure) return signInProblemCause({ status: error.status, refusal: error.body });
  if (error instanceof EngineRefusal) return ENGINE_CAUSES[error.code] ?? "serverUnreachable";
  return signInProblemCause(error);
}
