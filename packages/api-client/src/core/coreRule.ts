/**
 * Une RÈGLE demandée au cœur, là où le code attend déjà (la fonction d'une
 * requête, un gestionnaire de message) — le patron du branchement d'un domaine.
 *
 * Le cœur fait foi dès qu'il est là ; sans lui (binaire d'avant le cœur,
 * navigateur sans Worker, test) ou s'il refuse, la règle TypeScript d'origine
 * répond, tant qu'elle existe. Le jour où tous les appelants d'un domaine
 * passent par ici et que le cœur est exigé partout, `fallback` et la règle
 * TypeScript s'en vont ensemble.
 *
 * ⚠️ Pas pour une règle appelée à CHAQUE RENDU (marqueurs d'une carte,
 * pastilles) : la porte est asynchrone. Celles-là arrivent déjà calculées
 * dans les modèles que rend le cœur.
 */
import type { AnswerOf, Intent } from "@tentacle-tv/core";
import { askCore } from "./askCore";
import { whenCoreDoorSettled } from "./coreDoorStore";

export async function coreRule<I extends Intent, T>(intent: I, read: (data: AnswerOf<I>) => T, fallback: () => T): Promise<T> {
  const door = await whenCoreDoorSettled();
  if (!door) return fallback();
  const answer = await askCore(door, intent);
  return answer.ok ? read(answer.data) : fallback();
}
