import type { WsClientMessage } from "@tentacle-tv/shared";

/**
 * QUI TIENT LA CONNEXION à la place de `tentacleSocket` : sur le mobile, le moteur a déjà ce canal ouvert — un appareil, une
 * connexion, une séance au tableau de bord. Il s'authentifie, bat et se rouvre lui-même.
 */
export interface SocketCarrier {
  /** Quelqu'un écoute, ou plus personne. */
  hold(on: boolean): void;
  send(msg: WsClientMessage): void;
  /** Le serveur est revenu : rouvrir sans attendre. */
  retry(): void;
}

let carrier: SocketCarrier | null = null;

export const socketCarrier = (): SocketCarrier | null => carrier;
/** Une annonce, un battement de plus d'ici, ce serait une séance de plus : qui porte la connexion a déjà parlé. */
export const isSocketCarried = (): boolean => carrier !== null;

export function setSocketCarrier(by: SocketCarrier | null): void {
  carrier = by;
}
