/** Ce qui n'a pas marché à l'entrée, en mots de spectateur — jamais un code, jamais un message brut. */
import { describeProblem, isProblemCause } from "@tentacle-tv/shared";
import type { ConnectIdentified } from "@tentacle-tv/core/generated/ConnectIdentified";
import { signInErrorText } from "@/problems/signInMessage";
import { EngineRefusal } from "../signInFailure";

type Translate = (key: string, values?: Record<string, string | number>) => string;

/** Pourquoi l'adresse tapée n'a rien donné : un Jellyfin trop ancien ou qui démarre, sinon la cause du réseau et quoi faire. */
export function addressFailureText(found: ConnectIdentified, t: Translate): string {
  const problem = found.jellyfinProblem;
  if (problem?.cause === "jellyfin_too_old") return t("pairing:directTooOld", { version: problem.version ?? "?", min: found.minVersion });
  if (problem?.cause === "jellyfin_starting") return t("pairing:directStarting");
  // Là où la connexion directe existe, une adresse muette n'est pas forcément un serveur Tentacle.
  if (found.directOffered && found.cause !== "certificate") return t(found.cause === "notTentacle" ? "auth:serverNotFoundRetry" : "auth:cannotReachServer");
  const model = describeProblem({ cause: found.cause && isProblemCause(found.cause) ? found.cause : "serverUnreachable", context: "connect" });
  return [t(model.reasonKey), model.hintKey ? t(model.hintKey) : null].filter(Boolean).join(" ");
}

/** Un refus de la connexion en direct ; les autres se disent comme ceux d'un serveur Tentacle. */
export function directFailureText(error: unknown, t: Translate): string {
  const code = error instanceof EngineRefusal ? error.code : null;
  if (code === "account_refused") return t("auth:directAccountRefused");
  if (code === "unreachable" || code === "timeout" || code === "jellyfin_unavailable") return t("auth:jellyfinUnavailable");
  return signInErrorText(error, t);
}

/** Les refus de l'inscription que le serveur nomme (`accounts/signup.rs`). */
const REGISTER_REFUSALS: ReadonlySet<string> = new Set([
  "invite_invalid", "invite_exhausted", "invite_expired", "jellyfin_unconfigured", "username_taken", "username_invalid", "rate_limited",
]);

export function registerFailureText(code: string, t: Translate): string {
  if (REGISTER_REFUSALS.has(code)) return t(`auth:registerRefusal.${code}`);
  // Un serveur d'avant refuse sans dire quoi : la phrase dit au moins quoi vérifier.
  if (code === "register_invalid") return t("auth:signUpRefused");
  if (code === "account_creation_failed") return t("auth:signUpFailed");
  return signInErrorText(new EngineRefusal(code), t);
}

/** L'hôte d'une adresse, sans son protocole : à QUI on donne son mot de passe. */
export function hostOf(url: string): string {
  return /^[a-z]+:\/\/([^/?#]+)/i.exec(url)?.[1] ?? url;
}
