import type { WsClientMessage } from "@tentacle-tv/shared";
import { recordClockSample } from "./clockSync";

/** L'HORLOGE du socket partagé : quand un ping horodaté part, ce que son pong en dit (`clockSync.ts`). */
interface ClockSender {
  isWritable: () => boolean;
  send: (msg: WsClientMessage) => boolean;
}

let sender: ClockSender | null = null;
/** Cadence d'échantillonnage d'horloge demandée (séance en cours), et son timer. */
let clockCadenceMs: number | null = null;
let clockTimer: ReturnType<typeof setInterval> | null = null;

export function provideClockSender(by: ClockSender): void {
  sender = by;
}

export function handlePong(msg: { t?: number; serverTime?: number }): void {
  if (typeof msg.t !== "number" || typeof msg.serverTime !== "number") return;
  recordClockSample(msg.t, msg.serverTime);
}

/** Déclenche un ping horodaté immédiat (rafale d'échantillonnage d'horloge). */
export function sampleClock(): boolean {
  return sender?.send({ type: "ping", t: Date.now() }) ?? false;
}

export function stopClockSampling(): void {
  if (clockTimer) clearInterval(clockTimer);
  clockTimer = null;
}

/** (Re)pose le timer d'horloge selon la cadence demandée, sur le socket ouvert. */
export function armClockTimer(): void {
  stopClockSampling();
  if (clockCadenceMs === null || !sender?.isWritable()) return;
  clockTimer = setInterval(() => { sampleClock(); }, clockCadenceMs);
}

/** Cadence d'échantillonnage d'horloge (ms) le temps d'une séance — `null`
 *  pour revenir au seul keepalive. Survit aux reconnexions. */
export function setClockSampling(intervalMs: number | null): void {
  clockCadenceMs = intervalMs;
  armClockTimer();
}
