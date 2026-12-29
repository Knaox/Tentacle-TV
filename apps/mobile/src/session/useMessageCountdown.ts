import { useEffect, useState } from "react";
import type { ShownAdminMessage } from "@tentacle-tv/core/generated/ShownAdminMessage";

/**
 * Le compte à rebours d'un message temporaire, à la seconde. Son temps est au moteur, qui le suspend tant que le doigt tient le
 * bandeau ou que l'app est derrière, et qui efface le message ; ici, on compte depuis ce qu'il a dit.
 *
 * Seules les secondes vivent dans l'état : le bandeau n'est rendu qu'une fois par seconde. La barre qui se vide est animée à
 * part, sur le fil UI.
 */

const TICK_MS = 250;

export interface MessageCountdown {
  secondsLeft: number;
  /** Le temps s'écoule (ni tenu, ni en arrière-plan). */
  running: boolean;
  /** Ce qui reste, en ms, relu au moment où on le demande (reprise de la barre). */
  remainingMs: () => number;
}

/** Ce qui reste à un message, `at` étant l'instant où le moteur l'a dit. PUR. */
export function remainingAt({ remainingMs, running }: Pick<ShownAdminMessage, "remainingMs" | "running">, at: number, now: number): number {
  return Math.max(0, (remainingMs ?? 0) - (running ? now - at : 0));
}

export function useMessageCountdown(message: ShownAdminMessage, at: number): MessageCountdown | null {
  const { remainingMs, running } = message;
  const seconds = () => Math.ceil(remainingAt({ remainingMs, running }, at, Date.now()) / 1000);
  const [secondsLeft, setSecondsLeft] = useState(seconds);

  useEffect(() => {
    setSecondsLeft(seconds());
    if (!running) return undefined;
    const timer = setInterval(() => setSecondsLeft(seconds()), TICK_MS);
    return () => clearInterval(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [remainingMs, running, at]);

  if (remainingMs === null) return null;
  return { secondsLeft, running, remainingMs: () => remainingAt({ remainingMs, running }, at, Date.now()) };
}
