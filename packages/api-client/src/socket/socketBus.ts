import type { WsServerMessage } from "@tentacle-tv/shared";

/** Ce que le socket partagé (`tentacleSocket.ts`) dit à ses consommateurs : son état, et chaque message du serveur. */
export type SocketStatus = "idle" | "connecting" | "open" | "closed" | "authError";

type MessageListener = (msg: WsServerMessage) => void;
type StatusListener = (status: SocketStatus) => void;

let status: SocketStatus = "idle";
const messageListeners = new Set<MessageListener>();
const statusListeners = new Set<StatusListener>();

export function setStatus(s: SocketStatus): void {
  if (status === s) return;
  status = s;
  for (const l of [...statusListeners]) l(s);
}

export function getSocketStatus(): SocketStatus {
  return status;
}

export function dispatch(msg: WsServerMessage): void {
  for (const l of [...messageListeners]) l(msg);
}

/** Abonne aux messages serveur (tous types). Renvoie l'unsubscribe. */
export function subscribeSocket(listener: MessageListener): () => void {
  messageListeners.add(listener);
  return () => messageListeners.delete(listener);
}

/** Abonne aux changements de statut (appelé immédiatement avec l'état courant). */
export function onSocketStatus(listener: StatusListener): () => void {
  statusListeners.add(listener);
  listener(status);
  return () => statusListeners.delete(listener);
}
