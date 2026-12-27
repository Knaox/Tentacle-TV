import { useEffect, useState } from "react";
import { AppState } from "react-native";

/** L'heure, relue chaque seconde tant que `on` et l'app devant : c'est elle qui fait avancer une barre entre deux instantanés. Sinon, plus un rendu. */
export function useNow(on: boolean): number {
  const [now, setNow] = useState(Date.now);
  const [front, setFront] = useState(() => AppState.currentState === "active");
  useEffect(() => {
    const sub = AppState.addEventListener("change", (state) => setFront(state === "active"));
    return () => sub.remove();
  }, []);
  useEffect(() => {
    if (!on || !front) return undefined;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), 1_000);
    return () => clearInterval(timer);
  }, [on, front]);
  return now;
}
