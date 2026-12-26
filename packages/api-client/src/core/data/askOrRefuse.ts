/**
 * La question au moteur telle que React Query l'attend : une réponse, ou une erreur. Le refus du moteur y garde
 * son CODE — jamais un message : un écran en tire ses mots.
 */
import type { AnswerOf, Intent } from "@tentacle-tv/core";
import { askCore } from "../askCore";
import { whenCoreDoorSettled } from "../coreDoorStore";

export class CoreRefusal extends Error {
  constructor(readonly code: string) {
    super(code);
    this.name = "CoreRefusal";
  }
}

/** Le code d'une erreur de requête ; une erreur qui n'est pas un refus vaut `internal`. */
export const codeOf = (error: unknown): string | null => (error ? (error instanceof CoreRefusal ? error.code : "internal") : null);

/** Ce binaire n'a pas le moteur, ou il n'a pas démarré. */
export const NO_CORE = "no_core";

/** Le serveur demande d'attendre (429) : le moteur ne lui demande plus rien d'ici là. */
export const RATE_LIMITED = "rate_limited";

export async function askOrRefuse<I extends Intent>(intent: I): Promise<AnswerOf<I>> {
  const door = await whenCoreDoorSettled();
  if (!door) throw new CoreRefusal(NO_CORE);
  const answer = await askCore(door, intent);
  if (!answer.ok) throw new CoreRefusal(answer.code);
  return answer.data;
}
