import { useEffect, useRef, useState } from "react";
import { AppState } from "react-native";

/**
 * Le temps d'un avis de l'app. Il se SUSPEND tant que le doigt tient le bandeau, et tant que l'app n'est pas au premier
 * plan : un avis est fait pour être lu, il ne doit pas s'effacer pendant qu'on le lit, ni pendant qu'on est ailleurs. (Les
 * messages de l'administrateur, eux, ont leur temps au moteur : `session/adminMessages.ts`.)
 */

const TICK_MS = 250;

export function useNoticeCountdown(durationMs: number | null, held: boolean, onDone: () => void): void {
  const [foreground, setForeground] = useState(() => AppState.currentState === "active");
  const remaining = useRef(durationMs ?? 0);
  const done = useRef(onDone);
  done.current = onDone;

  useEffect(() => {
    const sub = AppState.addEventListener("change", (state) => setForeground(state === "active"));
    return () => sub.remove();
  }, []);

  const running = durationMs !== null && !held && foreground;
  useEffect(() => {
    if (!running) return undefined;
    const startedAt = Date.now();
    const base = remaining.current;
    const left = () => Math.max(0, base - (Date.now() - startedAt));
    const timer = setInterval(() => {
      if (left() > 0) return;
      clearInterval(timer);
      done.current();
    }, TICK_MS);
    return () => {
      clearInterval(timer);
      // Suspendu : on repartira de ce qui restait, à la milliseconde.
      remaining.current = left();
    };
  }, [running]);
}
