/** Pourquoi une connexion a échoué — sans une règle : la cause se lit dans `problems/signInMessage.ts`. */

/** Le serveur a refusé : son statut, et le corps du refus (un compte désactivé, trop d'appareils… s'y lit). */
export class SignInFailure extends Error {
  constructor(readonly status: number, readonly body: unknown) {
    super(`HTTP ${status}`);
  }
}

/** Le moteur a refusé avant que le serveur ne réponde, ou faute de réponse lisible : un code d'une liste fermée. */
export class EngineRefusal extends Error {
  constructor(readonly code: string) {
    super(code);
  }
}
