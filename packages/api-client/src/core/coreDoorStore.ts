/**
 * La PORTE DU CŒUR de cette application — la seule façon de l'obtenir.
 *
 * Chaque client fabrique sa porte une fois, au tout début de son démarrage
 * (React Native : `@tentacle-tv/core-native`), et la REMET ici (`provideCoreDoor`). Les crochets
 * d'api-client ne connaissent que ce magasin : ils ne savent pas quel habit
 * porte le cœur.
 *
 * Le démarrage ne retarde jamais le premier écran : `provideCoreDoor` rend la
 * main aussitôt, le cœur démarre derrière. Tant qu'il n'a pas répondu
 * (`starting`), et s'il n'existe pas dans ce client (`absent` : le web, le
 * client LG, les TV, un test) ou n'a pas pu démarrer (`failed`), `door`
 * vaut `null` — l'appelant garde alors le chemin d'avant, tant qu'il existe.
 */
import { useSyncExternalStore } from "react";
import type { CoreDoor, CoreStartFailure, CoreStartResult, StartConfig } from "@tentacle-tv/core";
import { within } from "./askCore";

export type CoreDoorStatus = "absent" | "starting" | "ready" | "failed";

export interface CoreDoorState {
  status: CoreDoorStatus;
  /** La porte, seulement une fois le cœur démarré. */
  door: CoreDoor | null;
  /** Pourquoi le cœur n'a pas démarré (`failed`). */
  failure: CoreStartFailure | null;
}

/**
 * Au-delà, le cœur est tenu pour en échec : un module natif muet ne laisse personne attendre indéfiniment.
 */
export const CORE_START_TIMEOUT_MS = 20_000;

const TIMED_OUT: CoreStartResult = { started: false, failure: "unknown" };
const ABSENT: CoreDoorState = { status: "absent", door: null, failure: null };

let state: CoreDoorState = ABSENT;
let settling: Promise<CoreDoor | null> = Promise.resolve(null);
const listeners = new Set<() => void>();

function publish(next: CoreDoorState): void {
  state = next;
  // Copie : un écouteur peut se désabonner pendant qu'on le prévient.
  for (const listener of [...listeners]) listener();
}

/**
 * Remet la porte de l'application et démarre le cœur. `null` : ce binaire ne
 * porte pas le cœur. Rend la porte une fois démarrée, `null` sinon — sans
 * jamais lever : un cœur qui ne démarre pas laisse l'application marcher.
 */
export function provideCoreDoor(
  door: CoreDoor | null,
  config?: Partial<StartConfig>,
  timeoutMs = CORE_START_TIMEOUT_MS,
): Promise<CoreDoor | null> {
  if (!door) {
    publish(ABSENT);
    settling = Promise.resolve(null);
    return settling;
  }
  publish({ status: "starting", door: null, failure: null });
  const starting = door.start(config);
  settling = within(starting, timeoutMs, TIMED_OUT).then(
    (result) => {
      if (result.started) {
        publish({ status: "ready", door, failure: null });
        return door;
      }
      publish({ status: "failed", door: null, failure: result.failure });
      // Le code de l'échec seulement : jamais un chemin ni une adresse.
      console.warn(`[coeur] le cœur n'a pas démarré (${result.failure})`);
      return null;
    },
    () => {
      publish({ status: "failed", door: null, failure: "unknown" });
      console.warn("[coeur] le cœur n'a pas démarré (unknown)");
      return null;
    },
  );
  // Plus lent que la patience, il finit quand même par démarrer : la porte s'ouvre alors.
  void starting.then((result) => {
    if (!result.started || state.status !== "failed") return;
    settling = Promise.resolve(door);
    publish({ status: "ready", door, failure: null });
  }, () => undefined);
  return settling;
}

export function getCoreDoorState(): CoreDoorState {
  return state;
}

/** La porte si le cœur est démarré, `null` sinon — sans attendre. */
export function readyCoreDoor(): CoreDoor | null {
  return state.door;
}

/** La porte une fois le démarrage tranché : démarrée, ou `null` (absente, en échec). */
export function whenCoreDoorSettled(): Promise<CoreDoor | null> {
  return settling;
}

/**
 * Appelle `attach` avec la porte chaque fois qu'un cœur vient de démarrer —
 * tout de suite s'il l'est déjà. Les magasins qui suivent les évènements du
 * cœur (session, fonctions) s'y branchent ainsi sans connaître l'ordre du
 * démarrage. Rend la fonction qui désabonne.
 */
export function onCoreDoorReady(attach: (door: CoreDoor) => void): () => void {
  let attached: CoreDoor | null = null;
  const check = (): void => {
    const door = state.door;
    if (!door || door === attached) return;
    attached = door;
    attach(door);
  };
  check();
  return subscribeCoreDoor(check);
}

export function subscribeCoreDoor(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** L'état de la porte, suivi par React. */
export function useCoreDoorState(): CoreDoorState {
  return useSyncExternalStore(subscribeCoreDoor, getCoreDoorState, getCoreDoorState);
}
