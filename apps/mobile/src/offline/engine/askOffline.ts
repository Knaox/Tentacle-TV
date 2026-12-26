/**
 * Une question au hors ligne du moteur. Elle attend que sa base soit ouverte (`engineRuntime.ts`) et lève
 * un `CoreRefusal` si le moteur refuse : un écran en tire ses mots, un geste au mieux l'avale.
 */
import { CoreRefusal, NO_CORE, askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AnswerOf } from "@tentacle-tv/core";
import type { Intent } from "@tentacle-tv/core/generated/Intent";

export type OfflineAsk = Extract<Intent, { domain: "offline" }>;

/** Garder un lot entier, retirer un transfert qui écrit encore : plus long qu'une lecture. */
const TIMEOUT_MS = 30_000;

let gate: () => Promise<boolean> = () => Promise.resolve(false);

/** Posé par l'ouverture du moteur : rend vrai quand la base répond. */
export function setOfflineGate(next: () => Promise<boolean>): void {
  gate = next;
}

/** Sans attendre l'ouverture (l'ouverture elle-même, les rapports du pilote). */
export async function askOfflineNow<I extends OfflineAsk>(intent: I): Promise<AnswerOf<I>> {
  const door = await whenCoreDoorSettled();
  if (!door) throw new CoreRefusal(NO_CORE);
  const answer = await askCore(door, intent, TIMEOUT_MS);
  if (!answer.ok) throw new CoreRefusal(answer.code);
  return answer.data;
}

export async function askOffline<I extends OfflineAsk>(intent: I): Promise<AnswerOf<I>> {
  if (!(await gate())) throw new CoreRefusal("offline_closed");
  return askOfflineNow(intent);
}

/** Un geste au mieux : le moteur dira lui-même ce qui a changé. */
export function tellOffline(intent: OfflineAsk): void {
  void askOffline(intent).catch(() => undefined);
}
