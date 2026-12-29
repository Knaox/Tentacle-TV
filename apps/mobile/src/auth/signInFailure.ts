import type { AccountConnectRefusalBody } from "@tentacle-tv/core/generated/AccountConnectRefusalBody";

/** Pourquoi une connexion a échoué — sans une règle : les mots se demandent au moteur (`entry/entryWords.ts`). */

/** Le serveur a refusé : son statut, et la raison quand il la nomme (un compte désactivé, trop d'appareils… s'y lit). */
export class SignInFailure extends Error {
  constructor(readonly status: number, readonly refusal: AccountConnectRefusalBody | null) {
    super(`HTTP ${status}`);
  }
}

/** Le moteur a refusé avant que le serveur ne réponde, ou faute de réponse lisible : un code d'une liste fermée. */
export class EngineRefusal extends Error {
  constructor(readonly code: string) {
    super(code);
  }
}
