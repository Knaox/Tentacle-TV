import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AnswerOf, CoreResult, Intent } from "@tentacle-tv/core";

/** Une question au moteur, une fois sa porte réglée ; `no_core` : ce binaire ne le porte pas, ou il est éteint. */
export async function askEngine<I extends Intent>(intent: I, timeoutMs?: number): Promise<CoreResult<AnswerOf<I>>> {
  const door = await whenCoreDoorSettled();
  return door ? askCore(door, intent, timeoutMs) : { ok: false, code: "no_core" };
}
