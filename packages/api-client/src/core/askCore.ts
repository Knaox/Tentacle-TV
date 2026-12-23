/**
 * Une question au cœur, BORNÉE dans le temps. La porte ne lève jamais et
 * répond toujours — sauf si son habit meurt (Worker tué, module natif muet) :
 * un crochet qui attendrait sa réponse resterait alors suspendu pour toujours.
 * Passé le délai, la question vaut un refus (`timeout`), comme les autres.
 */
import { ask, type AnswerOf, type CoreDoor, type CoreResult, type Intent } from "@tentacle-tv/core";

/** Largement au-dessus d'un aller-retour (quelques millisecondes) et d'un appel réseau du cœur. */
export const CORE_ASK_TIMEOUT_MS = 30_000;

/** `work`, ou `late` s'il n'a pas répondu dans le délai. */
export function within<T>(work: Promise<T>, timeoutMs: number, late: T): Promise<T> {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => resolve(late), timeoutMs);
    work.then(
      (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      (error: unknown) => {
        clearTimeout(timer);
        reject(error instanceof Error ? error : new Error(String(error)));
      },
    );
  });
}

export function askCore<I extends Intent>(door: CoreDoor, intent: I, timeoutMs = CORE_ASK_TIMEOUT_MS): Promise<CoreResult<AnswerOf<I>>> {
  return within<CoreResult<AnswerOf<I>>>(ask(door, intent), timeoutMs, { ok: false, code: "timeout" });
}
