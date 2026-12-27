import { useRef } from "react";

/** La dernière valeur montrée : une feuille qui se ferme garde son texte le temps de partir. */
export function useLast<T>(value: T | null): T | null {
  const last = useRef(value);
  if (value !== null) last.current = value;
  return last.current;
}
