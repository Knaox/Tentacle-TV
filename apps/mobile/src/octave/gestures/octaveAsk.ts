/**
 * Octave mobile — un geste demandé au moteur, tel que les feuilles et les rangées l'attendent : sa réponse, ou `null` s'il l'a
 * refusé (l'avis se dit alors avec les mots d'ici). Le moteur montre l'effet avant la réponse du serveur, et dit ce qui se
 * relit (`freshness`) : rien à invalider.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AnswerOf, Intent } from "@tentacle-tv/core";

type OctaveIntent = Extract<Intent, { domain: "octave" }>;
type OctaveType = OctaveIntent["type"];
/** L'intention sans son domaine, chaque forme à part (`call`, `op` en changent les champs). */
type Bare<I> = I extends unknown ? Omit<I, "domain"> : never;
type Ask<T extends OctaveType> = Bare<Extract<OctaveIntent, { type: T }>>;

/** Des titres partent un par un chez l'extension : on attend plus qu'une réponse ordinaire. */
const LONG_MS = 180_000;

export async function octaveAsk<T extends OctaveType>(ask: Ask<T> & { type: T }): Promise<AnswerOf<Extract<OctaveIntent, { type: T }>> | null> {
  const door = await whenCoreDoorSettled();
  if (!door) return null;
  const intent = { domain: "octave", ...ask } as unknown as Extract<OctaveIntent, { type: T }>;
  const answer = await askCore(door, intent, LONG_MS);
  return answer.ok ? answer.data : null;
}
